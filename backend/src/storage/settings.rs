use crate::{
    identity::{audit::Action, Error},
    AppState,
};
use axum::{extract::State, http::HeaderMap, Json};
use sea_orm::{ConnectionTrait, FromQueryResult};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, FromQueryResult)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    pub global_slots: i64,
    pub sender_slots: i64,
    pub file_bytes: i64,
    pub total_bytes: i64,
    pub retries: i64,
    pub interruption_seconds: i64,
    pub lifetime_seconds: i64,
    pub cooldown_seconds: i64,
}

impl Settings {
    pub async fn read(db: &impl ConnectionTrait) -> Result<Self, Error> {
        let row = db.query_one_raw(sql!("SELECT global_slots,sender_slots,file_bytes,total_bytes,
            retries,interruption_seconds,lifetime_seconds,cooldown_seconds FROM storage_settings WHERE id=1"))
            .await?.ok_or(Error::Database)?;
        Ok(Self::from_query_result(&row, "")?)
    }

    fn validate(&self) -> Result<(), Error> {
        for value in [
            self.global_slots,
            self.sender_slots,
            self.interruption_seconds,
            self.lifetime_seconds,
            self.cooldown_seconds,
        ] {
            if !(1..=u32::MAX as i64).contains(&value) {
                return Err(Error::Invalid);
            }
        }
        for bytes in [self.file_bytes, self.total_bytes] {
            if !(100_000_000..=9_007_199_254_740_991).contains(&bytes) || bytes % 100_000_000 != 0 {
                return Err(Error::Invalid);
            }
        }
        if u32::try_from(self.retries).is_err() {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}

pub(super) async fn get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Settings>, Error> {
    let (tx, _) = state
        .authorize_admin(&headers, Action::ReadSettings, false)
        .await?;
    Ok(Json(Settings::read(&tx).await?))
}

pub(super) async fn update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Settings>,
) -> Result<Json<Settings>, Error> {
    let (tx, actor) = state
        .authorize_admin(&headers, Action::Settings, true)
        .await?;
    input.validate()?;
    let old = Settings::read(&tx).await?;
    tx.execute_raw(sql!(
        "UPDATE storage_settings SET global_slots=?,sender_slots=?,file_bytes=?,total_bytes=?,
        retries=?,interruption_seconds=?,lifetime_seconds=?,cooldown_seconds=? WHERE id=1",
        input.global_slots,
        input.sender_slots,
        input.file_bytes,
        input.total_bytes,
        input.retries,
        input.interruption_seconds,
        input.lifetime_seconds,
        input.cooldown_seconds
    ))
    .await?;
    macro_rules! audit_changes {
        ($($key:ident),*) => { $(
            if old.$key != input.$key {
                state.append_audit(&tx,Some(&actor),Action::Setting(stringify!($key),old.$key,input.$key),false).await?;
            }
        )* };
    }
    audit_changes!(
        global_slots,
        sender_slots,
        file_bytes,
        total_bytes,
        retries,
        interruption_seconds,
        lifetime_seconds,
        cooldown_seconds
    );
    tx.commit().await?;
    Ok(Json(input))
}

pub(super) async fn sender_limits(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, Error> {
    state.sender(&state.database, &headers).await?;
    let settings = Settings::read(&state.database).await?;
    Ok(Json(serde_json::json!({
        "file_bytes":settings.file_bytes,
        "lifetime_seconds":settings.lifetime_seconds
    })))
}
