//! The API's first route, driven in-process: the server answers `/api/health`
//! with what it loaded and what version it is.

mod common;

use axum::body::Body;
use common::{json, request, router, send};

#[tokio::test]
async fn the_health_route_reports_what_is_loaded() {
    let body = json(
        send(
            router(),
            request("GET", "/api/health")
                .body(Body::empty())
                .expect("a request"),
        )
        .await,
    )
    .await;

    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["source"], "local");
    assert_eq!(body["degraded"], false);
    assert_eq!(body["year"], 2027);
}
