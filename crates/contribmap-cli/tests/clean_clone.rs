//! Clean-clone verification (M9.3).
//!
//! A fresh clone must be able to build the UI and the release binary and get a
//! correct answer out of it. This test does exactly what the release checklist
//! says a release does, from a clone in a temporary directory:
//!
//! 1. `git clone` the committed tree (not the working directory);
//! 2. `npm ci && npm run build` — the UI the binary embeds at compile time (D20);
//! 3. `cargo build --release --locked -p contribmap-cli --features test-support`
//!    — the release binary;
//! 4. build the fixture and start the fake GitHub server (`make_fixture`);
//! 5. run the binary against it:
//!    - `status --json` parses and carries `schema_version: 1`;
//!    - `graph --ascii` draws the year;
//!    - `export --json` has the same top-level shape as the committed golden
//!      `year_report.json` — the numbers belong to this fixture, the shape is
//!      the contract;
//!    - `serve` answers one `/api/year` request with the exported document,
//!      byte for byte;
//! 6. a `source = "local"` run makes **zero** requests: the endpoint is pointed
//!    at a listener that counts connections, and none arrives.
//!
//! # Why the release binary carries `test-support`
//!
//! The API host override exists only in a test build (D21); a plain release
//! binary always talks to `api.github.com`, which is the behaviour M8.3 pins.
//! The binary built here is the release profile — same optimiser, same embedded
//! UI — with that one hook, so it can be pointed at the fake server.
//!
//! `#[ignore]` because it clones the repository, runs `npm ci` and does a full
//! release build: minutes, not seconds.
//!
//! ```text
//! cargo test -p contribmap-cli --test clean_clone -- --ignored
//! ```

use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use tempfile::TempDir;

/// The repository root: two levels above `crates/contribmap-cli`.
///
/// On Windows `canonicalize` returns an extended-length path (`\\?\D:\...`),
/// which git reads as a host name rather than a path; the prefix is dropped.
fn root() -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root");
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => path,
    }
}

/// Runs a program to completion and returns its stdout, failing on anything else.
fn run(program: &str, args: &[&str], cwd: &Path) -> String {
    let output = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|error| panic!("{program} {args:?} could not start: {error}"));
    assert!(
        output.status.success(),
        "{program} {args:?} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// `npm` is a batch file on Windows and an executable elsewhere.
fn npm() -> &'static str {
    if cfg!(windows) {
        "npm.cmd"
    } else {
        "npm"
    }
}

/// The first line a child prints, trimmed.
fn first_line(child: &mut Child, what: &str) -> String {
    let stdout = child.stdout.take().expect("piped stdout");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    reader.read_line(&mut line).expect("a line of output");
    assert!(!line.is_empty(), "{what} printed nothing");
    line.trim().to_owned()
}

/// Kills the child when the test ends, however it ends.
struct ChildGuard(Child);

impl ChildGuard {
    fn new(child: Child) -> Self {
        ChildGuard(child)
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `http://127.0.0.1:<port>/#t=<token>` → the port and the token.
fn parse_page_url(url: &str) -> (u16, String) {
    let rest = url
        .strip_prefix("http://127.0.0.1:")
        .unwrap_or_else(|| panic!("the server printed a URL that is not loopback: {url}"));
    let (port, token) = rest
        .split_once("/#t=")
        .unwrap_or_else(|| panic!("the URL carries no token fragment: {url}"));
    (
        port.parse().expect("a port number"),
        token.trim().to_owned(),
    )
}

/// One HTTP/1.1 GET against the local server, with the bearer token.
fn http_get(port: u16, path: &str, token: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
         Authorization: Bearer {token}\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .expect("write the request");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("read the response");
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("no header terminator in the response: {text}"));
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|word| word.parse().ok())
        .unwrap_or_else(|| panic!("no status line: {head}"));
    (status, body.to_owned())
}

#[test]
#[ignore = "clones the repository and does a full release build; minutes, not seconds"]
fn a_clean_clone_builds_the_ui_and_the_release_binary_and_answers() {
    let work = TempDir::new().expect("a temp dir");
    let clone = work.path().join("clone");

    // 1. A clean clone of the committed tree.
    run(
        "git",
        &[
            "clone",
            "--quiet",
            root().to_str().expect("utf-8 path"),
            clone.to_str().expect("utf-8 path"),
        ],
        work.path(),
    );

    // 2. The UI, before the binary that embeds it.
    let web = clone.join("web");
    run(npm(), &["ci", "--no-audit", "--no-fund"], &web);
    run(npm(), &["run", "build"], &web);
    let index = std::fs::read_to_string(web.join("dist/index.html")).expect("the built shell");
    assert!(
        index.to_lowercase().contains("<script"),
        "the UI did not build: dist/index.html carries no script tag"
    );

    // 3. The release binary (and the fixture builder, in the same profile so the
    //    dependencies are compiled once).
    run(
        "cargo",
        &[
            "build",
            "--release",
            "--locked",
            "-p",
            "contribmap-cli",
            "--features",
            "test-support",
        ],
        &clone,
    );
    run(
        "cargo",
        &[
            "build",
            "--release",
            "-p",
            "contribmap-testkit",
            "--example",
            "make_fixture",
        ],
        &clone,
    );

    let suffix = if cfg!(windows) { ".exe" } else { "" };
    let binary = clone.join(format!("target/release/contribmap{suffix}"));
    assert!(binary.is_file(), "the release binary was not built");

    // 4. The fixture and the fake GitHub server.
    let fixture = work.path().join("fixture");
    let harness_binary = clone.join(format!("target/release/examples/make_fixture{suffix}"));
    let mut harness = ChildGuard::new(
        Command::new(&harness_binary)
            .args([
                "--dir",
                fixture.to_str().expect("utf-8 path"),
                "--serve-github",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("make_fixture starts"),
    );
    let info: serde_json::Value = serde_json::from_str(&first_line(&mut harness.0, "make_fixture"))
        .expect("make_fixture prints one JSON line");
    let github = info["github"]
        .as_str()
        .expect("the fake endpoint")
        .to_owned();
    let token = info["token"].as_str().expect("the token").to_owned();

    let config = fixture.join("contribmap.toml");
    let cache = fixture.join("cache");
    // Pinned so every document is reproducible: the clock's `now` is the
    // midnight of this day, so `generated_at` is the same in both runs.
    let today = "2027-01-04";

    let run_bin = |args: &[&str]| -> std::process::Output {
        Command::new(&binary)
            .args([
                "--config",
                config.to_str().expect("utf-8 path"),
                "--today",
                today,
            ])
            .args(args)
            .env("CONTRIBMAP_GITHUB_TOKEN", &token)
            .env("CONTRIBMAP_TEST_GRAPHQL_URL", &github)
            .env("CONTRIBMAP_CACHE_DIR", &cache)
            .env("NO_COLOR", "1")
            .output()
            .expect("the binary runs")
    };

    // 5a. `status --json`
    let status = run_bin(&["status", "--json"]);
    assert!(
        status.status.success(),
        "status --json failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status_json: serde_json::Value =
        serde_json::from_slice(&status.stdout).expect("status --json is JSON");
    assert_eq!(status_json["schema_version"], 1);
    assert_eq!(status_json["year"], 2027);
    assert!(status_json["summary"].is_object(), "status has a summary");
    assert!(status_json["warnings"].is_array(), "status has warnings");

    // 5b. `graph --ascii`
    let graph = run_bin(&["graph", "--ascii"]);
    assert!(
        graph.status.success(),
        "graph --ascii failed: {}",
        String::from_utf8_lossy(&graph.stderr)
    );
    let drawing = String::from_utf8_lossy(&graph.stdout);
    assert!(
        drawing.contains("Jan") && drawing.chars().any(|c| c.is_ascii_digit()),
        "graph --ascii drew nothing: {drawing:?}"
    );

    // 5c. `export --format json`, compared with the golden's shape.
    let export = run_bin(&["export", "--format", "json"]);
    assert!(
        export.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&export.stderr)
    );
    let document = String::from_utf8(export.stdout).expect("export is UTF-8");
    let exported: serde_json::Value = serde_json::from_str(&document).expect("export is JSON");

    let golden_text =
        std::fs::read_to_string(clone.join("crates/contribmap-core/tests/golden/year_report.json"))
            .expect("the golden is in the clone");
    let golden: serde_json::Value = serde_json::from_str(&golden_text).expect("the golden is JSON");
    let mut want: Vec<&String> = golden.as_object().expect("an object").keys().collect();
    let mut got: Vec<&String> = exported.as_object().expect("an object").keys().collect();
    want.sort();
    got.sort();
    assert_eq!(
        got, want,
        "the exported document no longer has the golden year_report.json's top-level shape"
    );
    assert_eq!(exported["schema_version"], golden["schema_version"]);

    // 5d. `serve` and one `/api/year` request.
    let mut server = ChildGuard::new(
        Command::new(&binary)
            .args([
                "--config",
                config.to_str().expect("utf-8 path"),
                "--today",
                today,
                "serve",
                "--port",
                "0",
            ])
            .env("CONTRIBMAP_GITHUB_TOKEN", &token)
            .env("CONTRIBMAP_TEST_GRAPHQL_URL", &github)
            .env("CONTRIBMAP_CACHE_DIR", &cache)
            .env("NO_COLOR", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("serve starts"),
    );
    let url = first_line(&mut server.0, "serve");
    let (port, page_token) = parse_page_url(&url);
    let (status_code, body) = http_get(port, "/api/year", &page_token);
    assert_eq!(
        status_code, 200,
        "GET /api/year answered {status_code}: {body}"
    );
    assert_eq!(
        body, document,
        "/api/year must be the exported document byte for byte"
    );

    // 6. A `source = "local"` run makes no request at all: the endpoint is a
    //    listener that would see a connection if one were made.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a counting listener");
    listener.set_nonblocking(true).expect("non-blocking accept");
    let dead_port = listener.local_addr().expect("an address").port();
    let local = Command::new(&binary)
        .args([
            "--config",
            config.to_str().expect("utf-8 path"),
            "--today",
            today,
            "--source",
            "local",
            "status",
            "--json",
        ])
        .env("CONTRIBMAP_GITHUB_TOKEN", &token)
        .env(
            "CONTRIBMAP_TEST_GRAPHQL_URL",
            format!("http://127.0.0.1:{dead_port}/graphql"),
        )
        .env("CONTRIBMAP_CACHE_DIR", &cache)
        .env("NO_COLOR", "1")
        .output()
        .expect("the binary runs");
    assert!(
        local.status.success(),
        "source = \"local\" failed: {}",
        String::from_utf8_lossy(&local.stderr)
    );
    match listener.accept() {
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
        Ok(_) => panic!("a source = \"local\" run contacted the endpoint"),
        Err(error) => panic!("accept failed: {error}"),
    }
}
