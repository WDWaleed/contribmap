//! The single-page app, embedded in the binary (R22, D20).
//!
//! `web/dist` is compiled in at build time. When the folder holds only a
//! `.gitkeep` — a fresh clone, or a binary built before the UI was — the server
//! answers with a page that says the UI has not been built and how to build it.
//! A blank 404 would look like a broken server rather than a missing step.
//!
//! Every asset response carries the headers D18 asks for, and the path is
//! checked before it is looked up: `rust-embed` cannot escape its own folder,
//! but a request for `../../etc/passwd` should be refused rather than quietly
//! answered with the index page.

use axum::http::{header, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

/// The compiled front end, or a folder holding only a `.gitkeep` before it is
/// built.
#[derive(RustEmbed)]
#[folder = "../../web/dist/"]
struct Assets;

/// The page served when the UI has not been built.
const PLACEHOLDER: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>contribmap — the UI is not built</title>
<style>
  body { font: 16px/1.6 system-ui, sans-serif; margin: 4rem auto; max-width: 34rem;
         padding: 0 1.5rem; color: #1f2328; background: #fff; }
  code { background: #f6f8fa; padding: .15rem .35rem; border-radius: 4px; }
  @media (prefers-color-scheme: dark) {
    body { color: #e6edf3; background: #0d1117; }
    code { background: #161b22; }
  }
</style>
</head>
<body>
<h1>The API is running; the UI is not built</h1>
<p>This binary was built without a compiled front end in <code>web/dist</code>,
so every route under <code>/api</code> works and this page stands in for the
interface.</p>
<p>To build the UI, from the repository root:</p>
<p><code>cd web &amp;&amp; npm install &amp;&amp; npm run build</code></p>
<p>Then rebuild the binary so the assets are embedded.</p>
</body>
</html>
"#;

/// Serves an asset, falling back to the app shell.
pub async fn serve(uri: Uri) -> Response {
    let raw = uri.path().trim_start_matches('/');

    // API routes are handled before this; an unknown one must not be answered
    // with HTML, or a client would parse a page as JSON.
    if raw == "api" || raw.starts_with("api/") {
        return crate::error::ApiError::not_found(format!("/{raw} is not an API route"))
            .into_response();
    }

    if is_traversal(raw) {
        return crate::error::ApiError::not_found("no such asset").into_response();
    }

    let path = if raw.is_empty() { "index.html" } else { raw };
    match Assets::get(path) {
        Some(asset) => {
            let immutable = has_content_hash(path);
            asset_response(path, asset.data.into_owned(), immutable)
        }
        // A deep link into the app: hand back the shell and let the router sort
        // it out. A missing file with an extension is a genuine 404.
        None if raw.is_empty() || !has_extension(raw) => index(),
        None => crate::error::ApiError::not_found(format!("/{raw} does not exist")).into_response(),
    }
}

/// The app shell, or the placeholder when there is no build.
fn index() -> Response {
    match Assets::get("index.html") {
        Some(asset) => asset_response("index.html", asset.data.into_owned(), false),
        None => (
            StatusCode::OK,
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
                (
                    header::CONTENT_SECURITY_POLICY,
                    HeaderValue::from_static("default-src 'self'"),
                ),
                (
                    header::X_CONTENT_TYPE_OPTIONS,
                    HeaderValue::from_static("nosniff"),
                ),
            ],
            PLACEHOLDER,
        )
            .into_response(),
    }
}

/// One asset, with its type and the headers D18 requires.
fn asset_response(path: &str, body: Vec<u8>, immutable: bool) -> Response {
    let cache = if immutable {
        HeaderValue::from_static("public, max-age=31536000, immutable")
    } else {
        HeaderValue::from_static("no-cache")
    };
    let kind = HeaderValue::from_str(content_type(path))
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, cache),
            (
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static("default-src 'self'"),
            ),
            (
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ),
        ],
        body,
    )
        .into_response()
}

/// Whether a request is trying to leave the embedded folder.
///
/// Checked on the raw path *and* on its percent-decoded form, because `%2e%2e`
/// is a `..` to every server that decodes after routing.
#[must_use]
pub fn is_traversal(path: &str) -> bool {
    let decoded = percent_decode(path);
    [path, decoded.as_str()].iter().any(|candidate| {
        candidate.contains("..") || candidate.contains('\\') || candidate.contains('\0')
    })
}

/// Decodes `%XX` sequences, leaving anything malformed as it was.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
            if let Some(byte) = hex.and_then(|pair| u8::from_str_radix(pair, 16).ok()) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Whether a name looks like a hashed asset, which may be cached forever.
#[must_use]
pub fn has_content_hash(path: &str) -> bool {
    let stem = path.rsplit('/').next().unwrap_or(path);
    let Some((base, _)) = stem.rsplit_once('.') else {
        return false;
    };
    base.rsplit_once(['.', '-'])
        .is_some_and(|(_, hash)| hash.len() >= 8 && hash.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Whether a path names a file rather than a route.
fn has_extension(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .is_some_and(|(_, extension)| !extension.is_empty() && extension.len() <= 5)
}

/// The content type for an extension, or a safe default.
#[must_use]
pub fn content_type(path: &str) -> &'static str {
    let extension = path.rsplit_once('.').map(|(_, extension)| extension);
    match extension {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_traversal_is_recognised_in_both_spellings() {
        assert!(is_traversal("../Cargo.toml"));
        assert!(is_traversal("%2e%2e/Cargo.toml"));
        assert!(is_traversal("assets\\..\\secret"));
        assert!(!is_traversal("assets/index.js"));
    }

    #[test]
    fn a_hashed_asset_may_be_cached_forever() {
        assert!(has_content_hash("assets/index-4f3a9c21.js"));
        assert!(!has_content_hash("assets/index.js"));
        assert!(!has_content_hash("index.html"));
    }

    #[test]
    fn the_placeholder_says_how_to_build_the_ui() {
        // Checked here rather than over HTTP because `rust-embed` reads `web/dist`
        // from disk in a debug build, so whether the route serves the placeholder
        // or a real shell depends on the machine the test runs on. The text itself
        // is a compile-time constant and is the part worth pinning: a blank page
        // would look like a broken server rather than a missing build step.
        assert!(PLACEHOLDER.starts_with("<!doctype html>"));
        assert!(PLACEHOLDER.contains("the UI is not built"));
        assert!(PLACEHOLDER.contains("npm run build"));
    }

    #[test]
    fn types_follow_the_extension() {
        assert_eq!(content_type("index.html"), "text/html; charset=utf-8");
        assert_eq!(content_type("a/b/app.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("logo.svg"), "image/svg+xml");
        assert_eq!(content_type("unknown.bin"), "application/octet-stream");
    }
}
