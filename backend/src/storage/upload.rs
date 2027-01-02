use super::{lifecycle::digest, settings::Settings};
use crate::{
    identity::{password, Error},
    operations, AppState,
};
use axum::{
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use futures_util::StreamExt;
use rand_core::{OsRng, RngCore};
use sea_orm::{ConnectionTrait, FromQueryResult};
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use tokio::{
    fs::{File, OpenOptions},
    io::AsyncWriteExt,
    sync::{oneshot, watch},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    file_name: String,
    bytes: i64,
    password: Option<String>,
    reference: Option<String>,
    lifetime_seconds: Option<i64>,
}

fn limit(key: &'static str, maximum: i64) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(json!({"limit":key,"maximum":maximum})),
    )
        .into_response()
}

pub(super) async fn reserve(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Request>,
) -> Result<Response, Error> {
    state.sender(&state.database, &headers).await?;
    if input.file_name.is_empty()
        || input.file_name.contains(char::is_control)
        || input.bytes < 0
        || input
            .reference
            .as_ref()
            .is_some_and(|s| s.chars().count() > 100)
    {
        return Err(Error::Invalid);
    }
    let hash = match input.password {
        Some(secret) => Some(password::hash_share(secret).await?),
        None => None,
    };
    state.maintain_storage().await?;
    let tx = state.write_transaction().await?;
    let sender = state.sender(&tx, &headers).await?;
    let settings = Settings::read(&tx).await?;
    let lifetime = input.lifetime_seconds.unwrap_or(settings.lifetime_seconds);
    if !(1..=settings.lifetime_seconds).contains(&lifetime) {
        return Ok(limit("lifetime_seconds", settings.lifetime_seconds));
    }
    if input.bytes > settings.file_bytes {
        return Ok(limit("file_bytes", settings.file_bytes));
    }
    let usage = tx
        .query_one_raw(sql!(
            "WITH slots AS (
            SELECT sender_id FROM reservations UNION ALL
            SELECT sender_id FROM share_records WHERE removed_ms IS NULL)
        SELECT count(*) AS slots,count(*) FILTER (WHERE sender_id=?) AS personal,
            (SELECT coalesce(sum(bytes),0) FROM objects) AS charged FROM slots",
            sender
        ))
        .await?
        .ok_or(Error::Database)?;
    if usage.try_get::<i64>("", "slots")? >= settings.global_slots {
        return Ok(limit("global_slots", settings.global_slots));
    }
    if usage.try_get::<i64>("", "personal")? >= settings.sender_slots {
        return Ok(limit("sender_slots", settings.sender_slots));
    }
    if input.bytes > settings.total_bytes - usage.try_get::<i64>("", "charged")? {
        return Ok(limit("total_bytes", settings.total_bytes));
    }
    let upload = password::random();
    let object = password::random();
    let start_by = state.millis() + 600_000;
    tx.execute_raw(sql!(
        "INSERT INTO objects(object_id,bytes) VALUES(?,?)",
        &object,
        input.bytes
    ))
    .await?;
    tx.execute_raw(sql!(
        "INSERT INTO reservations(upload_id,object_id,sender_id,file_name,password_hash,
        reference,lifetime_seconds,start_by_ms) VALUES(?,?,?,?,?,?,?,?)",
        &upload,
        object,
        sender,
        input.file_name,
        hash,
        input.reference,
        lifetime,
        start_by
    ))
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({"upload_id":upload,"start_by_ms":start_by})),
    )
        .into_response())
}

pub(super) async fn abort(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, Error> {
    let tx = state.write_transaction().await?;
    let sender = state.sender(&tx, &headers).await?;
    if tx
        .execute_raw(sql!(
            "DELETE FROM reservations WHERE upload_id=? AND sender_id=?",
            id,
            sender
        ))
        .await?
        .rows_affected()
        == 0
    {
        return Err(Error::Missing);
    }
    tx.commit().await?;
    state.cleanup().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(FromQueryResult)]
struct Transfer {
    upload_id: String,
    object_id: String,
    bytes: i64,
}

pub(super) async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: Body,
) -> Result<Response, Error> {
    // The worker owns cleanup even if Hyper drops the handler on disconnect.
    let (mut result, receiver) = oneshot::channel();
    tokio::spawn(async move {
        let outcome = state.receive(headers, id, body, &mut result).await;
        let _ = result.send(outcome);
    });
    receiver.await.map_err(|_| Error::Internal)?
}

impl AppState {
    async fn receive(
        &self,
        headers: HeaderMap,
        id: String,
        body: Body,
        request: &mut oneshot::Sender<Result<Response, Error>>,
    ) -> Result<Response, Error> {
        let tx = self.write_transaction().await?;
        let sender = self.sender(&tx, &headers).await?;
        let row = tx
            .query_one_raw(sql!(
                "SELECT upload_id,object_id,bytes FROM reservations JOIN objects USING(object_id)
            WHERE upload_id=? AND sender_id=? AND start_by_ms>?",
                &id,
                sender,
                self.millis()
            ))
            .await?
            .ok_or(Error::Missing)?;
        let transfer = Transfer::from_query_result(&row, "")?;
        tx.execute_raw(sql!(
            "UPDATE reservations SET start_by_ms=NULL WHERE upload_id=?",
            &id
        ))
        .await?;
        // Register before releasing the writer lock so abort cannot miss a pending open.
        let (stop, mut canceled) = watch::channel(false);
        self.uploads
            .lock()
            .await
            .insert(transfer.object_id.clone(), stop);
        let result = async {
            tx.commit().await?;
            transfer.write(self, body, &mut canceled, request).await?;
            self.publish(&headers, &id).await
        }
        .await;
        drop(canceled);
        self.uploads.lock().await.remove(&transfer.object_id);
        if result.is_err() {
            self.database
                .execute_raw(sql!(
                    "DELETE FROM reservations WHERE upload_id=?",
                    transfer.upload_id
                ))
                .await?;
            self.cleanup().await?;
        }
        result
    }

    async fn publish(&self, headers: &HeaderMap, id: &str) -> Result<Response, Error> {
        let tx = self.write_transaction().await?;
        let sender = self.sender(&tx, headers).await?;
        let now = self.millis();
        let share = password::random();
        let inserted = tx.execute_raw(sql!(
            "INSERT INTO share_records(share_id,sender_id,reference,available_ms)
            SELECT ?,sender_id,reference,? FROM reservations WHERE upload_id=? AND sender_id=? AND start_by_ms IS NULL",
            &share,now,id,sender
        )).await?;
        if inserted.rows_affected() != 1 {
            return Err(Error::Missing);
        }
        tx.execute_raw(sql!("DELETE FROM cooldowns WHERE until_ms<=?", now))
            .await?;
        let route = loop {
            let route = (self.candidate)();
            let hash = digest(&tx, &route).await?;
            let row = tx.execute_raw(sql!(
                "INSERT INTO shares(share_id,object_id,route,file_name,password_hash,
                expires_ms,retries,interruption_seconds)
                SELECT ?,r.object_id,?,r.file_name,r.password_hash,?+1000*r.lifetime_seconds,s.retries,s.interruption_seconds
                FROM reservations r CROSS JOIN storage_settings s
                WHERE r.upload_id=? AND NOT EXISTS(SELECT 1 FROM cooldowns WHERE digest=?)
                ON CONFLICT(route) DO NOTHING",
                &share,&route,now,id,hash
            )).await?;
            if row.rows_affected() == 1 {
                break route;
            }
        };
        tx.execute_raw(sql!(
            "UPDATE objects SET share_id=? WHERE object_id=(
                SELECT object_id FROM reservations WHERE upload_id=?)",
            &share,
            id
        ))
        .await?;
        tx.execute_raw(sql!("DELETE FROM reservations WHERE upload_id=?", id))
            .await?;
        let row = tx.query_one_raw(sql!(
            "SELECT expires_ms,reference FROM shares JOIN share_records USING(share_id) WHERE share_id=?",
            &share
        )).await?.ok_or(Error::Database)?;
        let expires: i64 = row.try_get("", "expires_ms")?;
        let reference: Option<String> = row.try_get("", "reference")?;
        tx.commit().await?;
        operations::share("share.publish", &share);
        let mut response = Json(
            json!({"share_id":share,"route":format!("/{route}"),"reference":reference,
            "available_ms":now,"expires_ms":expires}),
        )
        .into_response();
        response
            .extensions_mut()
            .insert(operations::Resolved(share));
        Ok(response)
    }
}

impl Transfer {
    async fn write(
        &self,
        state: &AppState,
        body: Body,
        canceled: &mut watch::Receiver<bool>,
        request: &mut oneshot::Sender<Result<Response, Error>>,
    ) -> Result<(), Error> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options
            .open(state.files.join(&self.object_id))
            .await
            .map_err(|_| Error::Internal)?;
        let mut stream = body.into_data_stream();
        let mut remaining = self.bytes;
        loop {
            let chunk = tokio::select! {
                biased;
                _ = canceled.changed() => return Err(Error::Missing),
                _ = request.closed() => return Err(Error::Invalid),
                result = tokio::time::timeout(Duration::from_secs(60),stream.next()) => result.map_err(|_|Error::Invalid)?,
            };
            let Some(chunk) = chunk else { break };
            let data = chunk.map_err(|_| Error::Invalid)?;
            let length = i64::try_from(data.len()).map_err(|_| Error::Invalid)?;
            if length > remaining {
                return Err(Error::Invalid);
            }
            remaining -= length;
            file.write_all(&data).await.map_err(|_| Error::Internal)?;
        }
        if remaining != 0 {
            return Err(Error::Invalid);
        }
        file.flush().await.map_err(|_| Error::Internal)?;
        file.sync_all().await.map_err(|_| Error::Internal)?;
        #[cfg(unix)]
        File::open(&state.files)
            .await
            .map_err(|_| Error::Internal)?
            .sync_all()
            .await
            .map_err(|_| Error::Internal)?;
        Ok(())
    }
}

pub(crate) fn candidate() -> String {
    // Five independent, uniform 11-bit indices into a 2048-word lowercase dictionary.
    let words = bip39::Language::English.word_list();
    (0..5)
        .map(|_| words[(OsRng.next_u32() & 2047) as usize])
        .collect::<Vec<_>>()
        .join("-")
}
