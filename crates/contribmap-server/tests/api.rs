//! The read API: the payloads are the documents the core builds, the errors are
//! the §7 shape, and the two writes refill a cache and nothing else.

mod common;

use axum::body::Body;
use axum::http::StatusCode;
use common::{json, request, router, send, state, text};

#[tokio::test]
async fn the_year_payload_is_the_exported_document_byte_for_byte() {
    // The point of the assertion: a route must not reshape, re-sort or re-round
    // what `export --json` writes, or the GUI and the command line would drift.
    let shared = state();
    let expected = {
        let run = shared.run();
        contribmap_core::report::to_json(&run.report()).expect("the document")
    };

    let response = send(
        contribmap_server::app(shared),
        request("GET", "/api/year")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, expected);
}

#[tokio::test]
async fn the_report_timestamp_belongs_to_the_snapshot_not_to_the_clock() {
    // Why this test exists: `generated_at` used to be stamped inside `inputs()`
    // for any run without a GitHub layer, so every call returned a fresh time.
    // The byte-for-byte test above then depended on both halves landing in the
    // same wall-clock second — it passed on a fast machine and failed on a slow
    // one. Crossing a second boundary makes that failure deterministic.
    let shared = state();
    let run = shared.run();
    let first = contribmap_core::report::to_json(&run.report()).expect("the document");

    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;

    let second = contribmap_core::report::to_json(&run.report()).expect("the document");
    assert_eq!(
        first, second,
        "one snapshot must serialise identically twice, a second apart"
    );
}

#[tokio::test]
async fn the_day_payload_is_the_day_detail() {
    let shared = state();
    let date = chrono::NaiveDate::from_ymd_opt(2027, 3, 7).expect("a date");
    let expected = {
        let run = shared.run();
        let view = run.view(date).expect("a view");
        let detail = contribmap_core::report::DayDetail::build(
            view,
            run.breakdown.as_ref(),
            run.types.as_ref(),
            &run.reconciliation,
        );
        contribmap_core::report::to_json(&detail).expect("the document")
    };

    let response = send(
        contribmap_server::app(shared),
        request("GET", "/api/day/2027-03-07")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, expected);
}

#[tokio::test]
async fn the_reconciliation_payload_is_the_report() {
    let shared = state();
    let expected = {
        let run = shared.run();
        contribmap_core::report::to_json(&contribmap_core::report::Reconciliation::build(
            &run.reconciliation,
        ))
        .expect("the document")
    };

    let response = send(
        contribmap_server::app(shared),
        request("GET", "/api/reconcile")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, expected);
}

#[tokio::test]
async fn the_config_payload_names_no_path_and_no_identity() {
    let response = send(
        router(),
        request("GET", "/api/config")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = json(response).await;
    assert_eq!(body["schema_version"], 1);
    assert_eq!(body["target"], 12);
    assert_eq!(body["year"], 2027);
    assert_eq!(body["source"], "local");
    assert_eq!(body["projection"]["model"], "active_day_quartiles");

    // No paths, no e-mails, no login, no token — by name or by value.
    let serialised = body.to_string();
    for forbidden in ["roots", "emails", "login", "token", "Temp", "/tmp", "C:\\"] {
        assert!(
            !serialised.contains(forbidden),
            "the config payload mentioned {forbidden}: {serialised}"
        );
    }
}

#[tokio::test]
async fn warnings_and_repositories_answer_with_their_arrays() {
    for uri in ["/api/warnings", "/api/repos/text-days"] {
        let response = send(
            router(),
            request("GET", uri).body(Body::empty()).expect("a request"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        let body = json(response).await;
        assert_eq!(body["schema_version"], 1, "{uri}");
    }
}

#[tokio::test]
async fn the_calendar_route_says_so_when_there_is_no_calendar() {
    // `--source local` has no GitHub layer at all. 502 with the reason is
    // better than an empty calendar that reads as "no contributions".
    let response = send(
        router(),
        request("GET", "/api/calendar")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "github_unreachable");
    assert_eq!(body["error"]["stale"], false);
}

#[tokio::test]
async fn a_bad_date_is_a_400_in_the_documented_shape() {
    let response = send(
        router(),
        request("GET", "/api/day/not-a-date")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "bad_date");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("YYYY-MM-DD"));
}

#[tokio::test]
async fn a_date_outside_the_plan_year_is_a_404() {
    let response = send(
        router(),
        request("GET", "/api/day/2030-01-01")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_override_the_server_cannot_honour_is_refused_with_a_reason() {
    for (uri, code) in [
        ("/api/year?year=2028", "unsupported_override"),
        ("/api/year?target=3", "unsupported_override"),
        ("/api/year?source=both", "unsupported_override"),
        ("/api/year?mode=sideways", "bad_mode"),
        ("/api/year?source=sideways", "bad_source"),
        ("/api/year?include=nonsense", "bad_include"),
        ("/api/year?year=abc", "bad_query"),
    ] {
        let response = send(
            router(),
            request("GET", uri).body(Body::empty()).expect("a request"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{uri}");
        let body = json(response).await;
        assert_eq!(body["error"]["code"], code, "{uri}");
    }
}

#[tokio::test]
async fn an_override_that_matches_the_configuration_is_accepted() {
    for uri in [
        "/api/year?year=2027",
        "/api/year?target=12",
        "/api/year?source=local",
        "/api/year?mode=plan",
        "/api/year?model=active_day_quartiles",
        "/api/year?include=unpushed,pending",
        "/api/year?merges=true",
    ] {
        let response = send(
            router(),
            request("GET", uri).body(Body::empty()).expect("a request"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
    }
}

#[tokio::test]
async fn a_rescan_reports_what_it_did() {
    let response = send(
        router(),
        request("POST", "/api/rescan")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    let status = response.status();
    let body = json(response).await;
    assert_eq!(status, StatusCode::OK, "rescan answered {body}");
    assert_eq!(body["scanned"], 0, "the fixture has no clones");
    assert_eq!(body["errors"], 0);
    assert!(body["duration_ms"].is_u64());
}

#[tokio::test]
async fn a_refresh_without_github_is_refused_and_leaves_the_run_alone() {
    // A local-only server has no GitHub layer; saying so is better than
    // reporting a refresh that fetched nothing.
    let shared = state();
    let before = {
        let run = shared.run();
        contribmap_core::report::to_json(&run.report()).expect("the document")
    };

    let response = send(
        contribmap_server::app(shared.clone()),
        request("POST", "/api/refresh")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "no_github_layer");

    let after = {
        let run = shared.run();
        contribmap_core::report::to_json(&run.report()).expect("the document")
    };
    assert_eq!(before, after, "a failed refresh changed the payload");
}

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
