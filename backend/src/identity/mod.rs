use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::{ConnectionTrait, DatabaseTransaction, DbErr, TransactionTrait};

use crate::AppState;

// All dynamic values are bound separately from the SQLite statement.
macro_rules! sql {
    ($query:literal $(, $param:expr)* $(,)?) => {
        sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Sqlite, $query, [$(sea_orm::Value::from($param)),*]
        )
    };
}

mod accounts;
mod audit;
pub(crate) mod delay;
mod history;
mod password;
pub use password::validate_password;
mod session;
pub(crate) mod transport;

pub(crate) fn routes() -> axum::Router<AppState> {
    session::routes()
        .merge(accounts::routes())
        .merge(history::routes())
        .layer(axum::extract::DefaultBodyLimit::max(8192))
}

#[derive(Debug, PartialEq)]
pub enum Error {
    Unauthorized,
    Forbidden,
    Invalid,
    Conflict,
    Missing,
    Database,
    Internal,
}

impl From<DbErr> for Error {
    fn from(_: DbErr) -> Self {
        Self::Database
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::Invalid => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Conflict => StatusCode::CONFLICT,
            Self::Missing => StatusCode::NOT_FOUND,
            Self::Database | Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
        .into_response()
    }
}

pub fn validate_name(name: &str) -> Result<(), Error> {
    if name.is_empty() || name.len() > 128 || name.trim() != name || name.contains(char::is_control)
    {
        return Err(Error::Invalid);
    }
    Ok(())
}

impl AppState {
    pub async fn has_root(&self) -> Result<bool, Error> {
        Ok(self
            .database
            .query_one_raw(sql!("SELECT id FROM accounts WHERE role='root'"))
            .await?
            .is_some())
    }

    pub async fn init_root(&self, name: &str, secret: String) -> Result<(), Error> {
        validate_name(name)?;
        let hash = password::hash(secret).await?;
        let tx = self.write_transaction().await?;
        let inserted = tx
            .execute_raw(sql!(
                "INSERT INTO accounts(name,role,password_hash,temporary) VALUES(?,'root',?,0)
             ON CONFLICT DO NOTHING",
                name,
                hash
            ))
            .await?;
        if inserted.rows_affected() == 0 {
            return Err(Error::Conflict);
        }
        self.commit_action(
            tx,
            None,
            audit::Action::Initialize(inserted.last_insert_id() as i64),
        )
        .await
    }

    pub async fn recover_root(&self, secret: String) -> Result<(), Error> {
        let hash = password::hash(secret).await?;
        let tx = self.write_transaction().await?;
        let id = tx
            .query_one_raw(sql!("SELECT id FROM accounts WHERE role='root'"))
            .await?
            .ok_or(Error::Missing)?
            .try_get("", "id")?;
        password::replace(&tx, id, hash, false).await?;
        self.commit_action(tx, None, audit::Action::Recover(id))
            .await
    }

    async fn write_transaction(&self) -> Result<DatabaseTransaction, Error> {
        let tx = self.database.begin().await?;
        // Acquire SQLite's writer lock before reading permissions or credentials.
        tx.execute_unprepared("UPDATE accounts SET id=id WHERE 0")
            .await?;
        Ok(tx)
    }
}
