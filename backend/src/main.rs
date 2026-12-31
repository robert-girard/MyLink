use std::{env, net::SocketAddr, time::SystemTime};

use backend::AppState;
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
    if !state.has_root().await.expect("read root account") {
        eprintln!("Run mylink admin init-root NAME before starting MyLink.");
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
    if name.is_some() == state.has_root().await.map_err(|_| "Cannot read accounts")? {
        return Err(
            "Initialization requires an empty installation. Recovery requires an existing root.",
        );
    }
    let prompt = |label| rpassword::prompt_password(label).map_err(|_| "Cannot read terminal");
    let password = prompt("Root password (at least 15 characters): ")?;
    if password != prompt("Confirm password: ")? {
        return Err("Passwords do not match.");
    }
    match name {
        Some(name) => state.init_root(name, password).await,
        None => state.recover_root(password).await,
    }
    .map_err(|_| "Could not save root. Check account name, password length and database.")?;
    println!("Root password saved. Previous root sessions revoked.");
    Ok(())
}
