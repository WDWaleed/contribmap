//! Per-type contribution detail (M7.2).
//!
//! A text day's count splits into the commits GitHub itemises and a
//! `non_itemised` remainder that lumps together everything else GitHub counts.
//! This module asks for each of those other types separately — issues, pull
//! requests, pull request reviews and repositories created — so the remainder
//! becomes a list of what it is made of.
//!
//! Three facts about the schema were established by probing rather than assumed
//! (`docs/site/src/under-the-hood/github-verification.md`, 2026-12-13):
//!
//! - reviews are `pullRequestReviewContributionsByRepository`, and their nodes
//!   are `CreatedPullRequestReviewContribution` — *not*
//!   `PullRequestReviewContribution`, which is not a type;
//! - there is **no** `repositoryContributionsByRepository`: a created
//!   repository is its own repository, so `repositoryContributions` is the only
//!   connection GitHub offers;
//! - forks and discussions have no contribution field at all, so they are not
//!   individually retrievable and stay in the remainder.
//!
//! What this module deliberately does **not** do is attribute the remainder to
//! a type. It reports what the enumeration found, whether that agrees with the
//! aggregate GitHub gives for the same type, and how much of `non_itemised` is
//! left over — never a guess about what the leftover is.

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};

use super::cache::{cached_query, CacheOptions, Freshness, Key};
use super::client::Client;
use super::repos::BreakdownCompleteness;
use super::GithubError;
use crate::github::auth::TokenKind;

/// The repositories one window may name, as verified at M1.2.
pub const MAX_REPOSITORIES: u64 = 100;
/// Nodes requested per connection.
const PAGE: u64 = 100;
/// Windows one fetch may spend.
const WINDOW_GUARD: usize = 400;
/// The narrowest window worth splitting to.
const MIN_WINDOW_DAYS: i64 = 1;
/// Bumped when the document's meaning changes (D17a).
const QUERY_SET: u32 = 1;

/// One kind of contribution GitHub itemises.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContributionType {
    /// An issue the viewer opened.
    Issue,
    /// A pull request the viewer opened.
    PullRequest,
    /// A review the viewer submitted.
    Review,
    /// A repository the viewer created.
    Repository,
}

impl ContributionType {
    /// Every type, in the order the report lists them.
    pub const ALL: [Self; 4] = [
        Self::Issue,
        Self::PullRequest,
        Self::Review,
        Self::Repository,
    ];

    /// The stable identifier used in payloads and notes.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Issue => "issues",
            Self::PullRequest => "pull_requests",
            Self::Review => "reviews",
            Self::Repository => "repositories",
        }
    }

    /// How the type reads in a sentence.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Issue => "issues opened",
            Self::PullRequest => "pull requests opened",
            Self::Review => "pull request reviews",
            Self::Repository => "repositories created",
        }
    }

    /// The aggregate GitHub reports for this type in a window.
    fn aggregate(self) -> &'static str {
        match self {
            Self::Issue => "totalIssueContributions",
            Self::PullRequest => "totalPullRequestContributions",
            Self::Review => "totalPullRequestReviewContributions",
            Self::Repository => "totalRepositoryContributions",
        }
    }

    /// The connection carrying this type's contributions.
    fn connection(self) -> &'static str {
        match self {
            Self::Issue => "issueContributionsByRepository",
            Self::PullRequest => "pullRequestContributionsByRepository",
            Self::Review => "pullRequestReviewContributionsByRepository",
            Self::Repository => "repositoryContributions",
        }
    }

    /// This type's slot in the per-window arrays.
    #[must_use]
    pub const fn slot(self) -> usize {
        match self {
            Self::Issue => 0,
            Self::PullRequest => 1,
            Self::Review => 2,
            Self::Repository => 3,
        }
    }

    /// Whether the connection groups by repository.
    ///
    /// `repositoryContributions` does not: the node *is* the repository.
    const fn grouped_by_repository(self) -> bool {
        !matches!(self, Self::Repository)
    }
}

/// One itemised contribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeContribution {
    /// The UTC day it happened on, from `occurredAt`.
    pub date: NaiveDate,
    /// What kind it is.
    pub kind: ContributionType,
    /// The repository it belongs to, as `owner/name`.
    pub repo: String,
    /// Its title — the repository's name for a created repository.
    pub title: String,
    /// Its url.
    pub url: String,
}

/// What one fetch window established.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeWindow {
    /// First day, inclusive.
    pub from: NaiveDate,
    /// Last day, inclusive.
    pub to: NaiveDate,
    /// The aggregate GitHub reported, per type.
    pub totals: [u64; 4],
    /// How many the enumeration returned, per type.
    pub enumerated: [u64; 4],
    /// Whether each type's enumeration agrees with its aggregate.
    pub completeness: [BreakdownCompleteness; 4],
    /// Restricted contributions in the window.
    pub restricted: u64,
    /// Whether GitHub said there are restricted contributions.
    pub has_restricted: bool,
    /// Which limits were hit, when any were.
    pub limits: Vec<String>,
}

/// What the itemisation leaves of the remainder.
///
/// `Exceeds` exists so an over-count cannot be silently clamped: a day where
/// the types claim more than `non_itemised` holds is a finding, not a zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unattributed {
    /// The itemised types explain part of the remainder.
    Remainder {
        /// What the itemisation accounted for.
        itemised: u32,
        /// What is still unexplained.
        unattributed: u32,
    },
    /// The itemisation claims more than the remainder holds.
    Exceeds {
        /// What the itemisation accounted for.
        itemised: u32,
        /// What the remainder held.
        non_itemised: u32,
    },
}

/// The per-type detail for a range.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeBreakdown {
    /// Every itemised contribution, in date order.
    pub contributions: Vec<TypeContribution>,
    /// Every fetched window.
    pub windows: Vec<TypeWindow>,
    /// Anything the fetch wants to say — a truncated window, an over-count.
    pub notes: Vec<String>,
}

impl TypeBreakdown {
    /// Whether every window answered for this type.
    #[must_use]
    pub fn completeness(&self, kind: ContributionType) -> BreakdownCompleteness {
        let mut worst = BreakdownCompleteness::Complete;
        if self.windows.is_empty() {
            return BreakdownCompleteness::Unknown;
        }
        for window in &self.windows {
            let state = window.completeness[kind.slot()];
            if severity(state) > severity(worst) {
                worst = state;
            }
        }
        worst
    }

    /// The window a date falls in, when one covers it completely for every type.
    fn complete_window(&self, date: NaiveDate) -> Option<&TypeWindow> {
        self.windows
            .iter()
            .find(|window| window.from <= date && date <= window.to)
            .filter(|window| {
                window
                    .completeness
                    .iter()
                    .all(|state| *state == BreakdownCompleteness::Complete)
            })
    }

    /// The itemised counts for a date, per type, when every type is complete.
    #[must_use]
    pub fn counts_on(&self, date: NaiveDate) -> Option<[u32; 4]> {
        self.complete_window(date)?;
        let mut counts = [0_u32; 4];
        for contribution in self.contributions.iter().filter(|item| item.date == date) {
            let slot = contribution.kind.slot();
            counts[slot] = counts[slot].saturating_add(1);
        }
        Some(counts)
    }

    /// The itemised counts for a date, whatever the completeness.
    ///
    /// For display: each count is a **floor** when its type is not complete, and
    /// `completeness` says which. Arithmetic must use [`Self::counts_on`]
    /// instead, which refuses to answer unless every type is complete.
    #[must_use]
    pub fn partial_counts_on(&self, date: NaiveDate) -> Option<[u32; 4]> {
        if !self
            .windows
            .iter()
            .any(|window| window.from <= date && date <= window.to)
        {
            return None;
        }
        let mut counts = [0_u32; 4];
        for contribution in self.contributions.iter().filter(|item| item.date == date) {
            let slot = contribution.kind.slot();
            counts[slot] = counts[slot].saturating_add(1);
        }
        Some(counts)
    }

    /// The total the itemisation explains for a date.
    #[must_use]
    pub fn itemised_on(&self, date: NaiveDate) -> Option<u32> {
        self.counts_on(date)
            .map(|counts| counts.iter().copied().sum())
    }

    /// The itemised count for one type across every fetched window.
    ///
    /// A floor whenever [`Self::completeness`] for that type is not `Complete`;
    /// callers that print it must print the state beside it (M7.3).
    #[must_use]
    pub fn itemised_total(&self, kind: ContributionType) -> u32 {
        let count = self
            .contributions
            .iter()
            .filter(|item| item.kind == kind)
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    /// The itemised count across every type and window.
    ///
    /// The sum of the per-type floors, so it is itself a floor unless every type
    /// is complete.
    #[must_use]
    pub fn itemised_total_all(&self) -> u32 {
        ContributionType::ALL
            .iter()
            .map(|kind| self.itemised_total(*kind))
            .fold(0, u32::saturating_add)
    }

    /// Whether every type answered for every fetched window.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        ContributionType::ALL
            .iter()
            .all(|kind| self.completeness(*kind) == BreakdownCompleteness::Complete)
    }

    /// What the itemisation leaves of `non_itemised` on a date.
    ///
    /// `None` when the itemisation cannot speak for that date at all — a type
    /// is incomplete, or no window covers it. That is different from a
    /// remainder of zero, and the caller must render the difference.
    #[must_use]
    pub fn unattributed(&self, date: NaiveDate, non_itemised: u32) -> Option<Unattributed> {
        let itemised = self.itemised_on(date)?;
        Some(if itemised > non_itemised {
            Unattributed::Exceeds {
                itemised,
                non_itemised,
            }
        } else {
            Unattributed::Remainder {
                itemised,
                unattributed: non_itemised - itemised,
            }
        })
    }

    /// Repositories where the viewer opened an issue or a pull request (D4).
    ///
    /// Positive evidence only: absence proves nothing, and this covers only the
    /// fetched windows.
    #[must_use]
    pub fn opened_issue_or_pr(&self) -> Vec<String> {
        let mut repos: Vec<String> = self
            .contributions
            .iter()
            .filter(|item| {
                matches!(
                    item.kind,
                    ContributionType::Issue | ContributionType::PullRequest
                )
            })
            .map(|item| item.repo.clone())
            .collect();
        repos.sort();
        repos.dedup();
        repos
    }

    /// Records an over-count for a date, once, without hiding it.
    pub fn note_over_count(&mut self, date: NaiveDate, itemised: u32, non_itemised: u32) {
        self.notes.push(format!(
            "{date}: the itemised types total {itemised}, more than the {non_itemised} \
             GitHub left unattributed; the itemisation is shown but the difference is \
             not claimed"
        ));
    }
}

/// How bad a completeness state is, for picking the worst across windows.
fn severity(state: BreakdownCompleteness) -> u8 {
    match state {
        BreakdownCompleteness::Complete => 0,
        BreakdownCompleteness::VisibilityLimited => 1,
        BreakdownCompleteness::Mismatch => 2,
        BreakdownCompleteness::Truncated => 3,
        BreakdownCompleteness::Unknown => 4,
    }
}

const TYPE_QUERY: &str = r#"query Types($from: DateTime!, $to: DateTime!, $max: Int!, $first: Int!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      totalIssueContributions
      totalPullRequestContributions
      totalPullRequestReviewContributions
      totalRepositoryContributions
      restrictedContributionsCount
      hasAnyRestrictedContributions
      issueContributionsByRepository(maxRepositories: $max) {
        repository { nameWithOwner }
        contributions(first: $first) {
          totalCount
          pageInfo { hasNextPage }
          nodes { occurredAt ... on CreatedIssueContribution { issue { title url } } }
        }
      }
      pullRequestContributionsByRepository(maxRepositories: $max) {
        repository { nameWithOwner }
        contributions(first: $first) {
          totalCount
          pageInfo { hasNextPage }
          nodes { occurredAt ... on CreatedPullRequestContribution { pullRequest { title url } } }
        }
      }
      pullRequestReviewContributionsByRepository(maxRepositories: $max) {
        repository { nameWithOwner }
        contributions(first: $first) {
          totalCount
          pageInfo { hasNextPage }
          nodes { occurredAt ... on CreatedPullRequestReviewContribution { pullRequest { title url } } }
        }
      }
      repositoryContributions(first: $first) {
        totalCount
        pageInfo { hasNextPage }
        nodes { occurredAt ... on CreatedRepositoryContribution { repository { nameWithOwner url } } }
      }
    }
  }
}"#;

fn stamp(date: NaiveDate) -> String {
    format!("{}T00:00:00Z", date.format("%Y-%m-%d"))
}

/// Fetches the per-type detail for a range.
///
/// # Errors
///
/// [`GithubError`] from the request, or a `SchemaMismatch` naming the field that
/// was not what §7 expects.
pub fn fetch(
    client: &Client,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<TypeBreakdown, GithubError> {
    run(
        |document, variables| {
            client
                .graphql(document, variables)
                .map(|response| response.data)
        },
        from,
        to,
    )
}

/// Fetches the per-type detail through the cache (D17a).
///
/// # Errors
///
/// [`GithubError`] when there is no answer and no usable cached one.
pub fn fetch_cached(
    client: &Client,
    from: NaiveDate,
    to: NaiveDate,
    options: CacheOptions<'_>,
) -> Result<(TypeBreakdown, Freshness), GithubError> {
    let CacheOptions {
        cache,
        now,
        refresh,
        ttl,
        scopes,
    } = options;
    let mut freshness = Freshness::Fresh;
    let breakdown = run(
        |document, variables| {
            let key = Key {
                name: "types".to_string(),
                document,
                variables,
                query_set: QUERY_SET,
                kind: TokenKind::Unknown,
                scopes: Some(scopes.to_vec()),
            };
            let cached = cached_query(client, cache, &key, ttl, now, refresh)?;
            freshness = match (freshness, cached.freshness) {
                (Freshness::Stale(age), _) | (_, Freshness::Stale(age)) => Freshness::Stale(age),
                (Freshness::Cached(age), _) | (_, Freshness::Cached(age)) => Freshness::Cached(age),
                _ => Freshness::Fresh,
            };
            Ok(cached.data)
        },
        from,
        to,
    )?;
    Ok((breakdown, freshness))
}

/// One type's answer for one window, before it is judged.
struct TypeParse {
    enumerated: u64,
    any_next_page: bool,
    rows: Vec<(String, NaiveDate, String, String)>,
}

/// One window, parsed but not yet judged.
struct Parsed {
    totals: [u64; 4],
    restricted: u64,
    has_restricted: bool,
    per_type: [TypeParse; 4],
}

fn run<F>(mut query: F, from: NaiveDate, to: NaiveDate) -> Result<TypeBreakdown, GithubError>
where
    F: FnMut(&'static str, Value) -> Result<Value, GithubError>,
{
    let mut rows: Vec<TypeContribution> = Vec::new();
    let mut windows = Vec::new();
    let mut notes = Vec::new();
    let mut queue = vec![(from, to)];
    let mut fetched = 0_usize;

    while let Some((start, end)) = queue.pop() {
        if fetched >= WINDOW_GUARD {
            notes.push(format!(
                "stopped after {WINDOW_GUARD} windows; {start}..={end} was not fetched"
            ));
            windows.push(truncated_window(start, end, "the window guard was reached"));
            continue;
        }
        fetched += 1;

        let data = query(
            TYPE_QUERY,
            json!({
                "from": stamp(start),
                "to": stamp(end),
                "max": MAX_REPOSITORIES,
                "first": PAGE,
            }),
        )?;
        let parsed = parse(&data)?;

        let mut limits = Vec::new();
        for kind in ContributionType::ALL {
            if parsed.per_type[kind.slot()].any_next_page {
                limits.push(format!("{}_page", kind.key()));
            }
        }

        if !limits.is_empty() && (end - start).num_days() > MIN_WINDOW_DAYS {
            let middle = start + chrono::Duration::days((end - start).num_days() / 2);
            queue.push((middle + chrono::Duration::days(1), end));
            queue.push((start, middle));
            continue;
        }

        let mut completeness = [BreakdownCompleteness::Complete; 4];
        for kind in ContributionType::ALL {
            let slot = kind.slot();
            let enumerated = parsed.per_type[slot].enumerated;
            let total = parsed.totals[slot];
            completeness[slot] = if parsed.per_type[slot].any_next_page {
                BreakdownCompleteness::Truncated
            } else if enumerated == total {
                BreakdownCompleteness::Complete
            } else if parsed.has_restricted && enumerated < total {
                BreakdownCompleteness::VisibilityLimited
            } else {
                BreakdownCompleteness::Mismatch
            };
        }

        for kind in ContributionType::ALL {
            let slot = kind.slot();
            if completeness[slot] != BreakdownCompleteness::Complete {
                notes.push(format!(
                    "{}..={start} {}: {} enumerated of {} reported ({})",
                    end,
                    kind.label(),
                    parsed.per_type[slot].enumerated,
                    parsed.totals[slot],
                    completeness[slot].as_str()
                ));
            }
            if completeness[slot].yields_counts() {
                for (repo, date, title, url) in &parsed.per_type[slot].rows {
                    rows.push(TypeContribution {
                        date: *date,
                        kind,
                        repo: repo.clone(),
                        title: title.clone(),
                        url: url.clone(),
                    });
                }
            }
        }

        windows.push(TypeWindow {
            from: start,
            to: end,
            totals: parsed.totals,
            enumerated: std::array::from_fn(|slot| parsed.per_type[slot].enumerated),
            completeness,
            restricted: parsed.restricted,
            has_restricted: parsed.has_restricted,
            limits,
        });
    }

    windows.sort_by_key(|window| window.from);
    rows.sort_by(|one, two| (one.date, one.kind, &one.repo).cmp(&(two.date, two.kind, &two.repo)));

    Ok(TypeBreakdown {
        contributions: rows,
        windows,
        notes,
    })
}

fn truncated_window(from: NaiveDate, to: NaiveDate, reason: &str) -> TypeWindow {
    TypeWindow {
        from,
        to,
        totals: [0; 4],
        enumerated: [0; 4],
        completeness: [BreakdownCompleteness::Truncated; 4],
        restricted: 0,
        has_restricted: false,
        limits: vec![reason.to_string()],
    }
}

/// Reads one window's response.
fn parse(data: &Value) -> Result<Parsed, GithubError> {
    let collection = data
        .get("viewer")
        .and_then(|viewer| viewer.get("contributionsCollection"))
        .ok_or(GithubError::SchemaMismatch {
            field: "viewer.contributionsCollection",
        })?;

    let mut totals = [0_u64; 4];
    for kind in ContributionType::ALL {
        totals[kind.slot()] = collection
            .get(kind.aggregate())
            .and_then(Value::as_u64)
            .ok_or(GithubError::SchemaMismatch {
                field: kind.aggregate(),
            })?;
    }

    let restricted = collection
        .get("restrictedContributionsCount")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let has_restricted = collection
        .get("hasAnyRestrictedContributions")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let per_type = std::array::from_fn(|slot| {
        let kind = ContributionType::ALL[slot];
        parse_type(collection, kind)
    });

    Ok(Parsed {
        totals,
        restricted,
        has_restricted,
        per_type,
    })
}

fn parse_type(collection: &Value, kind: ContributionType) -> TypeParse {
    let mut out = TypeParse {
        enumerated: 0,
        any_next_page: false,
        rows: Vec::new(),
    };
    let Some(connection) = collection.get(kind.connection()) else {
        return out;
    };

    if kind.grouped_by_repository() {
        let Some(entries) = connection.as_array() else {
            return out;
        };
        for entry in entries {
            let repo = entry
                .get("repository")
                .and_then(|repository| repository.get("nameWithOwner"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let contributions = entry.get("contributions");
            if contributions
                .and_then(|contributions| contributions.get("pageInfo"))
                .and_then(|page| page.get("hasNextPage"))
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                out.any_next_page = true;
            }
            for node in contributions
                .and_then(|contributions| contributions.get("nodes"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                out.enumerated += 1;
                if let Some(row) = row_of(node, kind, &repo) {
                    out.rows.push(row);
                }
            }
        }
    } else {
        if connection
            .get("pageInfo")
            .and_then(|page| page.get("hasNextPage"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            out.any_next_page = true;
        }
        for node in connection
            .get("nodes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            out.enumerated += 1;
            let repo = node
                .get("repository")
                .and_then(|repository| repository.get("nameWithOwner"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if let Some(row) = row_of(node, kind, &repo) {
                out.rows.push(row);
            }
        }
    }
    out
}

/// A node as a row, when it names a day.
fn row_of(
    node: &Value,
    kind: ContributionType,
    repo: &str,
) -> Option<(String, NaiveDate, String, String)> {
    let at = node.get("occurredAt").and_then(Value::as_str)?;
    let date = DateTime::parse_from_rfc3339(at)
        .ok()
        .map(|stamp| stamp.with_timezone(&Utc).date_naive())?;

    let (title, url) = match kind {
        ContributionType::Issue => subject(node, "issue", repo),
        ContributionType::PullRequest | ContributionType::Review => {
            subject(node, "pullRequest", repo)
        }
        ContributionType::Repository => subject(node, "repository", repo),
    };
    Some((repo.to_string(), date, title, url))
}

/// The title and url inside one of the fragment's objects.
fn subject(node: &Value, field: &str, fallback: &str) -> (String, String) {
    let subject = node.get(field);
    let title = subject
        .and_then(|subject| subject.get("title"))
        .or_else(|| subject.and_then(|subject| subject.get("nameWithOwner")))
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_string();
    let url = subject
        .and_then(|subject| subject.get("url"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    (title, url)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration as Wait;

    use contribmap_testkit::fake_github::{FakeGitHub, Reply};

    use crate::github::Secret;

    const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("a valid date")
    }

    fn client(server: &FakeGitHub) -> Client {
        Client::at(server.url(), Secret::new(TOKEN), Wait::from_secs(5))
    }

    fn node(at: &str, title: &str) -> Value {
        json!({
            "occurredAt": at,
            "issue": { "title": title, "url": "https://github.com/owner/one/issues/1" },
            "pullRequest": { "title": title, "url": "https://github.com/owner/one/pull/1" },
            "repository": { "nameWithOwner": title, "url": "https://github.com/owner/one" }
        })
    }

    fn grouped(repo: &str, nodes: Vec<Value>, next_page: bool) -> Value {
        json!({
            "repository": { "nameWithOwner": repo },
            "contributions": {
                "totalCount": nodes.len(),
                "pageInfo": { "hasNextPage": next_page },
                "nodes": nodes
            }
        })
    }

    fn created(nodes: Vec<Value>, next_page: bool) -> Value {
        json!({
            "totalCount": nodes.len(),
            "pageInfo": { "hasNextPage": next_page },
            "nodes": nodes
        })
    }

    /// A reply with the four totals and the four connections.
    fn reply(
        totals: [u64; 4],
        issues: Value,
        pulls: Value,
        reviews: Value,
        repositories: Value,
    ) -> Reply {
        Reply::Data(json!({ "viewer": { "contributionsCollection": {
            "totalIssueContributions": totals[0],
            "totalPullRequestContributions": totals[1],
            "totalPullRequestReviewContributions": totals[2],
            "totalRepositoryContributions": totals[3],
            "restrictedContributionsCount": 0,
            "hasAnyRestrictedContributions": false,
            "issueContributionsByRepository": issues,
            "pullRequestContributionsByRepository": pulls,
            "pullRequestReviewContributionsByRepository": reviews,
            "repositoryContributions": repositories
        } } }))
    }

    fn empty() -> Value {
        json!([])
    }

    #[test]
    fn an_empty_year_is_complete_and_explains_nothing() {
        let server = FakeGitHub::start(vec![reply(
            [0; 4],
            empty(),
            empty(),
            empty(),
            created(Vec::new(), false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        assert_eq!(
            types.completeness(ContributionType::Issue),
            BreakdownCompleteness::Complete
        );
        assert_eq!(types.counts_on(date(2027, 1, 3)), Some([0, 0, 0, 0]));
        assert_eq!(
            types.unattributed(date(2027, 1, 3), 5),
            Some(Unattributed::Remainder {
                itemised: 0,
                unattributed: 5
            })
        );
        assert!(types.notes.is_empty());
    }

    #[test]
    fn a_day_with_several_types_is_counted_by_type() {
        let server = FakeGitHub::start(vec![reply(
            [1, 1, 1, 1],
            json!([grouped(
                "owner/one",
                vec![node("2027-01-03T10:00:00Z", "a bug")],
                false
            )]),
            json!([grouped(
                "owner/one",
                vec![node("2027-01-03T11:00:00Z", "a change")],
                false
            )]),
            json!([grouped(
                "owner/two",
                vec![node("2027-01-03T12:00:00Z", "a review")],
                false
            )]),
            created(vec![node("2027-01-03T13:00:00Z", "owner/new")], false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        assert_eq!(types.counts_on(date(2027, 1, 3)), Some([1, 1, 1, 1]));
        assert_eq!(types.itemised_on(date(2027, 1, 3)), Some(4));
        // Four types accounted for, five in the remainder: one is left over.
        assert_eq!(
            types.unattributed(date(2027, 1, 3), 5),
            Some(Unattributed::Remainder {
                itemised: 4,
                unattributed: 1
            })
        );

        let created = types
            .contributions
            .iter()
            .find(|item| item.kind == ContributionType::Repository)
            .expect("the created repository");
        assert_eq!(created.repo, "owner/new");
        assert_eq!(created.title, "owner/new");
    }

    #[test]
    fn the_titles_come_from_each_fragment() {
        let server = FakeGitHub::start(vec![reply(
            [1, 0, 0, 0],
            json!([grouped(
                "owner/one",
                vec![node("2027-01-03T10:00:00Z", "a bug")],
                false
            )]),
            empty(),
            empty(),
            created(Vec::new(), false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");
        let issue = types.contributions.first().expect("the issue");

        assert_eq!(issue.title, "a bug");
        assert!(issue.url.ends_with("/issues/1"));
    }

    #[test]
    fn a_page_that_has_more_is_truncated_and_named() {
        // The connection says there is another page, so the enumeration is short
        // by an unknown amount: the window is marked, and the type yields no
        // counts rather than a floor presented as a total.
        let server = FakeGitHub::start(vec![reply(
            [5, 0, 0, 0],
            json!([grouped(
                "owner/one",
                vec![node("2027-01-03T10:00:00Z", "a bug")],
                true
            )]),
            empty(),
            empty(),
            created(Vec::new(), false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        assert_eq!(
            types.completeness(ContributionType::Issue),
            BreakdownCompleteness::Truncated
        );
        assert_eq!(types.counts_on(date(2027, 1, 3)), None);
        assert!(types
            .notes
            .iter()
            .any(|note| note.contains("issues opened") && note.contains("truncated")));
        assert!(types.windows[0].limits.contains(&"issues_page".to_string()));
    }

    #[test]
    fn a_total_that_disagrees_is_a_mismatch_not_a_silent_shortfall() {
        let server = FakeGitHub::start(vec![reply(
            [3, 0, 0, 0],
            json!([grouped(
                "owner/one",
                vec![node("2027-01-03T10:00:00Z", "a bug")],
                false
            )]),
            empty(),
            empty(),
            created(Vec::new(), false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        assert_eq!(
            types.completeness(ContributionType::Issue),
            BreakdownCompleteness::Mismatch
        );
        // A type that does not add up contributes no counts at all.
        assert_eq!(types.counts_on(date(2027, 1, 3)), None);
        assert!(types
            .notes
            .iter()
            .any(|note| note.contains("1 enumerated of 3 reported")));
    }

    #[test]
    fn more_itemised_than_the_remainder_is_reported_not_clamped() {
        let server = FakeGitHub::start(vec![reply(
            [2, 0, 0, 0],
            json!([grouped(
                "owner/one",
                vec![
                    node("2027-01-03T10:00:00Z", "one"),
                    node("2027-01-03T11:00:00Z", "two")
                ],
                false
            )]),
            empty(),
            empty(),
            created(Vec::new(), false),
        )])
        .expect("server");

        let mut types =
            fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        // Two issues itemised, but only one was left unattributed.
        assert_eq!(
            types.unattributed(date(2027, 1, 3), 1),
            Some(Unattributed::Exceeds {
                itemised: 2,
                non_itemised: 1
            })
        );

        types.note_over_count(date(2027, 1, 3), 2, 1);
        assert!(types
            .notes
            .iter()
            .any(|note| note.contains("more than the 1 GitHub left unattributed")));
    }

    #[test]
    fn a_day_no_window_covers_is_unknown_not_zero() {
        let server = FakeGitHub::start(vec![reply(
            [0; 4],
            empty(),
            empty(),
            empty(),
            created(Vec::new(), false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        assert_eq!(types.counts_on(date(2027, 3, 3)), None);
        assert_eq!(types.unattributed(date(2027, 3, 3), 4), None);
    }

    #[test]
    fn the_relationship_evidence_is_repositories_with_an_issue_or_a_pull_request() {
        let server = FakeGitHub::start(vec![reply(
            [1, 1, 1, 0],
            json!([grouped(
                "owner/one",
                vec![node("2027-01-03T10:00:00Z", "a bug")],
                false
            )]),
            json!([grouped(
                "owner/two",
                vec![node("2027-01-04T10:00:00Z", "a change")],
                false
            )]),
            json!([grouped(
                "owner/three",
                vec![node("2027-01-05T10:00:00Z", "a review")],
                false
            )]),
            created(Vec::new(), false),
        )])
        .expect("server");

        let types = fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a fetch");

        // A review is not evidence of opening anything (D4).
        assert_eq!(
            types.opened_issue_or_pr(),
            vec!["owner/one".to_string(), "owner/two".to_string()]
        );
    }

    #[test]
    fn a_response_without_the_collection_is_a_schema_mismatch() {
        let server = FakeGitHub::start(vec![Reply::Data(json!({ "viewer": {} }))]).expect("server");

        let error =
            fetch(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect_err("a mismatch");

        assert!(matches!(error, GithubError::SchemaMismatch { .. }));
    }
}
