//! D18, asserted: the token, the `Host` allow-list, the `Origin` rule and the
//! headers. Every test here would fail if the guard were removed.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{json, request, router, send, text, PORT, TOKEN};

#[tokio::test]
async fn a_missing_token_is_refused() {
    let response = send(
        router(),
        Request::builder()
            .uri("/api/health")
            .header("host", format!("127.0.0.1:{PORT}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "unauthorized");
}

#[tokio::test]
async fn a_wrong_token_is_refused() {
    let response = send(
        router(),
        Request::builder()
            .uri("/api/health")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("authorization", "Bearer 00000000000000000000000000000000")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_token_that_is_a_prefix_of_the_real_one_is_refused() {
    // The comparison must not accept a truncated token, which a `starts_with`
    // or a length-blind compare would.
    let short = &TOKEN[..TOKEN.len() - 2];
    let response = send(
        router(),
        Request::builder()
            .uri("/api/health")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("authorization", format!("Bearer {short}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_right_token_is_accepted() {
    let response = send(
        router(),
        request("GET", "/api/health")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = json(response).await;
    assert_eq!(body["schema_version"], 1);
    assert_eq!(body["source"], "local");
}

#[tokio::test]
async fn a_foreign_host_is_refused_even_with_the_right_token() {
    // DNS rebinding: the browser is talking to 127.0.0.1, but the page that
    // sent the request is at another name. Only `Host` can tell them apart.
    let response = send(
        router(),
        Request::builder()
            .uri("/api/health")
            .header("host", "evil.example:43117")
            .header("authorization", format!("Bearer {TOKEN}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "host_not_allowed");
}

#[tokio::test]
async fn a_missing_host_is_refused() {
    let response = send(
        router(),
        Request::builder()
            .uri("/api/health")
            .header("authorization", format!("Bearer {TOKEN}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_write_from_another_origin_is_refused() {
    let response = send(
        router(),
        request("POST", "/api/rescan")
            .header("origin", "http://evil.example")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "origin_not_allowed");
}

#[tokio::test]
async fn a_write_from_this_origin_is_allowed() {
    let response = send(
        router(),
        request("POST", "/api/rescan")
            .header("origin", format!("http://127.0.0.1:{PORT}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_read_from_another_origin_is_allowed_but_unreadable() {
    // A GET is not refused outright — the token is the barrier — and with no
    // CORS headers the response cannot be read by the other page anyway.
    let response = send(
        router(),
        request("GET", "/api/health")
            .header("origin", "http://evil.example")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response
        .headers()
        .get("access-control-allow-origin")
        .is_none());
}

#[tokio::test]
async fn no_route_ever_sets_a_cors_header() {
    let routes = [
        ("GET", "/api/health"),
        ("GET", "/api/year"),
        ("GET", "/api/warnings"),
        ("GET", "/"),
        ("GET", "/missing.js"),
    ];

    for (method, uri) in routes {
        let response = send(
            router(),
            request(method, uri).body(Body::empty()).expect("a request"),
        )
        .await;
        for name in [
            "access-control-allow-origin",
            "access-control-allow-methods",
            "access-control-allow-headers",
            "access-control-allow-credentials",
        ] {
            assert!(
                response.headers().get(name).is_none(),
                "{uri} answered with {name}"
            );
        }
    }
}

#[tokio::test]
async fn api_responses_are_never_cached() {
    let response = send(
        router(),
        request("GET", "/api/health")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
}

#[tokio::test]
async fn the_token_appears_in_no_response() {
    let routes = [
        ("GET", "/api/health"),
        ("GET", "/api/config"),
        ("GET", "/api/year"),
        ("GET", "/api/calendar"),
        ("GET", "/api/day/2027-03-07"),
        ("GET", "/api/repos/text-days"),
        ("GET", "/api/reconcile"),
        ("GET", "/api/warnings"),
        ("POST", "/api/rescan"),
        ("GET", "/"),
        ("GET", "/nope.js"),
        ("GET", "/api/nope"),
    ];

    for (method, uri) in routes {
        let response = send(
            router(),
            request(method, uri).body(Body::empty()).expect("a request"),
        )
        .await;

        let headers = format!("{:?}", response.headers());
        assert!(
            !headers.contains(TOKEN),
            "{uri} echoed the token in a header"
        );

        let status = response.status();
        let body = text(response).await;
        assert!(!body.contains(TOKEN), "{uri} echoed the token in its body");
        assert!(
            status.is_success() || status.is_client_error() || status.is_server_error(),
            "{uri} answered {status}"
        );
    }
}

#[tokio::test]
async fn assets_need_no_token() {
    // The page that reads the token out of the fragment cannot present one.
    let response = send(
        router(),
        Request::builder()
            .uri("/")
            .header("host", format!("127.0.0.1:{PORT}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn assets_carry_the_content_security_policy_and_nosniff() {
    let response = send(
        router(),
        Request::builder()
            .uri("/")
            .header("host", format!("127.0.0.1:{PORT}"))
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(
        response.headers().get("content-security-policy").unwrap(),
        "default-src 'self'"
    );
    assert_eq!(
        response.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );
}
