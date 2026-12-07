//! A local stand-in for the GitHub GraphQL API.
//!
//! The server speaks just enough HTTP/1.1 to satisfy `ureq`: one request per
//! connection, `Connection: close`, a `Content-Length`, and a JSON body. It is
//! deliberately not a framework — a test server that is 250 lines of
//! `std::net::TcpStream` is easier to reason about than one that is configured
//! through three layers of middleware.
//!
//! Replies are a queue: the first request gets the first reply, the second the
//! second, and once the queue is empty the last reply repeats. That is what
//! makes a retry test (`ServerError`, `ServerError`, `Data`) express itself
//! instead of hiding in a callback.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

/// What the server answers one request with.
#[derive(Debug, Clone)]
pub enum Reply {
    /// `200` with `{"data": <value>}`.
    Data(Value),
    /// `200` with GraphQL errors, and optionally partial data.
    Errors {
        /// `data`, if the response carries one.
        data: Option<Value>,
        /// The `errors` array.
        errors: Value,
    },
    /// An arbitrary status, with extra headers and a raw body.
    Status {
        /// The status code.
        code: u16,
        /// Extra headers, added after the defaults.
        headers: Vec<(String, String)>,
        /// The body, sent verbatim.
        body: String,
    },
    /// `401`.
    Unauthorized,
    /// `403` without rate-limit hints.
    Forbidden,
    /// `403` with the headers GitHub uses when the limit is spent.
    RateLimited {
        /// The `Retry-After` value, in seconds, when the server sends one.
        retry_after: Option<u64>,
    },
    /// `503`, optionally with `Retry-After`.
    ServerError {
        /// The `Retry-After` value, in seconds.
        retry_after: Option<u64>,
    },
    /// Wait, then answer `200` with `{"data": <value>}`.
    Slow {
        /// How long to wait.
        millis: u64,
        /// The data to send afterwards.
        data: Value,
    },
}

impl Reply {
    /// A viewer response, the cheapest useful default.
    #[must_use]
    pub fn viewer(login: &str) -> Self {
        Reply::Data(json!({ "viewer": { "login": login, "id": "MDQ6VXNlcjE=" } }))
    }

    fn render(&self) -> (u16, Vec<(String, String)>, String) {
        match self {
            Reply::Data(data) => (200, Vec::new(), json!({ "data": data }).to_string()),
            Reply::Errors { data, errors } => {
                let mut body = json!({ "errors": errors });
                if let Some(data) = data {
                    body["data"] = data.clone();
                }
                (200, Vec::new(), body.to_string())
            }
            Reply::Status {
                code,
                headers,
                body,
            } => (*code, headers.clone(), body.clone()),
            Reply::Unauthorized => (
                401,
                Vec::new(),
                json!({ "message": "Bad credentials" }).to_string(),
            ),
            Reply::Forbidden => (
                403,
                Vec::new(),
                json!({ "message": "Resource not accessible by personal access token" })
                    .to_string(),
            ),
            Reply::RateLimited { retry_after } => {
                let mut headers = vec![
                    ("x-ratelimit-remaining".to_string(), "0".to_string()),
                    ("x-ratelimit-reset".to_string(), "0".to_string()),
                ];
                if let Some(seconds) = retry_after {
                    headers.push(("retry-after".to_string(), seconds.to_string()));
                }
                (
                    403,
                    headers,
                    json!({ "message": "API rate limit exceeded" }).to_string(),
                )
            }
            Reply::ServerError { retry_after } => {
                let mut headers = Vec::new();
                if let Some(seconds) = retry_after {
                    headers.push(("retry-after".to_string(), seconds.to_string()));
                }
                (503, headers, "{}".to_string())
            }
            Reply::Slow { data, .. } => (200, Vec::new(), json!({ "data": data }).to_string()),
        }
    }

    fn delay(&self) -> Option<Duration> {
        match self {
            Reply::Slow { millis, .. } => Some(Duration::from_millis(*millis)),
            _ => None,
        }
    }
}

/// How replies are chosen for the requests that arrive.
#[derive(Debug)]
enum Plan {
    /// One reply per request, in order; the last one repeats.
    Queue(Vec<Reply>),
    /// The first rule whose key appears in the request body wins, otherwise the
    /// default. This is what a battery of different queries needs.
    Routed {
        /// `(substring, reply)` pairs, checked in order.
        rules: Vec<(String, Reply)>,
        /// The answer when no rule matches.
        default: Reply,
    },
}

impl Plan {
    fn pick(&self, body: &str, served: usize) -> Reply {
        match self {
            Plan::Queue(replies) => replies
                .get(served)
                .or_else(|| replies.last())
                .cloned()
                .unwrap_or(Reply::ServerError { retry_after: None }),
            Plan::Routed { rules, default } => rules
                .iter()
                .find(|(key, _)| body.contains(key.as_str()))
                .map_or_else(|| default.clone(), |(_, reply)| reply.clone()),
        }
    }
}

/// A running server, stopped when it is dropped.
#[derive(Debug)]
pub struct FakeGitHub {
    url: String,
    requests: Arc<AtomicUsize>,
    bodies: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
}

impl FakeGitHub {
    /// Starts a server that answers from `replies`.
    ///
    /// # Errors
    ///
    /// Fails when the loopback listener cannot be created.
    pub fn start(replies: Vec<Reply>) -> io::Result<Self> {
        Self::launch(Plan::Queue(replies))
    }

    /// Starts a server that answers according to the first rule whose key
    /// appears in the request body, falling back to `default`.
    ///
    /// A battery of different queries is far easier to script this way than by
    /// counting requests.
    ///
    /// # Errors
    ///
    /// Fails when the loopback listener cannot be created.
    pub fn routed(rules: Vec<(&str, Reply)>, default: Reply) -> io::Result<Self> {
        Self::launch(Plan::Routed {
            rules: rules
                .into_iter()
                .map(|(key, reply)| (key.to_string(), reply))
                .collect(),
            default,
        })
    }

    fn launch(plan: Plan) -> io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        listener.set_nonblocking(true)?;

        let requests = Arc::new(AtomicUsize::new(0));
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let counters = Arc::clone(&requests);
        let captured = Arc::clone(&bodies);
        let running = Arc::clone(&stop);

        thread::spawn(move || {
            let mut served = 0;
            while !running.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        counters.fetch_add(1, Ordering::Relaxed);
                        let Ok(body) = prepare(&mut stream) else {
                            continue;
                        };
                        let reply = plan.pick(&body, served);
                        served += 1;
                        let _ = respond(stream, &reply, &captured, body);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            url: format!("http://127.0.0.1:{port}/graphql"),
            requests,
            bodies,
            stop,
        })
    }

    /// The endpoint to point a client at.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// How many requests have arrived.
    #[must_use]
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::Relaxed)
    }

    /// The request bodies, in arrival order.
    ///
    /// Used to assert what was actually sent — for example that a document is a
    /// query and not a mutation.
    #[must_use]
    pub fn bodies(&self) -> Vec<String> {
        self.bodies.lock().map(|b| b.clone()).unwrap_or_default()
    }
}

impl Drop for FakeGitHub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Puts the socket into blocking mode and reads one request.
///
/// On Windows an accepted socket inherits the listener's non-blocking mode,
/// which would make the reads fail with `WouldBlock` before the client has said
/// anything.
fn prepare(stream: &mut TcpStream) -> io::Result<String> {
    stream.set_nonblocking(false)?;
    read_request(stream)
}

fn respond(
    mut stream: TcpStream,
    reply: &Reply,
    captured: &Mutex<Vec<String>>,
    body: String,
) -> io::Result<()> {
    if let Ok(mut bodies) = captured.lock() {
        bodies.push(body);
    }

    if let Some(delay) = reply.delay() {
        thread::sleep(delay);
    }

    let (code, headers, payload) = reply.render();
    let mut head = format!(
        "HTTP/1.1 {code} {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n",
        reason(code),
        payload.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");

    stream.write_all(head.as_bytes())?;
    stream.write_all(payload.as_bytes())?;
    stream.flush()
}

fn reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Status",
    }
}

/// Reads one request and returns its body.
fn read_request(stream: &mut TcpStream) -> io::Result<String> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 1024];

    let header_end = loop {
        if let Some(position) = find(&buffer, b"\r\n\r\n") {
            break position + 4;
        }
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the request ended before its headers did",
            ));
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.len() > 64 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the request headers are too large",
            ));
        }
    };

    let head = String::from_utf8_lossy(&buffer[..header_end]).to_string();
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);

    while buffer.len() < header_end + length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
    }

    Ok(String::from_utf8_lossy(&buffer[header_end..]).into_owned())
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
