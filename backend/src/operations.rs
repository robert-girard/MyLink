//! Only these fields reach stdout. Never format a request, a rejection or a DB error.
use axum::{
    extract::{MatchedPath, Request},
    http::{Method, StatusCode},
    middleware::Next,
    response::Response,
};
use rand_core::{OsRng, RngCore};
use serde::Serialize;
use std::{
    io::{self, Write},
    time::{Instant, SystemTime},
};

#[derive(Serialize)]
struct Event {
    time_ms: u128,
    level: &'static str,
    operation: &'static str,
    result: &'static str,
    #[serde(flatten)]
    request: Option<Http>,
}

#[derive(Serialize)]
struct Http {
    request_id: String,
    method: &'static str,
    status: u16,
    duration_ms: u128,
}

fn emit(level: &'static str, operation: &'static str, result: &'static str, request: Option<Http>) {
    let event = Event {
        time_ms: SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
        level,
        operation,
        result,
        request,
    };
    // Write whole lines under one lock. A closed collector must not panic a handler.
    if let Ok(line) = serde_json::to_string(&event) {
        let _ = writeln!(io::stdout().lock(), "{line}");
    }
}

pub fn failure(operation: &'static str, reason: &'static str) {
    emit("ERROR", operation, reason, None);
}

pub fn listening() {
    emit("INFO", "server.start", "listening", None);
}

fn operation(request: &Request) -> &'static str {
    let path = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str);
    match path {
        Some("/api/health") => "health",
        Some("/api/login") => "session.login",
        Some("/api/logout") => "session.logout",
        Some("/api/session") => "session.read",
        Some("/api/delay") => "session.delay",
        Some("/api/password") => "password.replace",
        Some("/api/accounts") if request.method() == Method::POST => "account.create",
        Some("/api/accounts") => "account.list",
        Some("/api/accounts/{id}") => "account.remove",
        Some("/api/accounts/{id}/reset") => "account.reset",
        Some("/api/accounts/{id}/role") => "account.role",
        _ => "http.fallback",
    }
}

pub async fn record(request: Request, next: Next) -> Response {
    let start = Instant::now();
    let operation = operation(&request);
    // Extension methods are arbitrary user input.
    let method = match *request.method() {
        Method::GET => "GET",
        Method::HEAD => "HEAD",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        Method::DELETE => "DELETE",
        Method::OPTIONS => "OPTIONS",
        _ => "OTHER",
    };
    let mut id = [0; 16];
    OsRng.fill_bytes(&mut id);
    let response = next.run(request).await;
    let status = response.status();
    let (level, result) = match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => ("WARN", "denied"),
        StatusCode::TOO_MANY_REQUESTS => ("WARN", "throttled"),
        StatusCode::NOT_FOUND => ("INFO", "missing"),
        s if s.is_server_error() => ("ERROR", "failure"),
        s if s.is_client_error() => ("WARN", "rejected"),
        s if s.is_redirection() => ("INFO", "redirect"),
        _ => ("INFO", "ok"),
    };
    emit(
        level,
        operation,
        result,
        Some(Http {
            request_id: hex::encode(id),
            method,
            status: status.as_u16(),
            duration_ms: start.elapsed().as_millis(),
        }),
    );
    response
}
