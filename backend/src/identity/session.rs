use axum::{
    extract::{Extension, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use sea_orm::{ConnectionTrait, DatabaseTransaction, QueryResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::net::IpAddr;

use super::{delay::DelayKey, password, validate_name, AppState, Error};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/login", post(login))
        .route("/api/delay", post(delay))
        .route("/api/session", get(session))
        .route("/api/logout", post(logout))
}

#[derive(Serialize)]
pub(crate) struct Account {
    pub id: i64,
    pub name: String,
    pub role: String,
    pub temporary: bool,
}

impl Account {
    pub fn read(row: QueryResult) -> Result<Self, Error> {
        Ok(Self {
            id: row.try_get("", "id")?,
            name: row.try_get("", "name")?,
            role: row.try_get("", "role")?,
            temporary: row.try_get("", "temporary")?,
        })
    }
}

fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

impl AppState {
    fn cookie_name(&self) -> &'static str {
        if self.proxy.is_some() {
            "__Host-mylink"
        } else {
            "mylink-dev"
        }
    }

    fn cookie(&self, token: &str, age: u32) -> String {
        let secure = if self.proxy.is_some() { "; Secure" } else { "" };
        format!(
            "{}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={age}{secure}",
            self.cookie_name()
        )
    }

    fn token_digest(&self, headers: &HeaderMap) -> Result<String, Error> {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(key, _)| *key == self.cookie_name())
            .map(|(_, value)| digest(value))
            .ok_or(Error::Unauthorized)
    }

    pub(crate) async fn actor(
        &self,
        db: &impl ConnectionTrait,
        headers: &HeaderMap,
    ) -> Result<Account, Error> {
        let row = db
            .query_one_raw(sql!(
            "SELECT a.id,name,role,temporary FROM sessions s JOIN accounts a ON a.id=s.account_id
             WHERE digest=? AND expires_ms>?", self.token_digest(headers)?, self.millis()
        ))
            .await?
            .ok_or(Error::Unauthorized)?;
        Account::read(row)
    }

    pub(super) async fn issue(
        &self,
        tx: DatabaseTransaction,
        account: Account,
    ) -> Result<Response, Error> {
        const AGE: u32 = 86400;
        let token = password::random();
        let now = self.millis();
        tx.execute_raw(sql!("DELETE FROM sessions WHERE expires_ms<=?", now))
            .await?;
        tx.execute_raw(sql!(
            "INSERT INTO sessions VALUES(?,?,?)",
            digest(&token),
            account.id,
            now + i64::from(AGE) * 1000
        ))
        .await?;
        tx.commit().await?;
        Ok((
            [(header::SET_COOKIE, self.cookie(&token, AGE))],
            Json(account),
        )
            .into_response())
    }
}

async fn session(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Account>, Error> {
    Ok(Json(state.actor(&state.database, &headers).await?))
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, Error> {
    if let Ok(key) = state.token_digest(&headers) {
        state
            .database
            .execute_raw(sql!("DELETE FROM sessions WHERE digest=?", key))
            .await?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, state.cookie("", 0))],
    )
        .into_response())
}

#[derive(Deserialize)]
struct Name {
    name: String,
}

async fn delay(
    State(state): State<AppState>,
    Extension(ip): Extension<IpAddr>,
    Json(input): Json<Name>,
) -> Result<Response, Error> {
    validate_name(&input.name)?;
    let deadline = DelayKey::login(ip, &input.name).deadline(&state).await?;
    Ok(Json(json!({"deadline":deadline,"now":state.millis()})).into_response())
}

#[derive(Deserialize)]
struct Credentials {
    name: String,
    password: String,
}

async fn login(
    State(state): State<AppState>,
    Extension(ip): Extension<IpAddr>,
    Json(input): Json<Credentials>,
) -> Result<Response, Error> {
    validate_name(&input.name)?;
    // Finish recording a failed attempt even if the browser disconnects.
    tokio::spawn(attempt(state, ip, input))
        .await
        .map_err(|_| Error::Internal)?
}

async fn attempt(state: AppState, ip: IpAddr, input: Credentials) -> Result<Response, Error> {
    let name = input.name.as_str();
    let key = DelayKey::login(ip, name);
    let _guard = key.lock().await;
    let blocked = |deadline: i64| {
        (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"deadline":deadline,"now":state.millis()})),
        )
            .into_response()
    };
    let deadline = key.deadline(&state).await?;
    if deadline > state.millis() {
        return Ok(blocked(deadline));
    }

    let hash: Option<String> = state
        .database
        .query_one_raw(sql!(
            "SELECT password_hash FROM accounts WHERE name=?",
            name
        ))
        .await?
        .map(|row| row.try_get("", "password_hash"))
        .transpose()?;
    if !password::verify(input.password, hash.clone()).await? {
        return Ok(blocked(key.fail(&state).await?));
    }

    let tx = state.write_transaction().await?;
    let row = tx
        .query_one_raw(sql!(
            "SELECT id,name,role,temporary FROM accounts WHERE name=? AND password_hash=?",
            name,
            hash
        ))
        .await?
        .ok_or(Error::Unauthorized)?;
    key.clear(&tx).await?;
    state.issue(tx, Account::read(row)?).await
}
