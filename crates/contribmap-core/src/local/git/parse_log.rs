//! Reading `git log -z --format=…` (M2.2).
//!
//! The format is fixed in [`super::runner`]: eight fields separated by `0x1f`,
//! records separated by NUL. The parser's job is to be uninteresting — a
//! malformed record is an error that names the commit, never a guess.
//!
//! The author offset is preserved rather than normalised to UTC, because the day
//! a commit belongs to is the date in *its own* offset (D5, experiment 5). Losing
//! the offset here would move commits across midnight.

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

/// The field separator the format uses.
const FIELD: char = '\u{1f}';

/// One commit exactly as the log printed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawCommit {
    /// The full hash.
    pub sha: String,
    /// The parent hashes, in order. Empty for a root commit.
    pub parents: Vec<String>,
    /// The author's name, as written in the commit.
    pub author_name: String,
    /// The author's address.
    pub author_email: String,
    /// The author timestamp, with the offset it was written in.
    pub authored_at: DateTime<FixedOffset>,
    /// The committer timestamp, with its offset.
    pub committed_at: DateTime<FixedOffset>,
    /// The ref the commit was reached from (`%S`).
    ///
    /// Git abbreviates it: `main` for a local branch, `origin/main` for a
    /// remote-tracking one. Resolving it to a full ref is the classifier's job
    /// (M2.4), which has the ref list anyway.
    pub source_ref: String,
    /// The first line of the message.
    pub subject: String,
}

impl RawCommit {
    /// Whether the commit has more than one parent.
    #[must_use]
    pub fn is_merge(&self) -> bool {
        self.parents.len() > 1
    }
}

/// Why a record could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    /// A record had fewer fields than the format asks for.
    #[error("a log record for {sha} has {found} fields, not 8")]
    Fields {
        /// The commit, or `(unknown)` when even the hash was missing.
        sha: String,
        /// How many fields were there.
        found: usize,
    },
    /// A timestamp was not the ISO 8601 the format promises.
    #[error("{sha} has an unreadable {field} timestamp: {value}")]
    Timestamp {
        /// The commit.
        sha: String,
        /// Which of the two.
        field: &'static str,
        /// What it said.
        value: String,
    },
}

/// Parses the whole log.
///
/// An empty input is an empty repository, which is not an error.
///
/// # Errors
///
/// [`ParseError`] when a record is malformed.
pub fn parse(bytes: &[u8]) -> Result<Vec<RawCommit>, ParseError> {
    let text = String::from_utf8_lossy(bytes);
    let mut commits = Vec::new();

    for record in text.split('\0') {
        // `-z` leaves a trailing NUL, and a trailing newline can survive a
        // truncation; neither is a commit.
        let record = record.trim_matches('\n');
        if record.is_empty() {
            continue;
        }
        commits.push(parse_record(record)?);
    }

    Ok(commits)
}

fn parse_record(record: &str) -> Result<RawCommit, ParseError> {
    // `splitn` keeps any separator that found its way into the subject inside
    // the last field instead of shifting the ones before it.
    let fields: Vec<&str> = record.splitn(8, FIELD).collect();
    let sha = fields.first().copied().unwrap_or("(unknown)").to_string();

    if fields.len() != 8 {
        return Err(ParseError::Fields {
            sha,
            found: fields.len(),
        });
    }

    let parents = fields[1]
        .split_whitespace()
        .map(str::to_string)
        .collect::<Vec<_>>();

    Ok(RawCommit {
        parents,
        author_name: fields[2].to_string(),
        author_email: fields[3].to_string(),
        authored_at: timestamp(&sha, "author", fields[4])?,
        committed_at: timestamp(&sha, "committer", fields[5])?,
        source_ref: fields[6].to_string(),
        subject: fields[7].to_string(),
        sha,
    })
}

fn timestamp(
    sha: &str,
    field: &'static str,
    value: &str,
) -> Result<DateTime<FixedOffset>, ParseError> {
    DateTime::parse_from_rfc3339(value).map_err(|_| ParseError::Timestamp {
        sha: sha.to_string(),
        field,
        value: value.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use proptest::prelude::*;

    /// Builds one record the way the format does.
    fn record(sha: &str, parents: &str, name: &str, email: &str, subject: &str) -> String {
        format!(
            "{sha}\u{1f}{parents}\u{1f}{name}\u{1f}{email}\u{1f}\
             2026-12-10T17:20:56+05:00\u{1f}2026-12-10T17:20:56+05:00\u{1f}\
             refs/heads/main\u{1f}{subject}"
        )
    }

    #[test]
    fn a_single_commit_is_read_whole() {
        let bytes = format!(
            "{}\0",
            record("abc123", "def456", "Waleed", "w@example.com", "add a thing")
        );

        let commits = parse(bytes.as_bytes()).expect("one commit");

        assert_eq!(commits.len(), 1);
        let commit = &commits[0];
        assert_eq!(commit.sha, "abc123");
        assert_eq!(commit.parents, vec!["def456"]);
        assert_eq!(commit.author_name, "Waleed");
        assert_eq!(commit.author_email, "w@example.com");
        assert_eq!(commit.subject, "add a thing");
        assert_eq!(commit.source_ref, "refs/heads/main");
        assert!(!commit.is_merge());
    }

    #[test]
    fn the_author_offset_is_preserved() {
        let bytes = format!("{}\0", record("abc", "", "a", "a@b", "s"));

        let commit = &parse(bytes.as_bytes()).expect("a commit")[0];

        assert_eq!(commit.authored_at.offset().local_minus_utc(), 5 * 3600);
        assert_eq!(commit.authored_at.to_string(), "2026-12-10 17:20:56 +05:00");
    }

    #[test]
    fn a_root_commit_has_no_parents_and_a_merge_has_two() {
        let root = format!("{}\0", record("a", "", "n", "e", "first"));
        let merge = format!("{}\0", record("b", "a c", "n", "e", "merge"));

        assert!(parse(root.as_bytes()).expect("root")[0].parents.is_empty());
        let parsed = parse(merge.as_bytes()).expect("merge");
        assert_eq!(parsed[0].parents, vec!["a", "c"]);
        assert!(parsed[0].is_merge());
    }

    #[test]
    fn several_commits_are_separated_by_nul() {
        let bytes = format!(
            "{}\0{}\0{}",
            record("a", "", "n", "e", "one"),
            record("b", "a", "n", "e", "two"),
            record("c", "b", "n", "e", "three")
        );

        let commits = parse(bytes.as_bytes()).expect("three commits");

        assert_eq!(commits.len(), 3);
        assert_eq!(commits[2].subject, "three");
    }

    #[test]
    fn an_empty_log_is_an_empty_repository() {
        assert!(parse(b"").expect("no commits").is_empty());
        assert!(parse(b"\0").expect("no commits").is_empty());
        assert!(parse(b"\n").expect("no commits").is_empty());
    }

    #[test]
    fn a_separator_inside_the_subject_does_not_shift_the_fields() {
        let subject = "odd\u{1f}subject";
        let bytes = format!("{}\0", record("abc", "", "n", "e", subject));

        let commits = parse(bytes.as_bytes()).expect("a commit");

        assert_eq!(commits[0].subject, subject);
        assert_eq!(commits[0].source_ref, "refs/heads/main");
    }

    #[test]
    fn an_empty_name_and_subject_are_allowed() {
        let bytes = format!("{}\0", record("abc", "", "", "", ""));

        let commits = parse(bytes.as_bytes()).expect("a commit");

        assert_eq!(commits[0].author_name, "");
        assert_eq!(commits[0].subject, "");
    }

    #[test]
    fn a_short_record_is_an_error_that_names_the_commit() {
        let bytes = "abc123\u{1f}\u{1f}name\0";

        let error = parse(bytes.as_bytes()).expect_err("too few fields");

        assert!(
            matches!(error, ParseError::Fields { ref sha, found: 3 } if sha == "abc123"),
            "{error}"
        );
    }

    #[test]
    fn a_bad_timestamp_is_an_error_that_names_the_commit() {
        let bytes =
            "abc\u{1f}\u{1f}n\u{1f}e\u{1f}not-a-date\u{1f}2026-12-10T00:00:00Z\u{1f}r\u{1f}s";

        let error = parse(bytes.as_bytes()).expect_err("a bad timestamp");

        assert!(
            matches!(error, ParseError::Timestamp { ref sha, field: "author", .. } if sha == "abc"),
            "{error}"
        );
    }

    #[test]
    fn text_that_is_not_utf8_is_replaced_not_rejected() {
        let mut bytes = record("abc", "", "n", "e", "subject").into_bytes();
        bytes.extend_from_slice(b"\xff\xfe\0");

        let commits = parse(&bytes).expect("the good record survives");

        assert_eq!(commits.len(), 1);
    }

    proptest! {
        #[test]
        fn any_name_address_and_subject_round_trip(
            name in "[\\p{L}\\p{N} ._'-]{0,40}",
            email in "[a-z0-9._%+-]{1,20}@[a-z0-9.-]{1,20}",
            subject in "[\\p{L}\\p{N} ._:/#()'\"-]{0,80}",
            sha in "[0-9a-f]{40}",
        ) {
            let bytes = format!("{}\0", record(&sha, "", &name, &email, &subject));
            let commits = parse(bytes.as_bytes()).expect("a commit");

            prop_assert_eq!(commits.len(), 1);
            prop_assert_eq!(&commits[0].sha, &sha);
            prop_assert_eq!(&commits[0].author_name, &name);
            prop_assert_eq!(&commits[0].author_email, &email);
            prop_assert_eq!(&commits[0].subject, &subject);
        }

        #[test]
        fn any_subject_containing_the_separator_stays_intact(
            left in "[\\p{L}\\p{N} ]{0,30}",
            right in "[\\p{L}\\p{N} ]{0,30}",
        ) {
            let subject = format!("{left}\u{1f}{right}");
            let bytes = format!("{}\0", record("abc", "", "n", "e", &subject));
            let commits = parse(bytes.as_bytes()).expect("a commit");

            prop_assert_eq!(&commits[0].subject, &subject);
        }

        /// The log comes from a subprocess, so its bytes are only as trustworthy
        /// as `git` is. A panic here would be a crash on a malformed repository
        /// rather than a report about one.
        #[test]
        fn arbitrary_bytes_are_an_answer_not_a_panic(bytes in prop::collection::vec(any::<u8>(), 0..4096)) {
            let _ = parse(&bytes);
        }

        /// Every non-empty chunk is exactly one commit, or the parse stops and
        /// says why. Nothing is silently dropped and nothing is counted twice.
        #[test]
        fn the_count_is_the_number_of_records(
            count in 0usize..12,
            subjects in prop::collection::vec("[\\p{L}\\p{N} ]{0,20}", 12),
        ) {
            let mut bytes = String::new();
            for subject in subjects.iter().take(count) {
                bytes.push_str(&record("abc", "", "n", "e", subject));
                bytes.push('\0');
            }

            let commits = parse(bytes.as_bytes()).expect("well-formed records");

            prop_assert_eq!(commits.len(), count);
            for (commit, subject) in commits.iter().zip(subjects.iter()) {
                prop_assert_eq!(&commit.subject, subject);
            }
        }

        /// A record with any number of fields other than eight is an error that
        /// names the commit, never a shifted read of the wrong field.
        #[test]
        fn a_wrong_field_count_is_an_error_that_names_the_sha(
            sha in "[0-9a-f]{7,40}",
            fields in prop::collection::vec("[a-z]{0,8}", 0..7),
        ) {
            let bytes = format!("{sha}\u{1f}{}\0", fields.join("\u{1f}"));

            let error = parse(bytes.as_bytes()).expect_err("not eight fields");

            prop_assert!(matches!(&error, ParseError::Fields { sha: named, .. } if named == &sha), "{error}");
        }
    }
}
