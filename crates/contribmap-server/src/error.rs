//! The one error shape every route answers with (§7).
//!
//! `{"error": {"code": "...", "message": "..."}}` for 400, 401, 403, 404, 502
//! and 500. Codes are stable strings a client can branch on; messages are for
//! the person reading the tab.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// A failed request.
#[derive(Debug)]
pub struct ApiError {
    /// The status line.
    pub status: StatusCode,
    /// A stable identifier.
    pub code: &'static str,
    /// What happened, in words.
    pub message: String,
    /// Whether the data behind the failure is stale, when that is known.
    pub stale: Option<bool>,
}

impl ApiError {
    /// 400: the query could not be understood.
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code,
            message: message.into(),
            stale: None,
        }
    }

    /// 401: no token, or the wrong one.
    pub fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "unauthorized",
            message: "this route needs `Authorization: Bearer <token>` with the token \
                      printed at start-up"
                .to_string(),
            stale: None,
        }
    }

    /// 403: the request did not come from this server's own page.
    pub fn forbidden(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            code,
            message: message.into(),
            stale: None,
        }
    }

    /// 404: no such day or route.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "not_found",
            message: message.into(),
            stale: None,
        }
    }

    /// 502: GitHub could not be reached, or refused the token.
    pub fn bad_gateway(message: impl Into<String>, stale: bool) -> Self {
        Self {
            status: StatusCode::BAD_GATEWAY,
            code: "github_unreachable",
            message: message.into(),
            stale: Some(stale),
        }
    }

    /// 500: the server's own failure.
    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "internal",
            message: message.into(),
            stale: None,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut error = json!({ "code": self.code, "message": self.message });
        if let Some(stale) = self.stale {
            error["stale"] = json!(stale);
        }
        (self.status, Json(json!({ "error": error }))).into_response()
    }
}
