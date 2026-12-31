use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use mylink_migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use serde::Serialize;
use tower_http::{services::ServeDir, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub database: DatabaseConnection,
    pub files: PathBuf,
    clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
}

impl AppState {
    pub async fn initialize(
        database_url: &str,
        files: PathBuf,
        clock: impl Fn() -> SystemTime + Send + Sync + 'static,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(parent) = database_url
            .strip_prefix("sqlite://")
            .and_then(|path| path.split('?').next())
            .and_then(|path| Path::new(path).parent())
        {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::create_dir_all(&files).await?;
        let database = Database::connect(database_url).await?;
        Migrator::up(&database, None).await?;

        Ok(Self {
            database,
            files,
            clock: Arc::new(clock),
        })
    }

    pub fn now(&self) -> SystemTime {
        (self.clock)()
    }

    pub fn router(self, public: impl AsRef<Path>) -> Router {
        Router::new()
            .route("/api/health", get(health))
            .fallback_service(ServeDir::new(public))
            .with_state(self)
            .layer(TraceLayer::new_for_http())
    }
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    database: &'static str,
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let database_status = if state.database.ping().await.is_ok() {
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
