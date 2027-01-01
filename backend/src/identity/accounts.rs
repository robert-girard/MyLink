use super::{audit::Action, password, session::Account, validate_name, AppState, Error};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{delete, get, post},
    Json, Router,
};
use sea_orm::{ConnectionTrait, DatabaseTransaction};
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
    // Reject callers before expensive hashing. Check again inside the final write transaction.
    async fn preflight(&self, headers: &HeaderMap, action: Action) -> Result<(), Error> {
        let (tx, _) = self.authorize_admin(headers, action, false).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn manage_target(
        &self,
        headers: &HeaderMap,
        id: i64,
        action: Action,
    ) -> Result<(DatabaseTransaction, Account, String), Error> {
        let (tx, actor) = self.authorize_admin(headers, action, true).await?;
        let role: String = tx
            .query_one_raw(sql!("SELECT role FROM accounts WHERE id=?", id))
            .await?
            .ok_or(Error::Missing)?
            .try_get("", "role")?;
        match role.as_str() {
            "sender" => Ok((tx, actor, role)),
            "admin" if actor.role == "root" => Ok((tx, actor, role)),
            _ => Err(self.deny_action(tx, Some(&actor), action).await?),
        }
    }
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Account>>, Error> {
    let (tx, _) = state.authorize_admin(&headers, Action::List, false).await?;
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
    state.preflight(&headers, Action::Create(None)).await?;
    validate_name(&input.name)?;
    let (hash, generated) = temporary(input.password).await?;
    let (tx, actor) = state
        .authorize_admin(&headers, Action::Create(None), true)
        .await?;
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
    state
        .commit_action(
            tx,
            Some(&actor),
            Action::Create(Some(result.last_insert_id() as i64)),
        )
        .await?;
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
    let action = Action::Reset(id);
    state.preflight(&headers, action).await?;
    let (hash, generated) = temporary(input.password).await?;
    let (tx, actor, _) = state.manage_target(&headers, id, action).await?;
    password::replace(&tx, id, hash, true).await?;
    state.commit_action(tx, Some(&actor), action).await?;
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
    let action = match input.role.as_str() {
        "admin" => Action::Promote(id),
        "sender" => Action::Demote(id),
        _ => Action::ChangeRole(id),
    };
    let (tx, actor, old) = state.manage_target(&headers, id, action).await?;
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
    state.commit_action(tx, Some(&actor), action).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, Error> {
    let action = Action::Remove(id);
    let (tx, actor, _) = state.manage_target(&headers, id, action).await?;
    let removed = state.cancel_account(&tx, id, &actor).await?;
    // The sessions foreign key cascades in this same transaction.
    tx.execute_raw(sql!("DELETE FROM accounts WHERE id=?", id))
        .await?;
    state.commit_action(tx, Some(&actor), action).await?;
    for event in removed {
        event.log();
    }
    state.cleanup().await?;
    Ok(StatusCode::NO_CONTENT)
}
