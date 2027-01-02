//! Root-only inspection and retention for administrative events.
use super::{audit::Action, AppState, Error};
use axum::{
    extract::{Query, State},
    http::HeaderMap,
    routing::get,
    Json, Router,
};
use sea_orm::{ConnectionTrait, DbErr, FromQueryResult};
use serde::{Deserialize, Serialize};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/audit", get(list))
        .route("/api/audit/retention", get(policy).put(update))
}

const DAY_MS: i64 = 86_400_000;

async fn days(db: &impl ConnectionTrait) -> Result<i64, DbErr> {
    db.query_one_raw(sql!("SELECT days FROM audit_policy WHERE id=1"))
        .await?
        .ok_or_else(|| DbErr::RecordNotFound("audit policy".into()))?
        .try_get("", "days")
}

async fn purge(db: &impl ConnectionTrait, now: i64) -> Result<(), DbErr> {
    // Evaluate the policy inside the DELETE to avoid racing a settings change.
    db.execute_raw(sql!(
        "DELETE FROM audit_events WHERE time_ms <= ? - ? * (SELECT days FROM audit_policy WHERE id=1)",
        now, DAY_MS
    )).await?;
    Ok(())
}

impl AppState {
    pub async fn purge_audit(&self) -> Result<(), DbErr> {
        purge(&self.database, self.millis()).await
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    days: i64,
}

async fn policy(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<Policy>, Error> {
    let (tx, _) = state
        .authorize_admin(&headers, Action::ReadPolicy, false)
        .await?;
    let days = days(&tx).await?;
    tx.commit().await?;
    Ok(Json(Policy { days }))
}

async fn update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<Policy>,
) -> Result<Json<Policy>, Error> {
    let (tx, actor) = state
        .authorize_admin(&headers, Action::SetPolicy(None), true)
        .await?;
    if !(1..=i64::from(u32::MAX)).contains(&input.days) {
        return Err(Error::Invalid);
    }
    let old = days(&tx).await?;
    let now = state.millis();
    // An increase must never bring back records awaiting the next scheduled sweep.
    purge(&tx, now).await?;
    tx.execute_raw(sql!(
        "UPDATE audit_policy SET days=? WHERE id=1",
        input.days
    ))
    .await?;
    if input.days < old {
        purge(&tx, now).await?;
    }
    state
        .commit_action(tx, Some(&actor), Action::SetPolicy(Some((old, input.days))))
        .await?;
    Ok(Json(input))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Filter {
    before_id: Option<i64>,
    actor_id: Option<i64>,
    actor_role: Option<String>,
    action: Option<String>,
    target: Option<String>,
    result: Option<String>,
    from_ms: Option<i64>,
    until_ms: Option<i64>,
    q: Option<String>,
}

#[derive(FromQueryResult, Serialize)]
struct Event {
    id: i64,
    time_ms: i64,
    actor_id: Option<i64>,
    actor_role: String,
    action: String,
    target: String,
    result: String,
    previous_days: Option<i64>,
    new_days: Option<i64>,
    previous_value: Option<i64>,
    new_value: Option<i64>,
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(f): Query<Filter>,
) -> Result<Json<Vec<Event>>, Error> {
    let (tx, _) = state
        .authorize_admin(&headers, Action::ReadAudit, false)
        .await?;
    // The expiry boundary also applies between scheduled purges.
    let cutoff = state.millis() - days(&tx).await? * DAY_MS;
    let rows = tx
        .query_all_raw(sql!(
            "SELECT id,time_ms,actor_id,actor_role,action,target,result,previous_days,new_days,previous_value,new_value
         FROM audit_events WHERE time_ms > ?1
         AND (?2 IS NULL OR id < ?2)
         AND (?3 IS NULL OR actor_id = ?3)
         AND (?4 IS NULL OR actor_role = ?4)
         AND (?5 IS NULL OR action = ?5)
         AND (?6 IS NULL OR target = ?6)
         AND (?7 IS NULL OR result = ?7)
         AND (?8 IS NULL OR time_ms >= ?8)
         AND (?9 IS NULL OR time_ms < ?9)
         AND (?10 IS NULL OR instr(actor_role || ' ' || coalesce(actor_id,'') || ' ' ||
             action || ' ' || target || ' ' || result, lower(?10)) > 0)
         ORDER BY id DESC LIMIT 100",
            cutoff,
            f.before_id,
            f.actor_id,
            f.actor_role,
            f.action,
            f.target,
            f.result,
            f.from_ms,
            f.until_ms,
            f.q
        ))
        .await?;
    let events = rows
        .iter()
        .map(|row| Event::from_query_result(row, ""))
        .collect::<Result<Vec<_>, _>>()?;
    tx.commit().await?;
    Ok(Json(events))
}
