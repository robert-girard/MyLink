use std::{env, net::SocketAddr, path::Path};

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use mylink_migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use serde::Serialize;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    database: &'static str,
}

async fn health(State(database): State<DatabaseConnection>) -> (StatusCode, Json<HealthResponse>) {
    let database_status = if database.ping().await.is_ok() {
        "ok"
    } else {
        "unavailable"
    };

    let status = if database_status == "ok" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(HealthResponse {
            status: if database_status == "ok" {
                "ok"
            } else {
                "error"
            },
            database: database_status,
        }),
    )
}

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
    if let Some(parent) = database_url
        .strip_prefix("sqlite://")
        .and_then(|path| path.split('?').next())
        .and_then(|path| Path::new(path).parent())
    {
        tokio::fs::create_dir_all(parent)
            .await
            .expect("create database directory");
    }
    let database = Database::connect(&database_url)
        .await
        .expect("connect to SQLite database");
    Migrator::up(&database, None)
        .await
        .expect("apply pending SQLite migrations");

    let app = Router::new()
        .route("/api/health", get(health))
        .fallback_service(ServeDir::new("public"))
        .with_state(database)
        .layer(TraceLayer::new_for_http());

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
