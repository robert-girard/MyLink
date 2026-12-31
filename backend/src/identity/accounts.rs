use super::{password, session::Account, validate_name, AppState, Error};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{delete, get, post},
    Json, Router,
};
use sea_orm::{ConnectionTrait, DatabaseTransaction, TransactionTrait};
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/password", post(change_password))
        .route("/api/accounts", get(list).post(create))
        .route("/api/accounts/{id}/role", post(role))
        .route("/api/accounts/{id}/reset", post(reset))
        .route("/api/accounts/{id}", delete(remove))
}

#[derive(Deserialize)]
struct Replacement {
    password: String,
}

async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Replacement>,
) -> Result<Response, Error> {
    let actor = state.actor(&state.database, &headers).await?;
    if !actor.temporary {
        return Err(Error::Forbidden);
    }
    let row = state
        .database
        .query_one_raw(sql!(
            "SELECT password_hash FROM accounts WHERE id=?",
            actor.id
        ))
        .await?
        .ok_or(Error::Unauthorized)?;
    if password::verify(
        input.password.clone(),
        Some(row.try_get("", "password_hash")?),
    )
    .await?
    {
        return Err(Error::Invalid);
    }
    let hash = password::hash(input.password).await?;
    let tx = state.write_transaction().await?;
    let mut current = state.actor(&tx, &headers).await?;
    if !current.temporary {
        return Err(Error::Forbidden);
    }
    password::replace(&tx, current.id, hash, false).await?;
    current.temporary = false;
    state.issue(tx, current).await
}

impl AppState {
    async fn administrator(
        &self,
        db: &impl ConnectionTrait,
        headers: &HeaderMap,
    ) -> Result<Account, Error> {
        let actor = self.actor(db, headers).await?;
        if actor.temporary || !matches!(actor.role.as_str(), "admin" | "root") {
            return Err(Error::Forbidden);
        }
        Ok(actor)
    }

    async fn manage_target(
        &self,
        headers: &HeaderMap,
        id: i64,
    ) -> Result<(DatabaseTransaction, String), Error> {
        let tx = self.write_transaction().await?;
        let actor = self.administrator(&tx, headers).await?;
        let role: String = tx
            .query_one_raw(sql!("SELECT role FROM accounts WHERE id=?", id))
            .await?
            .ok_or(Error::Missing)?
            .try_get("", "role")?;
        match role.as_str() {
            "sender" => Ok((tx, role)),
            "admin" if actor.role == "root" => Ok((tx, role)),
            _ => Err(Error::Forbidden),
        }
    }
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Account>>, Error> {
    let tx = state.database.begin().await?;
    state.administrator(&tx, &headers).await?;
    let accounts = tx
        .query_all_raw(sql!(
            "SELECT id,name,role,temporary FROM accounts ORDER BY name"
        ))
        .await?
        .into_iter()
        .map(Account::read)
        .collect::<Result<_, _>>()?;
    tx.commit().await?;
    Ok(Json(accounts))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewAccount {
    name: String,
    password: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reset {
    password: Option<String>,
}

async fn temporary(chosen: Option<String>) -> Result<(String, Option<String>), Error> {
    let generated = chosen.is_none().then(password::random);
    let secret = chosen.or_else(|| generated.clone()).ok_or(Error::Invalid)?;
    Ok((password::hash(secret).await?, generated))
}

async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<NewAccount>,
) -> Result<(StatusCode, Json<Value>), Error> {
    state.administrator(&state.database, &headers).await?;
    validate_name(&input.name)?;
    let (hash, generated) = temporary(input.password).await?;
    let tx = state.write_transaction().await?;
    state.administrator(&tx, &headers).await?;
    let result = tx
        .execute_raw(sql!(
            "INSERT INTO accounts(name,role,password_hash,temporary) VALUES(?,'sender',?,1)
         ON CONFLICT(name) DO NOTHING",
            input.name,
            hash
        ))
        .await?;
    if result.rows_affected() == 0 {
        return Err(Error::Conflict);
    }
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({"id":result.last_insert_id(),"generated":generated})),
    ))
}

async fn reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<Reset>,
) -> Result<Json<Value>, Error> {
    state.administrator(&state.database, &headers).await?;
    let (hash, generated) = temporary(input.password).await?;
    let (tx, _) = state.manage_target(&headers, id).await?;
    password::replace(&tx, id, hash, true).await?;
    tx.commit().await?;
    Ok(Json(json!({"generated":generated})))
}

#[derive(Deserialize)]
struct Role {
    role: String,
}

async fn role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<Role>,
) -> Result<StatusCode, Error> {
    let (tx, old) = state.manage_target(&headers, id).await?;
    if !matches!(
        (old.as_str(), input.role.as_str()),
        ("sender", "admin") | ("admin", "sender")
    ) {
        return Err(Error::Invalid);
    }
    tx.execute_raw(sql!(
        "UPDATE accounts SET role=? WHERE id=?",
        input.role,
        id
    ))
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, Error> {
    let (tx, _) = state.manage_target(&headers, id).await?;
    // AC-12: integrate transfer cancellation and durable cleanup here when storage lands.
    // The sessions foreign key cascades in this same transaction.
    tx.execute_raw(sql!("DELETE FROM accounts WHERE id=?", id))
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
