//! The API cache (D17a, M1.5).
//!
//! Repeat runs must be fast, and a stale answer must never look fresh. Three
//! rules do that work:
//!
//! 1. **A hit is a hit only inside its lifetime.** Beyond it the response is
//!    refetched; the old one is kept, and served only when the network fails, at
//!    which point it is labelled stale with its age.
//! 2. **A cache is per credential.** Entries live in a namespace derived from a
//!    per-install random salt and the token, so a rotated token is a new
//!    namespace and therefore a miss. The token itself is never written: the
//!    namespace is a truncated SHA-256 of salt plus token, and the salt is what
//!    makes it useless to anyone who has only the directory.
//! 3. **Nothing is trusted on read.** The schema, the query-set version, the
//!    token kind and the observed scopes are all checked against the entry; a
//!    file that does not parse is discarded, not repaired.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::github::auth::{Secret, TokenKind};
use crate::github::{Client, GithubError};

/// The entry format. Bump it when the shape changes; old entries are then misses.
pub const SCHEMA: u32 = 1;

/// The file holding the per-install salt.
const SALT_FILE: &str = "salt";

/// How long an unused namespace is kept.
pub const PRUNE_AFTER_DAYS: i64 = 30;

/// Everything that can go wrong with the cache directory itself.
///
/// A cache problem never fails a run: the caller treats it as "no cache".
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// The directory could not be created or read.
    #[error("the cache at {path} could not be used: {reason}")]
    Directory {
        /// Where.
        path: String,
        /// Why.
        reason: String,
    },
    /// The operating system has no randomness for the salt.
    #[error("no randomness is available for the cache salt: {0}")]
    Random(String),
}

/// How old a served response is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// Fetched just now.
    Fresh,
    /// Read from the cache, this old.
    Cached(Duration),
    /// Read from the cache after the network failed, this old.
    Stale(Duration),
}

impl Freshness {
    /// Whether the data is older than a live fetch would have been.
    #[must_use]
    pub fn is_stale(self) -> bool {
        matches!(self, Freshness::Stale(_))
    }

    /// The age, when the data came from the cache.
    #[must_use]
    pub fn age(self) -> Option<Duration> {
        match self {
            Freshness::Fresh => None,
            Freshness::Cached(age) | Freshness::Stale(age) => Some(age),
        }
    }

    /// The age in words, for a header line.
    #[must_use]
    pub fn describe(self) -> String {
        match self.age() {
            None => "just now".to_string(),
            Some(age) => {
                let minutes = age.as_secs() / 60;
                if minutes < 1 {
                    format!("{} s ago", age.as_secs())
                } else if minutes < 60 {
                    format!("{minutes} min ago")
                } else {
                    format!("{} h ago", minutes / 60)
                }
            }
        }
    }
}

/// A response, and where it came from.
#[derive(Debug, Clone)]
pub struct Cached {
    /// The `data` object.
    pub data: Value,
    /// When it was fetched.
    pub fetched_at: DateTime<Utc>,
    /// How fresh it is.
    pub freshness: Freshness,
    /// The scopes GitHub reported with this response, if any.
    ///
    /// Kept in the entry so an offline run can still key its lookups the way the
    /// online one did: the scopes arrive in a header, and a header is gone once
    /// the response has been written to disk.
    pub scopes: Vec<String>,
}

/// How a cached fetch should behave.
#[derive(Debug, Clone, Copy)]
pub struct CacheOptions<'a> {
    /// The cache, or `None` for `--no-cache`.
    pub cache: Option<&'a ApiCache>,
    /// The instant to judge ages by.
    pub now: DateTime<Utc>,
    /// Skip the read but still write (`--refresh`).
    pub refresh: bool,
    /// The lifetime a hit must be inside.
    pub ttl: Duration,
    /// The scopes to key with, when they are known.
    pub scopes: &'a [String],
}

/// One request's cache key.
#[derive(Debug, Clone)]
pub struct Key {
    /// A short name, shown by `cache info`.
    pub name: String,
    /// The query document.
    pub document: &'static str,
    /// Its variables.
    pub variables: Value,
    /// The query-set version: bump when a document changes meaning.
    pub query_set: u32,
    /// The token's kind.
    pub kind: TokenKind,
    /// The scopes GitHub reported, when they were known.
    pub scopes: Option<Vec<String>>,
}

impl Key {
    /// The file name: a digest of everything that makes the answer specific.
    fn digest(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.query_set.to_le_bytes());
        hasher.update(kind_label(self.kind));
        for scope in self.scopes.iter().flatten() {
            hasher.update(scope.as_bytes());
            hasher.update(b",");
        }
        hasher.update(self.document.as_bytes());
        hasher.update(self.variables.to_string().as_bytes());
        hex(&hasher.finalize())
    }
}

/// The cache, scoped to one credential.
#[derive(Debug)]
pub struct ApiCache {
    root: PathBuf,
    namespace: String,
}

impl ApiCache {
    /// Opens the cache under `root`, creating the salt and the namespace.
    ///
    /// # Errors
    ///
    /// [`CacheError`] when the directory cannot be used; the caller should treat
    /// that as "run without a cache".
    pub fn open(root: impl AsRef<Path>, token: &Secret) -> Result<Self, CacheError> {
        let root = root.as_ref().join("api");
        create_dir(&root)?;

        let salt_path = root.join(SALT_FILE);
        let salt = match fs::read(&salt_path) {
            Ok(salt) if salt.len() == 32 => salt,
            _ => {
                let mut salt = [0_u8; 32];
                getrandom::fill(&mut salt)
                    .map_err(|error| CacheError::Random(error.to_string()))?;
                write_atomic(&salt_path, &salt).map_err(|error| CacheError::Directory {
                    path: salt_path.display().to_string(),
                    reason: error.to_string(),
                })?;
                salt.to_vec()
            }
        };

        let mut hasher = Sha256::new();
        hasher.update(&salt);
        hasher.update(token.expose().as_bytes());
        let namespace = hex(&hasher.finalize())[..16].to_string();

        create_dir(&root.join(&namespace))?;

        Ok(Self { root, namespace })
    }

    /// Where the entries live.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.root.join(&self.namespace)
    }

    /// Reads an entry, but only if it is younger than `ttl`.
    #[must_use]
    pub fn load(&self, key: &Key, ttl: Duration, now: DateTime<Utc>) -> Option<Cached> {
        let entry = self.read(key)?;
        let age = age_of(entry.fetched_at, now);
        (age < ttl).then_some(Cached {
            data: entry.data,
            fetched_at: entry.fetched_at,
            freshness: Freshness::Cached(age),
            scopes: entry.observed,
        })
    }

    /// Reads an entry whatever its age, for use after the network failed.
    #[must_use]
    pub fn load_stale(&self, key: &Key) -> Option<Cached> {
        let entry = self.read(key)?;
        Some(Cached {
            data: entry.data,
            fetched_at: entry.fetched_at,
            freshness: Freshness::Stale(age_of(entry.fetched_at, Utc::now())),
            scopes: entry.observed,
        })
    }

    /// Writes an entry.
    ///
    /// # Errors
    ///
    /// An I/O failure; the caller may ignore it.
    pub fn store(&self, key: &Key, data: &Value, fetched_at: DateTime<Utc>) -> io::Result<()> {
        self.store_with(key, data, fetched_at, &[])
    }

    fn store_with(
        &self,
        key: &Key,
        data: &Value,
        fetched_at: DateTime<Utc>,
        observed: &[String],
    ) -> io::Result<()> {
        let entry = Entry {
            schema: SCHEMA,
            name: key.name.clone(),
            query_set: key.query_set,
            kind: kind_label(key.kind).to_string(),
            scopes: key.scopes.clone().unwrap_or_default(),
            observed: observed.to_vec(),
            fetched_at,
            data: data.clone(),
        };
        let json = serde_json::to_vec(&entry).map_err(io::Error::other)?;
        write_atomic(&self.entry_path(key), &json)
    }

    /// Removes namespaces that have not been written to for
    /// [`PRUNE_AFTER_DAYS`].
    ///
    /// # Errors
    ///
    /// An I/O failure; the caller may ignore it.
    pub fn prune(&self, now: DateTime<Utc>) -> io::Result<usize> {
        let mut removed = 0;
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() || path.file_name().is_some_and(|name| name == SALT_FILE) {
                continue;
            }
            let newest = newest_write(&path)?;
            if newest.is_some_and(|at| age_of(at, now).as_secs() > 60 * 60 * 24 * 30) {
                fs::remove_dir_all(&path)?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Removes every entry and the salt, for `cache clear`.
    ///
    /// # Errors
    ///
    /// An I/O failure.
    pub fn clear(&self) -> io::Result<()> {
        if self.root.exists() {
            fs::remove_dir_all(&self.root)?;
        }
        Ok(())
    }

    /// What is in the cache, newest first.
    ///
    /// # Errors
    ///
    /// An I/O failure.
    pub fn info(&self) -> io::Result<Vec<EntryInfo>> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let mut found = Vec::new();
        for namespace in fs::read_dir(&self.root)? {
            let namespace = namespace?;
            if !namespace.path().is_dir() {
                continue;
            }
            for file in fs::read_dir(namespace.path())? {
                let file = file?;
                let path = file.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                    continue;
                }
                let Ok(bytes) = fs::read(&path) else { continue };
                let Ok(entry) = serde_json::from_slice::<Entry>(&bytes) else {
                    continue;
                };
                found.push(EntryInfo {
                    name: entry.name,
                    fetched_at: entry.fetched_at,
                    bytes: bytes.len() as u64,
                    namespace: namespace.file_name().to_string_lossy().into_owned(),
                });
            }
        }
        found.sort_by_key(|entry| std::cmp::Reverse(entry.fetched_at));
        Ok(found)
    }

    fn entry_path(&self, key: &Key) -> PathBuf {
        self.path().join(format!("{}{}", key.digest(), ".json"))
    }

    fn read(&self, key: &Key) -> Option<Entry> {
        let path = self.entry_path(key);
        let bytes = fs::read(&path).ok()?;
        let entry: Entry = match serde_json::from_slice(&bytes) {
            Ok(entry) => entry,
            Err(_) => {
                // A file that does not parse is not repaired: it is removed, and
                // the next run fetches.
                let _ = fs::remove_file(&path);
                return None;
            }
        };

        let matches = entry.schema == SCHEMA
            && entry.query_set == key.query_set
            && entry.kind == kind_label(key.kind)
            && key
                .scopes
                .as_ref()
                .is_none_or(|scopes| entry.scopes == *scopes);
        if !matches {
            return None;
        }
        Some(entry)
    }
}

/// One entry, for `cache info`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInfo {
    /// The query it answers.
    pub name: String,
    /// When it was fetched.
    pub fetched_at: DateTime<Utc>,
    /// How big the file is.
    pub bytes: u64,
    /// Which credential namespace it belongs to.
    pub namespace: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    schema: u32,
    name: String,
    query_set: u32,
    kind: String,
    scopes: Vec<String>,
    /// The scopes GitHub sent with this response.
    #[serde(default)]
    observed: Vec<String>,
    fetched_at: DateTime<Utc>,
    data: Value,
}

/// Runs a query through the cache.
///
/// `cache` is `None` for `--no-cache`; `refresh` skips the read but still writes.
///
/// A network or rate-limit failure falls back to the last response, marked
/// [`Freshness::Stale`]. A `401` or a refused permission does not: those are
/// answers about the credential, and an old response from a credential that has
/// since been rejected must not be served.
///
/// # Errors
///
/// [`GithubError`] when there is no usable answer.
pub fn cached_query(
    client: &Client,
    cache: Option<&ApiCache>,
    key: &Key,
    ttl: Duration,
    now: DateTime<Utc>,
    refresh: bool,
) -> Result<Cached, GithubError> {
    if let Some(cache) = cache {
        if !refresh {
            if let Some(hit) = cache.load(key, ttl, now) {
                return Ok(hit);
            }
        }
    }

    match client.graphql(key.document, key.variables.clone()) {
        Ok(response) => {
            let observed = response
                .scopes
                .as_deref()
                .map_or_else(Vec::new, split_scopes);
            if let Some(cache) = cache {
                let _ = cache.store_with(key, &response.data, now, &observed);
            }
            Ok(Cached {
                data: response.data,
                fetched_at: now,
                freshness: Freshness::Fresh,
                scopes: observed,
            })
        }
        Err(error @ (GithubError::Network(_) | GithubError::RateLimited { .. })) => {
            if let Some(cache) = cache {
                if let Some(stale) = cache.load_stale(key) {
                    return Ok(Cached {
                        freshness: Freshness::Stale(stale.freshness.age().unwrap_or_default()),
                        ..stale
                    });
                }
            }
            Err(error)
        }
        Err(error) => Err(error),
    }
}

/// Splits an `X-OAuth-Scopes` header into its scopes.
#[must_use]
pub fn split_scopes(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|scope| !scope.is_empty())
        .map(str::to_string)
        .collect()
}

fn kind_label(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::FineGrained => "fine_grained",
        TokenKind::Classic => "classic",
        TokenKind::Unknown => "unknown",
    }
}

fn age_of(fetched_at: DateTime<Utc>, now: DateTime<Utc>) -> Duration {
    let seconds = (now - fetched_at).num_seconds().max(0);
    Duration::from_secs(u64::try_from(seconds).unwrap_or(0))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn create_dir(path: &Path) -> Result<(), CacheError> {
    fs::create_dir_all(path).map_err(|error| CacheError::Directory {
        path: path.display().to_string(),
        reason: error.to_string(),
    })
}

/// Writes a file so that a reader sees either the old contents or the new ones.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, bytes)?;
    restrict(&temporary)?;
    fs::rename(&temporary, path)
}

/// Makes a file readable by its owner only.
///
/// On Unix that is mode `0600`. On Windows the file inherits the profile
/// directory's ACL, which is already user-only; there is no portable way to
/// narrow it further without an ACL API, and [`user_only`] reports what was
/// achieved rather than pretending.
fn restrict(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

/// Whether a cache file is readable by its owner only.
///
/// On Windows this returns `true` on the strength of the profile ACL, which is
/// documented in `docs/decisions.md` rather than measured.
#[must_use]
pub fn user_only(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o077 == 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.exists()
    }
}

fn newest_write(path: &Path) -> io::Result<Option<DateTime<Utc>>> {
    let mut newest = None;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let modified = entry.metadata()?.modified()?;
        let modified: DateTime<Utc> = modified.into();
        newest = Some(newest.map_or(modified, |current: DateTime<Utc>| current.max(modified)));
    }
    Ok(newest)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration as Wait;

    use contribmap_testkit::fake_github::{FakeGitHub, Reply};
    use serde_json::json;
    use tempfile::TempDir;

    const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";
    const OTHER: &str = "github_pat_11OTHERTK0abcdefghij_klmnopqrstuvwxyz0123456789";

    const DOCUMENT: &str = "query Probe { viewer { login } }";

    fn at(hours: i64) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
            .expect("a timestamp")
            .to_utc()
            + chrono::Duration::hours(hours)
    }

    fn key(scopes: Option<Vec<String>>) -> Key {
        Key {
            name: "probe".to_string(),
            document: DOCUMENT,
            variables: json!({}),
            query_set: 1,
            kind: TokenKind::FineGrained,
            scopes,
        }
    }

    fn client(server: &FakeGitHub) -> Client {
        Client::at(server.url(), Secret::new(TOKEN), Wait::from_secs(5))
            .with_backoff(Duration::from_millis(1))
    }

    fn viewer(name: &str) -> Reply {
        Reply::Data(json!({ "viewer": { "login": name } }))
    }

    #[test]
    fn a_second_identical_query_is_a_hit() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);

        let first = cached_query(
            &client,
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");
        let second = cached_query(
            &client,
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a cached response");

        assert_eq!(first.freshness, Freshness::Fresh);
        assert!(matches!(second.freshness, Freshness::Cached(_)));
        assert_eq!(server.requests(), 1, "the second call never went out");
    }

    #[test]
    fn a_response_past_its_lifetime_is_refetched() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);
        let ttl = Duration::from_secs(1800);

        cached_query(&client, Some(&cache), &key(None), ttl, at(0), false).expect("a response");
        let later = cached_query(&client, Some(&cache), &key(None), ttl, at(1), false)
            .expect("a fresh response");

        assert_eq!(later.freshness, Freshness::Fresh);
        assert_eq!(server.requests(), 2);
    }

    #[test]
    fn refresh_skips_the_read_but_still_writes() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);
        let ttl = Duration::from_secs(1800);

        cached_query(&client, Some(&cache), &key(None), ttl, at(0), false).expect("a response");
        cached_query(&client, Some(&cache), &key(None), ttl, at(0), true).expect("a refresh");
        let cached = cached_query(&client, Some(&cache), &key(None), ttl, at(0), false)
            .expect("a cached response");

        assert_eq!(server.requests(), 2);
        assert!(matches!(cached.freshness, Freshness::Cached(_)));
    }

    #[test]
    fn a_failed_fetch_serves_the_last_response_marked_stale() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);
        let ttl = Duration::from_secs(1800);

        cached_query(&client, Some(&cache), &key(None), ttl, at(0), false).expect("a response");

        // The server now fails every attempt, and the lifetime has passed.
        let failing =
            FakeGitHub::start(vec![Reply::ServerError { retry_after: None }]).expect("server");
        let failing_client = Client::at(failing.url(), Secret::new(TOKEN), Wait::from_secs(5))
            .with_backoff(Duration::from_millis(1));
        let served = cached_query(&failing_client, Some(&cache), &key(None), ttl, at(2), false)
            .expect("the stale response");

        assert!(served.freshness.is_stale(), "{:?}", served.freshness);
        assert_eq!(served.data["viewer"]["login"], "octocat");
    }

    #[test]
    fn a_rejected_token_does_not_fall_back_to_the_cache() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);

        cached_query(
            &client,
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");

        let rejecting = FakeGitHub::start(vec![Reply::Unauthorized]).expect("server");
        let rejecting_client = Client::at(rejecting.url(), Secret::new(TOKEN), Wait::from_secs(5));
        let error = cached_query(
            &rejecting_client,
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(2),
            false,
        )
        .expect_err("a rejection");

        assert!(matches!(error, GithubError::Unauthorized), "{error}");
    }

    #[test]
    fn a_different_token_is_a_different_namespace() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let client = client(&server);

        let mine = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        cached_query(
            &client,
            Some(&mine),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");

        let other = ApiCache::open(dir.path(), &Secret::new(OTHER)).expect("a cache");
        assert_ne!(mine.path(), other.path());
        cached_query(
            &client,
            Some(&other),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");

        assert_eq!(server.requests(), 2, "the other token had nothing cached");
    }

    #[test]
    fn changed_scopes_invalidate_an_entry() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);
        let ttl = Duration::from_secs(1800);

        cached_query(
            &client,
            Some(&cache),
            &key(Some(vec!["read:user".to_string()])),
            ttl,
            at(0),
            false,
        )
        .expect("a response");
        let changed = cached_query(
            &client,
            Some(&cache),
            &key(Some(vec!["read:user".to_string(), "repo".to_string()])),
            ttl,
            at(0),
            false,
        )
        .expect("a response");

        assert_eq!(changed.freshness, Freshness::Fresh);
        assert_eq!(server.requests(), 2);
    }

    #[test]
    fn the_cache_directory_never_contains_the_token() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");

        cached_query(
            &client(&server),
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");

        for file in walk(dir.path()) {
            let bytes = fs::read(&file).expect("a cache file");
            let text = String::from_utf8_lossy(&bytes);
            assert!(!text.contains(TOKEN), "the token is in {}", file.display());
            assert!(
                !text.contains("github_pat_"),
                "a token-shaped string is in {}",
                file.display()
            );
        }
    }

    #[test]
    fn a_corrupt_entry_is_discarded_and_refetched() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");
        let client = client(&server);
        let ttl = Duration::from_secs(1800);

        cached_query(&client, Some(&cache), &key(None), ttl, at(0), false).expect("a response");

        let entry = cache.path().join(format!("{}.json", key(None).digest()));
        fs::write(&entry, b"{not json").expect("a corrupt file");

        let again = cached_query(&client, Some(&cache), &key(None), ttl, at(0), false)
            .expect("a fresh response");

        assert_eq!(again.freshness, Freshness::Fresh);
        assert_eq!(server.requests(), 2);
    }

    #[test]
    fn a_written_entry_is_readable_by_its_owner_only() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");

        cached_query(
            &client(&server),
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");

        let entry = cache.path().join(format!("{}.json", key(None).digest()));
        assert!(entry.exists());
        assert!(user_only(&entry), "{} is not owner-only", entry.display());
    }

    #[test]
    fn info_lists_entries_and_clear_removes_them() {
        let server = FakeGitHub::start(vec![viewer("octocat")]).expect("server");
        let dir = TempDir::new().expect("temporary directory");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");

        cached_query(
            &client(&server),
            Some(&cache),
            &key(None),
            Duration::from_secs(1800),
            at(0),
            false,
        )
        .expect("a response");

        let info = cache.info().expect("info");
        assert_eq!(info.len(), 1);
        assert_eq!(info[0].name, "probe");
        assert!(info[0].bytes > 0);

        cache.clear().expect("clear");
        assert!(cache.info().expect("info").is_empty());
    }

    fn walk(root: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let Ok(entries) = fs::read_dir(root) else {
            return found;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                found.extend(walk(&path));
            } else {
                found.push(path);
            }
        }
        found
    }
}
