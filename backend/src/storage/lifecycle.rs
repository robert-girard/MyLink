use crate::{
    identity::{audit::Action, session::Account, Error},
    operations, AppState,
};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use hmac::{Hmac, Mac};
use sea_orm::{ConnectionTrait, DatabaseTransaction, FromQueryResult};
use sha2::Sha256;

pub(super) async fn digest(tx: &DatabaseTransaction, route: &str) -> Result<Vec<u8>, Error> {
    let key: Vec<u8> = tx
        .query_one_raw(sql!("SELECT cooldown_key FROM storage_settings"))
        .await?
        .ok_or(Error::Database)?
        .try_get("", "cooldown_key")?;
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).map_err(|_| Error::Internal)?;
    mac.update(route.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

#[derive(FromQueryResult)]
struct Active {
    share_id: String,
    route: String,
    sender_id: i64,
    expires_ms: i64,
}

pub(crate) struct Removed {
    id: String,
    operation: &'static str,
}

impl Removed {
    fn audit_action(&self) -> Result<Action, Error> {
        let mut bytes = [0u8; 32];
        hex::decode_to_slice(&self.id, &mut bytes).map_err(|_| Error::Database)?;
        Ok(Action::Cancel(Some(bytes)))
    }

    pub(crate) fn log(&self) {
        operations::share(self.operation, &self.id);
    }
}

#[derive(Clone, Copy)]
enum Cause {
    Canceled,
    Expired,
    // Phase 5 supplies these outcomes at the end of an attempt or retry window.
    #[allow(dead_code)]
    RetryDeadline,
    #[allow(dead_code)]
    RetryLimit,
}

async fn remove(
    tx: &DatabaseTransaction,
    share: Active,
    now: i64,
    cause: Cause,
) -> Result<Removed, Error> {
    let (cause, operation) = match cause {
        Cause::Expired => ("expired", "share.expire"),
        Cause::Canceled => ("canceled", "share.cancel"),
        Cause::RetryDeadline => ("retry_deadline", "share.retry_deadline"),
        Cause::RetryLimit => ("retry_limit", "share.retry_limit"),
    };
    let id = share.share_id;
    let hash = digest(tx, &share.route).await?;
    tx.execute_raw(sql!(
        "INSERT INTO cooldowns SELECT ?, ? + 1000*cooldown_seconds FROM storage_settings",
        hash,
        now
    ))
    .await?;
    tx.execute_raw(sql!(
        "UPDATE share_records SET removed_ms=?,cause=? WHERE share_id=?",
        now,
        cause,
        &id
    ))
    .await?;
    tx.execute_raw(sql!(
        "DELETE FROM password_delays WHERE scope='share' AND subject=?",
        &id
    ))
    .await?;
    tx.execute_raw(sql!("DELETE FROM shares WHERE share_id=?", &id))
        .await?;
    Ok(Removed { id, operation })
}

impl AppState {
    pub(crate) async fn cancel_account(
        &self,
        tx: &DatabaseTransaction,
        sender: i64,
        actor: &Account,
    ) -> Result<Vec<Removed>, Error> {
        tx.execute_raw(sql!("DELETE FROM reservations WHERE sender_id=?", sender))
            .await?;
        let rows = tx
            .query_all_raw(sql!(
                "SELECT share_id,route,sender_id,expires_ms FROM shares
            JOIN share_records USING(share_id) WHERE sender_id=?",
                sender
            ))
            .await?;
        let mut removed = Vec::new();
        let now = self.millis();
        for row in rows {
            let share = Active::from_query_result(&row, "")?;
            let canceled = share.expires_ms > now;
            let cause = if canceled {
                Cause::Canceled
            } else {
                Cause::Expired
            };
            let event = remove(tx, share, now, cause).await?;
            if canceled {
                self.append_audit(tx, Some(actor), event.audit_action()?, false)
                    .await?;
            }
            removed.push(event);
        }
        Ok(removed)
    }

    /// Run only at server startup. The administrative CLI can run alongside a live server.
    pub async fn recover_storage(&self) -> Result<(), Error> {
        self.database
            .execute_raw(sql!("DELETE FROM reservations"))
            .await?;
        self.maintain_storage().await
    }

    pub async fn maintain_storage(&self) -> Result<(), Error> {
        let tx = self.write_transaction().await?;
        let now = self.millis();
        tx.execute_raw(sql!("DELETE FROM reservations WHERE start_by_ms<=?", now))
            .await?;
        tx.execute_raw(sql!("DELETE FROM cooldowns WHERE until_ms<=?", now))
            .await?;
        tx.execute_raw(sql!(
            "DELETE FROM share_records WHERE removed_ms<=?",
            now - 604_800_000
        ))
        .await?;
        let rows = tx
            .query_all_raw(sql!(
                "SELECT share_id,route,sender_id,expires_ms FROM shares
            JOIN share_records USING(share_id) WHERE expires_ms<=?",
                now
            ))
            .await?;
        let mut expired = Vec::new();
        for row in rows {
            expired.push(
                remove(
                    &tx,
                    Active::from_query_result(&row, "")?,
                    now,
                    Cause::Expired,
                )
                .await?,
            );
        }
        tx.commit().await?;
        for event in expired {
            event.log();
        }
        self.cleanup().await
    }

    // No transition can reattach an unreferenced object. A crash between unlink and
    // DELETE is harmless: the next pass treats an absent file as already deleted.
    pub(crate) async fn cleanup(&self) -> Result<(), Error> {
        let pending = self
            .database
            .query_all_raw(sql!(
                "SELECT object_id,share_id FROM objects
            WHERE NOT EXISTS (SELECT 1 FROM shares s WHERE s.object_id=objects.object_id)
            AND NOT EXISTS (SELECT 1 FROM reservations r WHERE r.object_id=objects.object_id)"
            ))
            .await?;
        for row in pending {
            let object: String = row.try_get("", "object_id")?;
            let id: Option<String> = row.try_get("", "share_id")?;
            let writer = self.uploads.lock().await.get(&object).cloned();
            if let Some(writer) = writer {
                writer.send_replace(true);
                writer.closed().await;
            }
            let path = self.files.join(&object);
            if let Err(error) = tokio::fs::remove_file(&path).await {
                if error.kind() != std::io::ErrorKind::NotFound {
                    operations::cleanup_failure(id.as_deref());
                    // Charge a partial upload at its actual size once the writer is gone.
                    // If the file cannot be inspected, keep the original charge.
                    if id.is_none() {
                        if let Ok(metadata) = tokio::fs::symlink_metadata(&path).await {
                            if metadata.is_file() {
                                self.database
                                    .execute_raw(sql!(
                                        "UPDATE objects SET bytes=min(bytes,?) WHERE object_id=?",
                                        metadata.len() as i64,
                                        &object
                                    ))
                                    .await?;
                            }
                        }
                    }
                    continue;
                }
            }
            self.database
                .execute_raw(sql!("DELETE FROM objects WHERE object_id=?", object))
                .await?;
        }
        Ok(())
    }
}

pub(super) async fn cancel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, Error> {
    cancel_share(state, headers, id, false).await
}

pub(super) async fn admin_cancel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, Error> {
    cancel_share(state, headers, id, true).await
}

async fn cancel_share(
    state: AppState,
    headers: HeaderMap,
    id: String,
    admin: bool,
) -> Result<Response, Error> {
    let (tx, actor) = if admin {
        let (tx, actor) = state
            .authorize_admin(&headers, Action::Cancel(None), true)
            .await?;
        (tx, Some(actor))
    } else {
        (state.write_transaction().await?, None)
    };

    let owner = if admin {
        None
    } else {
        Some(state.sender(&tx, &headers).await?)
    };
    let row = tx
        .query_one_raw(sql!(
            "SELECT share_id,route,sender_id,expires_ms FROM shares
        JOIN share_records USING(share_id) WHERE share_id=?",
            id
        ))
        .await?
        .ok_or(Error::Missing)?;
    let share = Active::from_query_result(&row, "")?;
    if owner.is_some_and(|sender| share.sender_id != sender) {
        return Err(Error::Missing);
    }
    let now = state.millis();
    let expired = share.expires_ms <= now;
    let cause = if expired {
        Cause::Expired
    } else {
        Cause::Canceled
    };
    let removed = remove(&tx, share, now, cause).await?;
    if admin && !expired {
        state
            .append_audit(&tx, actor.as_ref(), removed.audit_action()?, false)
            .await?;
    }
    tx.commit().await?;
    removed.log();
    state.cleanup().await?;
    let mut response = if expired {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::NO_CONTENT
    }
    .into_response();
    response
        .extensions_mut()
        .insert(operations::Resolved(removed.id));
    Ok(response)
}

/// Only a sender can retrieve their own publication, including after a restart.
pub(super) async fn read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, Error> {
    let tx = state.write_transaction().await?;
    let sender = state.sender(&tx, &headers).await?;
    let row = tx.query_one_raw(sql!(
        "SELECT s.share_id,s.route,s.expires_ms,s.file_name,r.sender_id,r.reference,r.available_ms,o.bytes
        FROM shares s JOIN share_records r ON r.share_id=s.share_id JOIN objects o ON o.object_id=s.object_id
        WHERE s.share_id=? AND r.sender_id=?",
        id,sender
    )).await?.ok_or(Error::Missing)?;
    let share = Active::from_query_result(&row, "")?;
    let now = state.millis();
    let (mut response, id) = if share.expires_ms <= now {
        let event = remove(&tx, share, now, Cause::Expired).await?;
        tx.commit().await?;
        event.log();
        state.cleanup().await?;
        (StatusCode::NOT_FOUND.into_response(), event.id)
    } else {
        let data = serde_json::json!({
            "share_id":share.share_id, "route":format!("/{}",share.route), "expires_ms":share.expires_ms,
            "reference":row.try_get::<Option<String>>("","reference")?, "available_ms":row.try_get::<i64>("","available_ms")?,
            "file_name":row.try_get::<String>("","file_name")?, "bytes":row.try_get::<i64>("","bytes")?
        });
        tx.commit().await?;
        (Json(data).into_response(), share.share_id)
    };
    response.extensions_mut().insert(operations::Resolved(id));
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::tests::Site;

    #[tokio::test]
    async fn retry_outcomes_preserve_last_full_send() {
        for (cause, expected) in [
            (Cause::RetryDeadline, "retry_deadline"),
            (Cause::RetryLimit, "retry_limit"),
        ] {
            let s = Site::new().await;
            s.publish(3).await;
            let tx = s.state.write_transaction().await.unwrap();
            tx.execute_unprepared("UPDATE share_records SET last_full_ms=2000")
                .await
                .unwrap();
            let row = tx.query_one_raw(sql!(
                "SELECT share_id,route,sender_id,expires_ms FROM shares JOIN share_records USING(share_id)"
            )).await.unwrap().unwrap();
            remove(
                &tx,
                Active::from_query_result(&row, "").unwrap(),
                62000,
                cause,
            )
            .await
            .unwrap();
            tx.commit().await.unwrap();
            let history = s.row("SELECT * FROM share_records").await;
            assert_eq!(history.try_get::<i64>("", "last_full_ms").unwrap(), 2000);
            assert_eq!(history.try_get::<String>("", "cause").unwrap(), expected);
        }
    }
}
