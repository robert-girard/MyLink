//! SQLite owns admission and visibility. Files are private from creation through unlink.
mod lifecycle;
mod recipient;
mod settings;
mod upload;
pub(crate) use upload::candidate;

use crate::{identity::Error, AppState};
use axum::{
    extract::DefaultBodyLimit,
    http::HeaderMap,
    routing::{delete, get, post, put},
    Router,
};
use sea_orm::ConnectionTrait;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{watch, Mutex};

pub(crate) type Uploads = Arc<Mutex<HashMap<String, watch::Sender<bool>>>>;

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/storage/settings",
            get(settings::get).put(settings::update),
        )
        .route(
            "/api/receive/{route}",
            get(recipient::inspect).post(recipient::unlock),
        )
        .route("/api/uploads/limits", get(settings::sender_limits))
        .route("/api/uploads", post(upload::reserve))
        .route(
            "/api/uploads/{id}",
            put(upload::upload).delete(upload::abort),
        )
        .route(
            "/api/shares/{id}",
            get(lifecycle::read).delete(lifecycle::cancel),
        )
        .route("/api/admin/shares/{id}", delete(lifecycle::admin_cancel))
        // Limits JSON extractors only. The raw PUT body is measured as it arrives.
        .layer(DefaultBodyLimit::max(8192))
}

impl AppState {
    async fn sender(&self, db: &impl ConnectionTrait, headers: &HeaderMap) -> Result<i64, Error> {
        let actor = self.actor(db, headers).await?;
        if actor.temporary {
            return Err(Error::Forbidden);
        }
        Ok(actor.id)
    }
}

#[cfg(test)]
mod tests;
