//! Anonymous access. Keep sender records out of the recipient projection.
use crate::{
    identity::{delay::DelayKey, password, Error},
    operations::Resolved,
    AppState,
};
use axum::{
    extract::{Extension, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use sea_orm::{ConnectionTrait, FromQueryResult};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::net::IpAddr;

#[derive(FromQueryResult)]
struct Link {
    share_id: String,
    password_hash: Option<String>,
}

impl Link {
    async fn lookup(state: &AppState, route: &str) -> Result<Self, Error> {
        let row = state
            .database
            .query_one_raw(sql!(
                "SELECT share_id,password_hash FROM shares WHERE route=? AND expires_ms>?",
                route,
                state.millis()
            ))
            .await?
            .ok_or(Error::Missing)?;
        Ok(Self::from_query_result(&row, "")?)
    }

    fn response(&self, mut response: Response) -> Response {
        // An internal extension is visible to the safe request logger only.
        response
            .extensions_mut()
            .insert(Resolved(self.share_id.clone()));
        response
    }

    fn locked(&self, deadline: i64, now: i64) -> Response {
        let status = if deadline > now {
            StatusCode::TOO_MANY_REQUESTS
        } else {
            StatusCode::OK
        };
        self.response(
            (
                status,
                Json(json!({"state":"protected","deadline":deadline,"now":now})),
            )
                .into_response(),
        )
    }

    async fn details(&self, db: &impl ConnectionTrait, now: i64) -> Result<Response, Error> {
        let row = db
            .query_one_raw(sql!(
                "SELECT s.file_name,o.bytes,s.expires_ms FROM shares s JOIN objects o USING(object_id)
                 WHERE s.share_id=? AND s.expires_ms>?",
                &self.share_id,
                now
            ))
            .await?
            .ok_or(Error::Missing)?;
        let data = json!({
            "state": "ready",
            "file": {
                "name": row.try_get::<String>("", "file_name")?,
                "size": row.try_get::<i64>("", "bytes")?
            },
            "expires_ms": row.try_get::<i64>("", "expires_ms")?,
            "now": now
        });
        Ok(self.response(Json(data).into_response()))
    }
}

fn cookie_name(state: &AppState) -> &'static str {
    if state.proxy.is_some() {
        "__Host-mylink-unlock"
    } else {
        "mylink-unlock-dev"
    }
}

fn digest(secret: &str) -> String {
    hex::encode(Sha256::digest(secret))
}

fn profile(state: &AppState, headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|h| h.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|p| p.trim().split_once('='))
        .find(|(name, _)| *name == cookie_name(state))
        .map(|(_, secret)| digest(secret))
}

pub(super) async fn inspect(
    State(state): State<AppState>,
    Extension(ip): Extension<IpAddr>,
    Path(route): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    let link = Link::lookup(&state, &route).await?;
    if link.password_hash.is_some() {
        let allowed = state
            .database
            .query_one_raw(sql!(
                "SELECT 1 FROM share_unlocks WHERE share_id=? AND digest=?",
                &link.share_id,
                profile(&state, &headers)
            ))
            .await?
            .is_some();
        if !allowed {
            let deadline = DelayKey::share(ip, &link.share_id).deadline(&state).await?;
            return Ok(link.locked(deadline, state.millis()));
        }
    }
    link.details(&state.database, state.millis()).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Attempt {
    password: String,
}

pub(super) async fn unlock(
    State(state): State<AppState>,
    Extension(ip): Extension<IpAddr>,
    Path(route): Path<String>,
    headers: HeaderMap,
    Json(input): Json<Attempt>,
) -> Result<Response, Error> {
    // Do not let a disconnect erase a failed password attempt.
    tokio::spawn(attempt(state, ip, route, headers, input.password))
        .await
        .map_err(|_| Error::Internal)?
}

async fn attempt(
    state: AppState,
    ip: IpAddr,
    route: String,
    headers: HeaderMap,
    secret: String,
) -> Result<Response, Error> {
    let link = Link::lookup(&state, &route).await?;
    if link.password_hash.is_none() {
        return Err(Error::Missing);
    }
    let key = DelayKey::share(ip, &link.share_id);
    let _guard = key.lock().await;
    let deadline = key.deadline(&state).await?;
    let now = state.millis();
    if deadline > now {
        return Ok(link.locked(deadline, now));
    }
    let correct = password::verify(secret, link.password_hash.clone()).await?;
    // Hashing runs outside the writer lock. Cancellation, expiry or reuse can win.
    let tx = state.write_transaction().await?;
    let now = state.millis();
    tx.query_one_raw(sql!(
        "SELECT 1 FROM shares WHERE share_id=? AND route=? AND expires_ms>?",
        &link.share_id,
        route,
        now
    ))
    .await?
    .ok_or(Error::Missing)?;
    if !correct {
        let deadline = key.fail_in(&tx, now).await?;
        tx.commit().await?;
        return Ok(link.locked(deadline, now));
    }
    key.clear(&tx).await?;
    // Reuse only a token previously issued by this server. No account or IP is
    // required to keep the unlock when this profile visits another share.
    let existing = tx
        .query_one_raw(sql!(
            "SELECT digest FROM share_unlocks WHERE digest=? LIMIT 1",
            profile(&state, &headers)
        ))
        .await?;
    let mut response = link.details(&tx, now).await?;
    let token = if let Some(row) = existing {
        row.try_get::<String>("", "digest")?
    } else {
        let secret = password::random();
        let secure = if state.proxy.is_some() {
            "; Secure"
        } else {
            ""
        };
        let cookie = format!(
            "{}={secret}; Path=/; HttpOnly; SameSite=Strict{secure}",
            cookie_name(&state)
        );
        response.headers_mut().insert(
            header::SET_COOKIE,
            cookie.parse().map_err(|_| Error::Internal)?,
        );
        digest(&secret)
    };
    tx.execute_raw(sql!(
        "INSERT INTO share_unlocks(share_id,digest) VALUES(?,?) ON CONFLICT DO NOTHING",
        &link.share_id,
        token
    ))
    .await?;
    tx.commit().await?;
    Ok(response)
}
