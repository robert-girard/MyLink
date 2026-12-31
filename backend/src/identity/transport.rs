use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use std::net::{IpAddr, SocketAddr};

fn single<'a>(headers: &'a HeaderMap, key: &str) -> Option<&'a str> {
    let mut values = headers.get_all(key).iter();
    let first = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(first)
}

pub(crate) async fn guard(
    State(proxy): State<Option<IpAddr>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let headers = request.headers();
    let ip = match proxy {
        Some(trusted)
            if peer.ip() == trusted && single(headers, "x-forwarded-proto") == Some("https") =>
        {
            single(headers, "x-forwarded-for")
                .and_then(|v| v.parse::<IpAddr>().ok())
                .ok_or(StatusCode::FORBIDDEN)?
        }
        None if peer.ip().is_loopback() => peer.ip(),
        _ => return Err(StatusCode::FORBIDDEN),
    };
    if !request.method().is_safe() && single(headers, "x-mylink") != Some("1") {
        return Err(StatusCode::FORBIDDEN);
    }
    request.extensions_mut().insert(ip.to_canonical());
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    Ok(response)
}
