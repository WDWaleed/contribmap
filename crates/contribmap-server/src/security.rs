//! D18, enforced: a loopback server that only its own page can talk to.
//!
//! Three checks, in order, before any handler runs:
//!
//! 1. **`Host`** must be the address the server was started on. This is the
//!    DNS-rebinding defence: a page at `evil.example` can point its own name at
//!    `127.0.0.1`, and the browser will happily send the request — but the
//!    `Host` header will still say `evil.example`.
//! 2. **`Origin`** on anything that is not a read must be this server. A form
//!    on another page can POST cross-origin without a preflight; a `Host` check
//!    alone would let it through, because the *target* is still 127.0.0.1.
//! 3. **`Authorization: Bearer`** for every `/api` route. Static assets need no
//!    token — they are the page that reads the token out of the fragment.
//!
//! No CORS headers are ever set, so a cross-origin `fetch` cannot read a
//! response even if it somehow made the request.

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;
use crate::state::Shared;

/// A fresh token: 32 bytes from the OS source, hex encoded (256 bits, D18).
#[must_use]
pub fn new_token() -> String {
    let mut bytes = [0_u8; 32];
    if getrandom::fill(&mut bytes).is_err() {
        // The OS source failing is not something a loopback server can paper
        // over: without a token the API would be open to any local page.
        panic!("the OS random source is unavailable, so no token can be made");
    }
    let mut out = String::with_capacity(64);
    for byte in bytes {
        out.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
        out.push(char::from_digit(u32::from(byte & 0x0f), 16).unwrap_or('0'));
    }
    out
}

/// Compares two strings without an early exit.
///
/// `==` on strings stops at the first differing byte, which leaks how much of a
/// guess was right. The token is short enough that this is cheap.
#[must_use]
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0_u8;
    for (a, b) in left.iter().zip(right) {
        difference |= a ^ b;
    }
    difference == 0
}

/// Whether a path is part of the API.
#[must_use]
pub fn is_api(path: &str) -> bool {
    path == "/api" || path.starts_with("/api/")
}

/// The token in an `Authorization` header, if it is a bearer one.
#[must_use]
pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// Whether the `Host` header names this server.
#[must_use]
pub fn host_allowed(headers: &HeaderMap, port: u16) -> bool {
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")
}

/// Whether a request may proceed, from its `Origin` alone.
///
/// A missing `Origin` is allowed for writes: command-line clients do not send
/// one, and a browser always does on a cross-origin write.
#[must_use]
pub fn origin_allowed(method: &Method, headers: &HeaderMap, port: u16) -> bool {
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        return true;
    }
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        return true;
    };
    origin == format!("http://127.0.0.1:{port}") || origin == format!("http://localhost:{port}")
}

/// The guard every request passes through.
pub async fn guard(State(state): State<Shared>, request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let api = is_api(&path);

    if !host_allowed(request.headers(), state.port) {
        return ApiError::forbidden(
            "host_not_allowed",
            format!(
                "this server answers to `127.0.0.1:{}` and `localhost:{}` only",
                state.port, state.port
            ),
        )
        .into_response();
    }

    if !origin_allowed(request.method(), request.headers(), state.port) {
        return ApiError::forbidden(
            "origin_not_allowed",
            "a write from another origin is refused; this server accepts requests from its own page only",
        )
        .into_response();
    }

    if api {
        let presented = bearer(request.headers()).unwrap_or_default();
        if !constant_time_eq(presented.as_bytes(), state.token.as_bytes()) {
            return ApiError::unauthorized().into_response();
        }
    }

    let mut response = next.run(request).await;
    if api {
        // A cached API answer is a stale answer wearing a fresh face (D18).
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("no-store"),
        );
    }
    response
}
