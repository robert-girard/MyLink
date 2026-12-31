use std::{env, net::SocketAddr, time::SystemTime};

use backend::AppState;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=info,tower_http=info".into()),
        )
        .init();

    let database_url = env::var("MYLINK_DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://data/mylink.db?mode=rwc".to_owned());
    let app = AppState::initialize(&database_url, "data/files".into(), SystemTime::now)
        .await
        .expect("initialize MyLink storage and apply migrations")
        .router("public");

    let address: SocketAddr = env::var("MYLINK_LISTEN_ADDRESS")
        .unwrap_or_else(|_| "0.0.0.0:3000".to_owned())
        .parse()
        .expect("valid listen address");
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind HTTP listener");
    tracing::info!(%address, "MyLink server listening");
    axum::serve(listener, app).await.expect("serve HTTP");
}
