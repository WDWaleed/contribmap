//! The embedded assets: traversal refused, API routes never shadowed, and the
//! fallback behaving like an app shell rather than a file server.

mod common;

use axum::body::Body;
use axum::http::StatusCode;
use common::{json, request, router, send, text};

#[tokio::test]
async fn a_traversal_is_refused_in_every_spelling() {
    for uri in [
        "/../Cargo.toml",
        "/%2e%2e/Cargo.toml",
        "/%2E%2E/Cargo.toml",
        "/assets/../../Cargo.toml",
        "/..%5cCargo.toml",
        "/..%2fCargo.toml",
    ] {
        let response = send(
            router(),
            request("GET", uri).body(Body::empty()).expect("a request"),
        )
        .await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
        let body = text(response).await;
        assert!(
            !body.contains("[package]"),
            "{uri} served a file from outside the embedded folder"
        );
    }
}

#[tokio::test]
async fn an_unknown_api_route_is_json_not_html() {
    // The SPA fallback must never answer for `/api`: a client would parse a page
    // as JSON and report a confusing parse error instead of a missing route.
    let response = send(
        router(),
        request("GET", "/api/nothing-here")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "not_found");
}

#[tokio::test]
async fn a_missing_file_with_an_extension_is_a_404() {
    let response = send(
        router(),
        request("GET", "/assets/index-abc12345.js")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_deep_link_is_answered_with_the_shell() {
    // `/year/2027` is a route inside the app, not a file.
    let response = send(
        router(),
        request("GET", "/year/2027")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = text(response).await;
    assert!(
        body.contains("<!doctype html>"),
        "expected an HTML shell, got {body}"
    );
}

#[tokio::test]
async fn the_root_answers_with_an_uncached_html_document() {
    // Which document is served depends on whether `web/dist` held a build when the
    // test binary was compiled — `rust-embed` reads from disk in a debug build, so
    // asserting the placeholder here would pass on a fresh clone and fail on a
    // developer's machine. The invariant that holds either way is what matters to
    // the browser: an HTML page that must not be cached. The placeholder's own
    // text is pinned by a unit test in `src/assets.rs`.
    let response = send(
        router(),
        request("GET", "/").body(Body::empty()).expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get("cache-control").unwrap(),
        "no-cache",
        "the shell must not be cached"
    );
    let body = text(response).await;
    assert!(
        body.contains("<!doctype html>"),
        "expected an HTML document, got {body}"
    );
}
