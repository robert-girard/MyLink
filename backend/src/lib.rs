// All dynamic values are bound separately from the SQLite statement.
macro_rules! sql {
    ($query:literal $(, $param:expr)* $(,)?) => {
        sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Sqlite, $query, [$(sea_orm::Value::from($param)),*]
        )
    };
}

pub mod identity;
pub mod operations;
mod storage;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use mylink_migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use serde::Serialize;
use tower_http::services::ServeDir;

#[derive(Clone)]
pub struct AppState {
    pub database: DatabaseConnection,
    pub proxy: Option<std::net::IpAddr>,
    pub files: PathBuf,
    uploads: storage::Uploads,
    candidate: Arc<dyn Fn() -> String + Send + Sync>,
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

        let state = Self {
            database,
            proxy: None,
            uploads: Default::default(),
            candidate: Arc::new(storage::candidate),
            files,
            clock: Arc::new(clock),
        };
        state.purge_audit().await?;
        Ok(state)
    }

    pub fn now(&self) -> SystemTime {
        (self.clock)()
    }

    fn millis(&self) -> i64 {
        self.now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64
    }

    pub fn router(self, public: impl AsRef<Path>) -> Router {
        Router::new()
            .route("/api/health", get(health))
            .merge(identity::routes())
            .merge(storage::routes())
            .fallback_service(ServeDir::new(public))
            .layer(axum::middleware::from_fn_with_state(
                self.proxy,
                identity::transport::guard,
            ))
            .with_state(self)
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
