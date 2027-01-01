mod bootstrap;
use backend::operations;

use std::{env, net::SocketAddr, time::SystemTime};

use backend::{
    identity::{validate_name, validate_password, Error},
    AppState,
};

#[tokio::main]
async fn main() -> std::process::ExitCode {
    // Panic payloads and library Debug output can contain credentials or raw SQL.
    std::panic::set_hook(Box::new(|_| operations::failure("process", "panic")));
    let args: Vec<_> = env::args_os().skip(1).collect();
    let interactive = !args.is_empty();
    let _writer = (!interactive).then(operations::start_file_logging);
    match run(args).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err((operation, message)) => {
            if interactive {
                eprintln!("{message}");
            } else {
                operations::failure(operation, message);
            }
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run(args: Vec<std::ffi::OsString>) -> Result<(), (&'static str, &'static str)> {
    let database_url = env::var("MYLINK_DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://data/mylink.db?mode=rwc".to_owned());
    let mut state = AppState::initialize(&database_url, "data/files".into(), SystemTime::now)
        .await
        .map_err(|_| ("storage.open", "Check storage permissions and migrations."))?;
    if !args.is_empty() {
        let args = args
            .into_iter()
            .map(|arg| arg.into_string())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ("admin.cli", "Expected UTF-8 arguments."))?;
        return admin(&state, &args)
            .await
            .map_err(|message| ("admin.cli", message));
    }
    bootstrap::ensure_root(&state, |key| env::var_os(key))
        .await
        .map_err(|message| ("root.bootstrap", message))?;

    let address: SocketAddr = env::var("MYLINK_LISTEN_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse()
        .map_err(|_| ("server.start", "Invalid listen address."))?;
    state.proxy = env::var("MYLINK_TRUSTED_PROXY")
        .ok()
        .map(|value| value.parse())
        .transpose()
        .map_err(|_| ("server.start", "Invalid trusted proxy IP."))?;
    if state.proxy.is_none() && !address.ip().is_loopback() {
        return Err((
            "server.start",
            "Configure MYLINK_TRUSTED_PROXY for non-loopback listeners.",
        ));
    }
    // The active writer registry belongs to one server. Two servers must never
    // recover the same volume concurrently or discard each other's reservations.
    #[cfg(unix)]
    let _volume_lock = {
        let dir = std::fs::File::open(&state.files)
            .map_err(|_| ("storage.lock", "Cannot open private storage."))?;
        dir.try_lock().map_err(|_| {
            (
                "storage.lock",
                "Cannot lock private storage for exclusive use.",
            )
        })?;
        dir
    };
    state
        .recover_storage()
        .await
        .map_err(|_| ("storage.recover", "database failure"))?;
    let storage = state.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            if storage.maintain_storage().await.is_err() {
                operations::failure("storage.maintenance", "database failure");
            }
        }
    });
    let maintenance = state.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            if maintenance.purge_audit().await.is_err() {
                operations::failure("audit.purge", "database failure");
            }
        }
    });
    // The outer layer also sees rejections from the transport guard.
    let app = state
        .router("public")
        .layer(axum::middleware::from_fn(operations::record));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|_| ("server.bind", "Cannot bind HTTP listener."))?;
    operations::listening();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .map_err(|_| ("server.serve", "HTTP server failed."))
}

// Let in-flight handlers finish and the log writer drain on Docker stop or Ctrl-C.
async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = terminate.recv() => return,
                _ = tokio::signal::ctrl_c() => return,
            }
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

async fn admin(state: &AppState, args: &[String]) -> Result<(), &'static str> {
    let usage = "Usage: mylink admin init-root NAME | mylink admin reset-root-password";
    let name = match args {
        [group, command, name] if group == "admin" && command == "init-root" => Some(name),
        [group, command] if group == "admin" && command == "reset-root-password" => None,
        _ => return Err(usage),
    };
    let initialized = state
        .has_root()
        .await
        .map_err(|_| "Cannot read accounts from the database.")?;
    match (name, initialized) {
        (Some(_), true) => return Err("Root already exists. Use mylink admin reset-root-password for recovery."),
        (None, false) => return Err("Root does not exist. Run mylink admin init-root NAME first."),
        (Some(name), false) => validate_name(name).map_err(|_| {
            "Invalid account name. Use 1 to 128 UTF-8 bytes without control characters or surrounding whitespace."
        })?,
        (None, true) => {}
    }
    let password = read_password(|label| {
        rpassword::prompt_password(label).map_err(|_| "Cannot read terminal.")
    })?;
    match name {
        Some(name) => state.init_root(name, password).await,
        None => state.recover_root(password).await,
    }
    .map_err(root_error)?;
    if name.is_some() {
        println!("Root account created.");
    } else {
        println!("Root password saved. Previous root sessions revoked.");
    }
    Ok(())
}

fn root_error(error: Error) -> &'static str {
    match error {
        Error::Conflict => "Root or an account with that name already exists.",
        Error::Missing => "Root account missing. Check the selected database.",
        Error::Database => "Database write failed. Check write access to the database and its directory, available space and other writers.",
        Error::Internal => "Could not hash the root password.",
        _ => "Root account update rejected.",
    }
}

fn read_password(
    mut prompt: impl FnMut(&str) -> Result<String, &'static str>,
) -> Result<String, &'static str> {
    loop {
        let password = prompt("Root password (at least 15 characters): ")?;
        if password.is_empty() {
            return Err("No password entered. Canceled without saving.");
        }
        if let Err(reason) = validate_password(&password) {
            eprintln!("{reason}");
            continue;
        }
        if password == prompt("Confirm password: ")? {
            return Ok(password);
        }
        eprintln!("Passwords do not match. Try again.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_passwords_skip_confirmation_and_mismatch_restarts_entry() {
        let long = "é".repeat(513);
        let valid = "é".repeat(15);
        let mut attempts = [
            ("Root", "12345678901234"),
            ("Root", long.as_str()),
            ("Root", valid.as_str()),
            ("Confirm", "mismatch"),
            ("Root", valid.as_str()),
            ("Confirm", valid.as_str()),
        ]
        .into_iter();
        let result = read_password(|prompt| {
            let (expected, answer) = attempts.next().unwrap();
            assert!(prompt.starts_with(expected));
            Ok(answer.to_owned())
        });
        assert_eq!(result.unwrap(), valid);
        assert!(attempts.next().is_none());
        assert!(validate_password(&"é".repeat(512)).is_ok());
    }

    #[test]
    fn blank_entry_and_terminal_failure_stop_prompting() {
        assert!(read_password(|_| Ok(String::new())).is_err());
        assert_eq!(
            read_password(|_| Err("terminal unavailable")),
            Err("terminal unavailable")
        );
    }
}
