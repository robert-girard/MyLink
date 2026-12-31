mod bootstrap;

use std::{env, net::SocketAddr, time::SystemTime};

use backend::{
    identity::{validate_name, validate_password, Error},
    AppState,
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("off,backend=info"))
        .init();

    let database_url = env::var("MYLINK_DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://data/mylink.db?mode=rwc".to_owned());
    let mut state = AppState::initialize(&database_url, "data/files".into(), SystemTime::now)
        .await
        .expect("initialize MyLink storage and apply migrations");
    let args: Vec<_> = env::args().skip(1).collect();
    if !args.is_empty() {
        if let Err(message) = admin(&state, &args).await {
            eprintln!("{message}");
            std::process::exit(1);
        }
        return;
    }
    if let Err(message) = bootstrap::ensure_root(&state, |key| env::var_os(key)).await {
        eprintln!("{message}");
        std::process::exit(1);
    }

    let address: SocketAddr = env::var("MYLINK_LISTEN_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse()
        .expect("valid listen address");
    state.proxy = env::var("MYLINK_TRUSTED_PROXY")
        .ok()
        .map(|value| value.parse().expect("valid proxy IP"));
    assert!(
        state.proxy.is_some() || address.ip().is_loopback(),
        "Configure MYLINK_TRUSTED_PROXY for non-loopback listeners"
    );
    let app = state.router("public");
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind HTTP listener");
    tracing::info!(%address, "MyLink server listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("serve HTTP");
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
