//! Redaction (D24).
//!
//! One [`Redactor`] runs at serialisation, over every outgoing string: names,
//! paths, URLs, logins, owners, refs, authors, addresses and commit subjects.
//! Nothing is guessed from context — a term is redacted because it was
//! registered, and it was registered because the report is about to print it.
//!
//! Two properties matter more than the replacement's shape:
//!
//! * **Stability.** The replacement is a salted hash of the term, so the same
//!   repository gets the same pseudonym in every document, and two redacted
//!   reports can still be compared with each other.
//! * **Coverage.** A term is matched case-insensitively and in the forms it
//!   takes in real output: percent-encoded inside a URL, and with the other
//!   path separator. A leak test over a fixture of distinctive identifiers
//!   checks that none survives.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// The shortest term worth replacing. Below this, redaction would shred the
/// report without protecting anything.
const MIN_TERM: usize = 3;

/// Replaces every registered term with a stable pseudonym.
#[derive(Debug, Clone)]
pub struct Redactor {
    salt: [u8; 16],
    /// Lower-cased term → replacement, longest first.
    terms: Vec<(String, String)>,
    known: BTreeMap<String, String>,
}

impl Redactor {
    /// A redactor with a given salt.
    ///
    /// Tests pass a fixed salt so their output is byte-identical; a real run
    /// uses [`Redactor::install`] so pseudonyms are stable across runs and
    /// differ between installs.
    #[must_use]
    pub fn new(salt: [u8; 16]) -> Self {
        Redactor {
            salt,
            terms: Vec::new(),
            known: BTreeMap::new(),
        }
    }

    /// The salt, as hex, for storing beside the configuration.
    #[must_use]
    pub fn salt_hex(&self) -> String {
        self.salt.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Reads the install's salt, creating it on first use.
    ///
    /// # Errors
    ///
    /// When the file cannot be read, or the generated salt cannot be written.
    pub fn install(path: &Path) -> std::io::Result<Self> {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Some(salt) = parse_salt(text.trim()) {
                return Ok(Redactor::new(salt));
            }
        }
        let mut salt = [0_u8; 16];
        getrandom::fill(&mut salt)
            .map_err(|_| std::io::Error::other("the system has no randomness available"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, format!("{}\n", hex(&salt)))?;
        Ok(Redactor::new(salt))
    }

    /// Whether anything has been registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// Registers a term and the forms it takes in output.
    ///
    /// Registering the same term twice is a no-op, so a caller may pass every
    /// string it knows without deduplicating first.
    pub fn learn(&mut self, term: &str) {
        let term = term.trim();
        if term.chars().count() < MIN_TERM {
            return;
        }
        let replacement = self.replacement(term);
        for variant in variants(term) {
            let key = variant.to_lowercase();
            if key.chars().count() < MIN_TERM || self.known.contains_key(&key) {
                continue;
            }
            self.known.insert(key, replacement.clone());
        }
        self.terms = self
            .known
            .iter()
            .map(|(term, replacement)| (term.clone(), replacement.clone()))
            .collect();
        // Longest first, so `owner/repo` is replaced before `owner`, and the
        // order is deterministic for equal lengths.
        self.terms.sort_by(|left, right| {
            right
                .0
                .len()
                .cmp(&left.0.len())
                .then_with(|| left.0.cmp(&right.0))
        });
    }

    /// Registers every term in an iterator.
    pub fn learn_all<I, S>(&mut self, terms: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for term in terms {
            self.learn(term.as_ref());
        }
    }

    /// Redacts one string.
    #[must_use]
    pub fn redact(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (term, replacement) in &self.terms {
            out = replace_ci(&out, term, replacement);
        }
        out
    }

    /// Redacts every string in a document, leaving keys alone.
    pub fn redact_json(&self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.redact(text),
            Value::Array(items) => {
                for item in items {
                    self.redact_json(item);
                }
            }
            Value::Object(map) => {
                for child in map.values_mut() {
                    self.redact_json(child);
                }
            }
            _ => {}
        }
    }

    /// The pseudonym a term gets.
    fn replacement(&self, term: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.salt);
        hasher.update(term.to_lowercase().as_bytes());
        let digest = hasher.finalize();
        format!(
            "redacted-{:02x}{:02x}{:02x}{:02x}",
            digest[0], digest[1], digest[2], digest[3]
        )
    }
}

/// The forms a term takes in real output.
fn variants(term: &str) -> Vec<String> {
    let mut out = vec![term.to_string()];

    let upper = percent_encode(term, true);
    if upper != term {
        out.push(upper);
    }
    let lower = percent_encode(term, false);
    if lower != term {
        out.push(lower);
    }

    if term.contains('/') {
        let swapped = term.replace('/', "\\");
        out.push(percent_encode(&swapped, true));
        out.push(swapped);
    }
    if term.contains('\\') {
        let swapped = term.replace('\\', "/");
        out.push(percent_encode(&swapped, true));
        out.push(swapped);
    }

    out
}

/// Percent-encodes everything a URL would not leave bare.
fn percent_encode(text: &str, upper: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else if upper {
            out.push_str(&format!("%{byte:02X}"));
        } else {
            out.push_str(&format!("%{byte:02x}"));
        }
    }
    out
}

/// Replaces a lower-case needle case-insensitively.
fn replace_ci(text: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return text.to_string();
    }
    let folded = text.to_lowercase();
    if folded.len() != text.len() {
        // Case folding changed the byte length, so offsets no longer line up.
        // Fall back to an exact match rather than corrupting the string.
        return text.replace(needle, replacement);
    }

    let haystack = folded.as_bytes();
    let needle_bytes = needle.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;

    while let Some(found) = find(haystack, cursor, needle_bytes) {
        out.push_str(&text[cursor..found]);
        out.push_str(replacement);
        cursor = found + needle_bytes.len();
    }
    out.push_str(&text[cursor..]);
    out
}

fn find(haystack: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (from..=haystack.len() - needle.len())
        .find(|&index| &haystack[index..index + needle.len()] == needle)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn parse_salt(text: &str) -> Option<[u8; 16]> {
    let bytes = text.as_bytes();
    if bytes.len() != 32 {
        return None;
    }
    let mut salt = [0_u8; 16];
    for index in 0..16 {
        let pair = std::str::from_utf8(&bytes[index * 2..index * 2 + 2]).ok()?;
        salt[index] = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(salt)
}
