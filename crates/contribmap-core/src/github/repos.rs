//! Per-repository, per-day commit contributions from the API alone (M1.4).
//!
//! Three questions, three functions: which repositories made commit
//! contributions on which days ([`breakdown`]), what repositories exist at all
//! ([`list`]), and which organisations the viewer belongs to ([`organizations`]).
//!
//! The breakdown is the one that needs care. A window can be answered in a way
//! that is arithmetically tidy and still incomplete — GitHub caps
//! `maxRepositories` and caps a repository's contribution list — so every window
//! carries a [`BreakdownAudit`] with the raw aggregates beside the enumerated
//! totals, and a state assigned in the fixed order of D9. Only a `Complete`
//! window yields per-day counts; anything else yields `None`, because a missing
//! repository is not a repository with zero commits.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, NaiveDate};
use serde_json::{json, Value};

use crate::github::cache::{cached_query, CacheOptions, Freshness, Key};
use crate::github::{Client, GithubError, TokenKind};

/// How many repositories one breakdown request may return.
pub const MAX_REPOSITORIES: u64 = 100;

/// How many repositories or organisations one list request may return.
const PAGE: u64 = 100;

/// The most pages a list request may walk before giving up.
const PAGE_GUARD: usize = 50;

/// The shortest window the breakdown will narrow to before accepting truncation.
const MIN_WINDOW_DAYS: i64 = 1;

/// The most windows one breakdown may fetch before giving up.
const WINDOW_GUARD: usize = 400;

/// A repository, as the API names it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepoRef {
    /// `owner/name`.
    pub name_with_owner: String,
    /// The web URL.
    pub url: String,
    /// Whether the repository is private.
    pub is_private: bool,
    /// Whether it is a fork.
    pub is_fork: bool,
}

/// The viewer's permission on a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoryPermission {
    /// Admin.
    Admin,
    /// Maintain.
    Maintain,
    /// Write.
    Write,
    /// Triage.
    Triage,
    /// Read.
    Read,
}

impl RepositoryPermission {
    /// Parses the value GitHub returns.
    #[must_use]
    pub fn from_api(text: &str) -> Option<Self> {
        match text {
            "ADMIN" => Some(RepositoryPermission::Admin),
            "MAINTAIN" => Some(RepositoryPermission::Maintain),
            "WRITE" => Some(RepositoryPermission::Write),
            "TRIAGE" => Some(RepositoryPermission::Triage),
            "READ" => Some(RepositoryPermission::Read),
            _ => None,
        }
    }

    /// The spelling GitHub uses.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            RepositoryPermission::Admin => "ADMIN",
            RepositoryPermission::Maintain => "MAINTAIN",
            RepositoryPermission::Write => "WRITE",
            RepositoryPermission::Triage => "TRIAGE",
            RepositoryPermission::Read => "READ",
        }
    }
}

/// A repository's identity, for a parent reference.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepoKey(pub String);

/// One repository the tool knows about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoInfo {
    /// The repository.
    pub repo: RepoRef,
    /// The owner's login.
    pub owner: String,
    /// The default branch, when it could be read.
    pub default_branch: Option<String>,
    /// The viewer's permission, or `None` when the token cannot read it.
    ///
    /// `None` is *unknown*, never `READ` (D4).
    pub viewer_permission: Option<RepositoryPermission>,
    /// The parent, when the repository is a fork.
    pub parent: Option<RepoKey>,
}

/// The repositories the tool knows about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoList {
    /// The repositories, ordered by name.
    pub repos: Vec<RepoInfo>,
    /// Whether the list was fetched in full.
    ///
    /// `false` when a page guard stopped the walk or the fetched count differs
    /// from `totalCount`. The list is supplementary and never a source of
    /// totals, so an incomplete list is a label, not an error (D8).
    pub complete: bool,
}

impl RepoList {
    /// Adds the repositories the breakdown saw but the list did not return.
    ///
    /// A repository that contributed is a fact even when the list missed it, so
    /// it is added with its unknown fields left `None` rather than defaulted.
    /// `complete` is not changed: it describes the API's own list, and a merge
    /// cannot make a partial list whole (D8).
    pub fn merge_contributions(&mut self, breakdown: &CommitBreakdown) {
        let mut seen: BTreeSet<String> = self
            .repos
            .iter()
            .map(|info| info.repo.name_with_owner.clone())
            .collect();

        for row in &breakdown.days {
            if !seen.insert(row.repo.name_with_owner.clone()) {
                continue;
            }
            let owner = row
                .repo
                .name_with_owner
                .split_once('/')
                .map_or_else(String::new, |(owner, _)| owner.to_string());
            self.repos.push(RepoInfo {
                repo: row.repo.clone(),
                owner,
                default_branch: None,
                viewer_permission: None,
                parent: None,
            });
        }

        self.repos
            .sort_by(|left, right| left.repo.name_with_owner.cmp(&right.repo.name_with_owner));
    }
}

/// Commit contributions for one repository on one day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoDayCommits {
    /// The repository.
    pub repo: RepoRef,
    /// The day, from `occurredAt` in its own offset (D5).
    pub date: NaiveDate,
    /// How many commits.
    pub commit_count: u32,
}

/// How trustworthy a window's breakdown is (D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BreakdownCompleteness {
    /// The aggregates were not retrieved.
    Unknown,
    /// A limit was hit, so the enumeration is short by an unknown amount.
    Truncated,
    /// Enumerated commits and repositories equal the aggregates.
    Complete,
    /// The numbers differ and restricted contributions exist.
    VisibilityLimited,
    /// The numbers differ, unexplained.
    Mismatch,
}

impl BreakdownCompleteness {
    /// Whether per-day counts may be derived from this window.
    #[must_use]
    pub fn yields_counts(self) -> bool {
        self == BreakdownCompleteness::Complete
    }

    /// The state as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            BreakdownCompleteness::Unknown => "unknown",
            BreakdownCompleteness::Truncated => "truncated",
            BreakdownCompleteness::Complete => "complete",
            BreakdownCompleteness::VisibilityLimited => "visibility_limited",
            BreakdownCompleteness::Mismatch => "mismatch",
        }
    }
}

/// The raw numbers a completeness decision was made from (D9).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BreakdownAudit {
    /// `totalCommitContributions`.
    pub aggregate_commits: Option<u32>,
    /// `totalRepositoriesWithContributedCommits`.
    pub aggregate_repos: Option<u32>,
    /// `restrictedContributionsCount`.
    pub restricted_contributions: Option<u32>,
    /// `hasAnyRestrictedContributions`.
    pub has_restricted: Option<bool>,
    /// Σ `commitCount` over the enumerated contributions.
    pub enumerated_commits: u32,
    /// How many distinct repositories were enumerated.
    pub enumerated_repos: u32,
    /// The limits that were hit, by name.
    pub limits_hit: Vec<String>,
    /// Why the state is what it is, in one line.
    pub reason: String,
}

/// One fetched window and its verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakdownWindow {
    /// The first day of the window.
    pub from: NaiveDate,
    /// The last day of the window.
    pub to: NaiveDate,
    /// The state.
    pub completeness: BreakdownCompleteness,
    /// The numbers behind it.
    pub audit: BreakdownAudit,
}

/// A year's commit contributions, with the audit that qualifies them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommitBreakdown {
    /// One entry per repository and day, from `Complete` windows only.
    pub days: Vec<RepoDayCommits>,
    /// Every fetched window, in date order.
    pub windows: Vec<BreakdownWindow>,
    /// Things the fetch had to say: truncation, guards, negative remainders.
    pub notes: Vec<String>,
}

impl CommitBreakdown {
    /// The window that covers `date`, if any was fetched.
    #[must_use]
    pub fn window_for(&self, date: NaiveDate) -> Option<&BreakdownWindow> {
        self.windows
            .iter()
            .find(|window| window.from <= date && date <= window.to)
    }

    /// How trustworthy `date`'s breakdown is.
    ///
    /// `Unknown` when no window covers the day at all.
    #[must_use]
    pub fn completeness_on(&self, date: NaiveDate) -> BreakdownCompleteness {
        self.window_for(date)
            .map_or(BreakdownCompleteness::Unknown, |window| window.completeness)
    }

    /// The enumerated commits on `date`, or `None` when the window is not
    /// `Complete`.
    ///
    /// `None` is not zero: it means the number is unknown, and no later
    /// calculation may treat a missing repository as one that contributed
    /// nothing (D9).
    #[must_use]
    pub fn commits_on(&self, date: NaiveDate) -> Option<u32> {
        if !self.completeness_on(date).yields_counts() {
            return None;
        }
        Some(
            self.days
                .iter()
                .filter(|row| row.date == date)
                .map(|row| row.commit_count)
                .sum(),
        )
    }

    /// The calendar count minus the enumerated commits.
    ///
    /// `None` when the window is not `Complete`, or when the enumeration exceeds
    /// the calendar's own count — the two layers disagreeing is a finding, not a
    /// zero to clamp.
    #[must_use]
    pub fn non_itemised(&self, date: NaiveDate, actual: u32) -> Option<u32> {
        let enumerated = self.commits_on(date)?;
        actual.checked_sub(enumerated)
    }

    /// The repositories that contributed on `date`, when the window is
    /// `Complete`.
    #[must_use]
    pub fn repos_on(&self, date: NaiveDate) -> Option<Vec<&RepoDayCommits>> {
        self.completeness_on(date)
            .yields_counts()
            .then(|| self.days.iter().filter(|row| row.date == date).collect())
    }
}

const BREAKDOWN_QUERY: &str = r#"query Breakdown($from: DateTime!, $to: DateTime!, $max: Int!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      totalCommitContributions
      totalRepositoriesWithContributedCommits
      restrictedContributionsCount
      hasAnyRestrictedContributions
      commitContributionsByRepository(maxRepositories: $max) {
        repository {
          nameWithOwner
          url
          isPrivate
          isFork
          viewerPermission
          defaultBranchRef { name }
          parent { nameWithOwner }
          owner { login }
        }
        contributions(first: 100) {
          totalCount
          pageInfo { hasNextPage }
          nodes { occurredAt commitCount }
        }
      }
    }
  }
}"#;

const LIST_QUERY: &str = r#"query Repositories($first: Int!, $cursor: String) {
  viewer {
    repositories(first: $first, after: $cursor, ownerAffiliations: OWNER, orderBy: { field: PUSHED_AT, direction: DESC }) {
      totalCount
      pageInfo { hasNextPage endCursor }
      nodes {
        nameWithOwner
        url
        isPrivate
        isFork
        viewerPermission
        defaultBranchRef { name }
        parent { nameWithOwner }
        owner { login }
      }
    }
  }
}"#;

const ORGANIZATIONS_QUERY: &str = r#"query Organizations($first: Int!, $cursor: String) {
  viewer {
    organizations(first: $first, after: $cursor) {
      totalCount
      pageInfo { hasNextPage endCursor }
      nodes { login }
    }
  }
}"#;

/// Fetches the per-repository, per-day commit contributions for a range.
///
/// Windows that hit a limit are split and fetched again; a window that cannot be
/// narrowed is kept and marked [`BreakdownCompleteness::Truncated`] rather than
/// dropped.
///
/// # Errors
///
/// [`GithubError`] from the request, or a `SchemaMismatch` naming the field that
/// was not what §7 expects.
pub fn breakdown(
    client: &Client,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<CommitBreakdown, GithubError> {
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

/// Fetches a breakdown through the cache, reporting how fresh it is.
///
/// # Errors
///
/// [`GithubError`] when there is no answer and no usable cached one.
pub fn breakdown_cached(
    client: &Client,
    from: NaiveDate,
    to: NaiveDate,
    options: CacheOptions<'_>,
) -> Result<(CommitBreakdown, Freshness), GithubError> {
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
                name: "breakdown".to_string(),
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

/// The query-set version: bump it when a document changes meaning.
const QUERY_SET: u32 = 1;

fn run<F>(mut query: F, from: NaiveDate, to: NaiveDate) -> Result<CommitBreakdown, GithubError>
where
    F: FnMut(&'static str, Value) -> Result<Value, GithubError>,
{
    let mut rows: BTreeMap<(NaiveDate, String), (RepoRef, u32)> = BTreeMap::new();
    let mut windows = Vec::new();
    let mut notes = Vec::new();
    let mut queue = vec![(from, to)];
    let mut fetched = 0_usize;

    while let Some((start, end)) = queue.pop() {
        if fetched >= WINDOW_GUARD {
            notes.push(format!(
                "stopped after {WINDOW_GUARD} windows; {start}..={end} was not fetched"
            ));
            windows.push(BreakdownWindow {
                from: start,
                to: end,
                completeness: BreakdownCompleteness::Truncated,
                audit: BreakdownAudit {
                    limits_hit: vec!["window_guard".to_string()],
                    reason: format!("the window guard of {WINDOW_GUARD} was reached"),
                    ..BreakdownAudit::default()
                },
            });
            continue;
        }
        fetched += 1;

        let data = query(
            BREAKDOWN_QUERY,
            json!({
                "from": stamp(start),
                "to": stamp(end),
                "max": MAX_REPOSITORIES,
            }),
        )?;
        let parsed = parse_breakdown(&data)?;

        let mut limits = Vec::new();
        if u64::from(parsed.repos) >= MAX_REPOSITORIES {
            limits.push("max_repositories".to_string());
        }
        if parsed.any_next_page {
            limits.push("contributions_page".to_string());
        }

        if !limits.is_empty() && (end - start).num_days() > MIN_WINDOW_DAYS {
            let middle = start + Duration::days((end - start).num_days() / 2);
            queue.push((middle + Duration::days(1), end));
            queue.push((start, middle));
            continue;
        }

        let audit = BreakdownAudit {
            aggregate_commits: parsed.aggregate_commits,
            aggregate_repos: parsed.aggregate_repos,
            restricted_contributions: parsed.restricted,
            has_restricted: parsed.has_restricted,
            enumerated_commits: parsed.enumerated_commits,
            enumerated_repos: parsed.repos,
            limits_hit: limits,
            reason: String::new(),
        };
        let completeness = audit.completeness();
        let audit = BreakdownAudit {
            reason: audit.explain(completeness),
            ..audit
        };

        if completeness == BreakdownCompleteness::Truncated {
            notes.push(format!(
                "{}..={start} is truncated: {}",
                end,
                audit.reason.clone()
            ));
        }
        if completeness.yields_counts() {
            for entry in parsed.entries {
                for (date, count) in entry.counts {
                    rows.entry((date, entry.repo.name_with_owner.clone()))
                        .and_modify(|(_, total)| *total = total.saturating_add(count))
                        .or_insert_with(|| (entry.repo.clone(), count));
                }
            }
        }

        windows.push(BreakdownWindow {
            from: start,
            to: end,
            completeness,
            audit,
        });
    }

    windows.sort_by_key(|window| window.from);

    let days = rows
        .into_iter()
        .map(|((date, _), (repo, commit_count))| RepoDayCommits {
            repo,
            date,
            commit_count,
        })
        .collect();

    Ok(CommitBreakdown {
        days,
        windows,
        notes,
    })
}

impl BreakdownAudit {
    /// The state, assigned in the fixed order of D9.
    #[must_use]
    pub fn completeness(&self) -> BreakdownCompleteness {
        if self.aggregate_commits.is_none() || self.aggregate_repos.is_none() {
            return BreakdownCompleteness::Unknown;
        }
        if !self.limits_hit.is_empty() {
            return BreakdownCompleteness::Truncated;
        }
        if Some(self.enumerated_commits) == self.aggregate_commits
            && Some(self.enumerated_repos) == self.aggregate_repos
        {
            return BreakdownCompleteness::Complete;
        }
        if self.restricted_contributions.is_some_and(|count| count > 0)
            || self.has_restricted == Some(true)
        {
            return BreakdownCompleteness::VisibilityLimited;
        }
        BreakdownCompleteness::Mismatch
    }

    fn explain(&self, state: BreakdownCompleteness) -> String {
        match state {
            BreakdownCompleteness::Unknown => {
                "the aggregates were not returned, so nothing can be checked".to_string()
            }
            BreakdownCompleteness::Truncated => {
                format!("a limit was hit: {}", self.limits_hit.join(", "))
            }
            BreakdownCompleteness::Complete => format!(
                "the enumeration matches the aggregates: {} commits in {} repositories",
                self.enumerated_commits, self.enumerated_repos
            ),
            BreakdownCompleteness::VisibilityLimited => format!(
                "{} enumerated commits against {} reported, with {} restricted contributions",
                self.enumerated_commits,
                self.aggregate_commits
                    .map_or_else(|| "?".to_string(), |value| value.to_string()),
                self.restricted_contributions
                    .map_or_else(|| "an unknown number of".to_string(), |value| value.to_string())
            ),
            BreakdownCompleteness::Mismatch => format!(
                "{} enumerated commits against {} reported, with no restricted contributions to explain it",
                self.enumerated_commits,
                self.aggregate_commits
                    .map_or_else(|| "?".to_string(), |value| value.to_string())
            ),
        }
    }
}

/// Fetches the viewer's repositories, and merges in the ones the breakdown saw.
///
/// The list is supplementary (D8): it locates clones and supplies relationship
/// evidence, and never a contribution total.
///
/// # Errors
///
/// [`GithubError`] from the request, or a `SchemaMismatch`.
pub fn list(client: &Client) -> Result<RepoList, GithubError> {
    let mut repos: BTreeMap<String, RepoInfo> = BTreeMap::new();
    let mut cursor: Option<String> = None;
    let mut complete = false;

    for page in 0..PAGE_GUARD {
        let response = client.graphql(LIST_QUERY, json!({ "first": PAGE, "cursor": cursor }))?;
        let connection = response
            .data
            .get("viewer")
            .and_then(|viewer| viewer.get("repositories"))
            .ok_or(GithubError::SchemaMismatch {
                field: "repositories",
            })?;

        let total = connection.get("totalCount").and_then(Value::as_u64);
        for node in nodes(connection) {
            let info = parse_repo_info(&node)?;
            repos.insert(info.repo.name_with_owner.clone(), info);
        }

        let next = connection
            .get("pageInfo")
            .and_then(|info| info.get("hasNextPage"))
            .and_then(Value::as_bool)
            .unwrap_or(false);

        if !next {
            complete = total.is_some_and(|total| total == repos.len() as u64);
            if page + 1 == PAGE_GUARD {
                complete = false;
            }
            break;
        }

        cursor = connection
            .get("pageInfo")
            .and_then(|info| info.get("endCursor"))
            .and_then(Value::as_str)
            .map(str::to_string);

        if cursor.is_none() {
            break;
        }
    }

    Ok(RepoList {
        repos: repos.into_values().collect(),
        complete,
    })
}

/// The organisations the viewer belongs to, or `None` when the token cannot read
/// them.
///
/// `None` is unknown evidence (D4), not "belongs to none".
///
/// # Errors
///
/// [`GithubError`] for any failure other than a refused permission.
pub fn organizations(client: &Client) -> Result<Option<Vec<String>>, GithubError> {
    let mut names = BTreeSet::new();
    let mut cursor: Option<String> = None;

    for _ in 0..PAGE_GUARD {
        let response = client.graphql(
            ORGANIZATIONS_QUERY,
            json!({ "first": PAGE, "cursor": cursor }),
        );
        let response = match response {
            Ok(response) => response,
            Err(GithubError::MissingScope) => return Ok(None),
            Err(error) => return Err(error),
        };

        let Some(connection) = response
            .data
            .get("viewer")
            .and_then(|viewer| viewer.get("organizations"))
        else {
            return Ok(None);
        };

        for node in nodes(connection) {
            if let Some(login) = node.get("login").and_then(Value::as_str) {
                names.insert(login.to_string());
            }
        }

        let next = connection
            .get("pageInfo")
            .and_then(|info| info.get("hasNextPage"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !next {
            break;
        }
        cursor = connection
            .get("pageInfo")
            .and_then(|info| info.get("endCursor"))
            .and_then(Value::as_str)
            .map(str::to_string);
        if cursor.is_none() {
            break;
        }
    }

    Ok(Some(names.into_iter().collect()))
}

fn nodes(connection: &Value) -> Vec<Value> {
    connection
        .get("nodes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn parse_repo_info(node: &Value) -> Result<RepoInfo, GithubError> {
    let name_with_owner = text(node, "nameWithOwner")?;
    Ok(RepoInfo {
        repo: RepoRef {
            url: text(node, "url")?,
            is_private: node
                .get("isPrivate")
                .and_then(Value::as_bool)
                .ok_or(GithubError::SchemaMismatch { field: "isPrivate" })?,
            is_fork: node
                .get("isFork")
                .and_then(Value::as_bool)
                .ok_or(GithubError::SchemaMismatch { field: "isFork" })?,
            name_with_owner,
        },
        owner: node
            .get("owner")
            .and_then(|owner| owner.get("login"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| {
                node.get("nameWithOwner")
                    .and_then(Value::as_str)
                    .and_then(|name| name.split_once('/'))
                    .map_or_else(String::new, |(owner, _)| owner.to_string())
            }),
        default_branch: node
            .get("defaultBranchRef")
            .and_then(|branch| branch.get("name"))
            .and_then(Value::as_str)
            .map(str::to_string),
        viewer_permission: node
            .get("viewerPermission")
            .and_then(Value::as_str)
            .and_then(RepositoryPermission::from_api),
        parent: node
            .get("parent")
            .and_then(|parent| parent.get("nameWithOwner"))
            .and_then(Value::as_str)
            .map(|name| RepoKey(name.to_string())),
    })
}

/// One window's parsed answer.
struct Parsed {
    aggregate_commits: Option<u32>,
    aggregate_repos: Option<u32>,
    restricted: Option<u32>,
    has_restricted: Option<bool>,
    enumerated_commits: u32,
    repos: u32,
    any_next_page: bool,
    entries: Vec<Entry>,
}

struct Entry {
    repo: RepoRef,
    counts: Vec<(NaiveDate, u32)>,
}

fn parse_breakdown(data: &Value) -> Result<Parsed, GithubError> {
    let collection = data
        .get("viewer")
        .and_then(|viewer| viewer.get("contributionsCollection"))
        .ok_or(GithubError::SchemaMismatch {
            field: "contributionsCollection",
        })?;

    let entries = collection
        .get("commitContributionsByRepository")
        .and_then(Value::as_array)
        .ok_or(GithubError::SchemaMismatch {
            field: "commitContributionsByRepository",
        })?;

    let mut parsed = Parsed {
        aggregate_commits: number(collection, "totalCommitContributions"),
        aggregate_repos: number(collection, "totalRepositoriesWithContributedCommits"),
        restricted: number(collection, "restrictedContributionsCount"),
        has_restricted: collection
            .get("hasAnyRestrictedContributions")
            .and_then(Value::as_bool),
        enumerated_commits: 0,
        repos: 0,
        any_next_page: false,
        entries: Vec::new(),
    };

    for entry in entries {
        let node = entry.get("repository").ok_or(GithubError::SchemaMismatch {
            field: "repository",
        })?;
        let repo = RepoRef {
            name_with_owner: text(node, "nameWithOwner")?,
            url: text(node, "url")?,
            is_private: node
                .get("isPrivate")
                .and_then(Value::as_bool)
                .ok_or(GithubError::SchemaMismatch { field: "isPrivate" })?,
            is_fork: node
                .get("isFork")
                .and_then(Value::as_bool)
                .ok_or(GithubError::SchemaMismatch { field: "isFork" })?,
        };

        let contributions = entry
            .get("contributions")
            .ok_or(GithubError::SchemaMismatch {
                field: "contributions",
            })?;

        if contributions
            .get("pageInfo")
            .and_then(|info| info.get("hasNextPage"))
            .and_then(Value::as_bool)
            == Some(true)
        {
            parsed.any_next_page = true;
        }

        let mut counts = Vec::new();
        for contribution in contributions
            .get("nodes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let occurred = contribution
                .get("occurredAt")
                .and_then(Value::as_str)
                .and_then(|text| DateTime::parse_from_rfc3339(text).ok())
                .ok_or(GithubError::SchemaMismatch {
                    field: "occurredAt",
                })?;
            let count = contribution
                .get("commitCount")
                .and_then(Value::as_u64)
                .and_then(|count| u32::try_from(count).ok())
                .ok_or(GithubError::SchemaMismatch {
                    field: "commitCount",
                })?;

            parsed.enumerated_commits = parsed.enumerated_commits.saturating_add(count);
            // D5: the day is the date in the timestamp's own offset.
            counts.push((occurred.date_naive(), count));
        }

        parsed.repos += 1;
        parsed.entries.push(Entry { repo, counts });
    }

    Ok(parsed)
}

fn text(value: &Value, field: &'static str) -> Result<String, GithubError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or(GithubError::SchemaMismatch { field })
}

fn number(value: &Value, field: &str) -> Option<u32> {
    value
        .get(field)
        .and_then(Value::as_u64)
        .and_then(|number| u32::try_from(number).ok())
}

fn stamp(date: NaiveDate) -> String {
    format!("{}T00:00:00Z", date.format("%Y-%m-%d"))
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

    fn repo(name: &str, private: bool, fork: bool) -> Value {
        json!({
            "nameWithOwner": name,
            "url": format!("https://github.com/{name}"), // network-surface: allow test fixture data
            "isPrivate": private,
            "isFork": fork,
            "viewerPermission": "ADMIN",
            "defaultBranchRef": { "name": "main" },
            "parent": if fork { json!({ "nameWithOwner": "upstream/base" }) } else { Value::Null },
            "owner": { "login": name.split('/').next().unwrap_or("owner") }
        })
    }

    fn contribution(at: &str, count: u64) -> Value {
        json!({ "occurredAt": at, "commitCount": count })
    }

    fn entry(repository: Value, contributions: Vec<Value>, next_page: bool) -> Value {
        json!({
            "repository": repository,
            "contributions": {
                "totalCount": contributions.len(),
                "pageInfo": { "hasNextPage": next_page },
                "nodes": contributions
            }
        })
    }

    fn breakdown_reply(entries: Vec<Value>, commits: u64, repos: u64, restricted: u64) -> Reply {
        Reply::Data(json!({ "viewer": { "contributionsCollection": {
            "totalCommitContributions": commits,
            "totalRepositoriesWithContributedCommits": repos,
            "restrictedContributionsCount": restricted,
            "hasAnyRestrictedContributions": restricted > 0,
            "commitContributionsByRepository": entries
        } } }))
    }

    /// A one-day reply used by the narrowing tests: `repos` entries, each with
    /// one commit, and aggregates that agree with them.
    fn small_window(day: &str, repos: usize) -> Reply {
        let entries: Vec<Value> = (0..repos)
            .map(|index| {
                entry(
                    repo(&format!("owner/repo{index}"), false, false),
                    vec![contribution(&format!("{day}T10:00:00Z"), 1)],
                    false,
                )
            })
            .collect();
        breakdown_reply(entries, repos as u64, repos as u64, 0)
    }

    #[test]
    fn a_breakdown_is_grouped_by_repository_and_day() {
        let server = FakeGitHub::start(vec![breakdown_reply(
            vec![
                entry(
                    repo("owner/one", false, false),
                    vec![
                        contribution("2027-01-03T10:00:00Z", 2),
                        contribution("2027-01-03T18:00:00Z", 1),
                        contribution("2027-01-04T09:00:00Z", 4),
                    ],
                    false,
                ),
                entry(
                    repo("owner/two", true, true),
                    vec![contribution("2027-01-03T12:00:00Z", 3)],
                    false,
                ),
            ],
            10,
            2,
            0,
        )])
        .expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        assert_eq!(breakdown.windows.len(), 1);
        assert_eq!(
            breakdown.completeness_on(date(2027, 1, 3)),
            BreakdownCompleteness::Complete
        );
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), Some(6));
        assert_eq!(breakdown.commits_on(date(2027, 1, 4)), Some(4));

        let third = breakdown
            .repos_on(date(2027, 1, 3))
            .expect("a complete day");
        assert_eq!(third.len(), 2);
        let private = third
            .iter()
            .find(|row| row.repo.name_with_owner == "owner/two")
            .expect("the private repository");
        assert!(private.repo.is_private);
        assert!(private.repo.is_fork);
    }

    #[test]
    fn a_day_with_other_contribution_types_only_is_all_remainder() {
        let server = FakeGitHub::start(vec![breakdown_reply(Vec::new(), 0, 0, 0)]).expect("server");
        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        // The calendar says 5 (issues, reviews), the breakdown says nothing.
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), Some(0));
        assert_eq!(breakdown.non_itemised(date(2027, 1, 3), 5), Some(5));
    }

    #[test]
    fn a_negative_remainder_is_unknown_not_zero() {
        let server = FakeGitHub::start(vec![breakdown_reply(
            vec![entry(
                repo("owner/one", false, false),
                vec![contribution("2027-01-03T10:00:00Z", 4)],
                false,
            )],
            4,
            1,
            0,
        )])
        .expect("server");
        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        // The calendar says 2 but the breakdown enumerates 4.
        assert_eq!(breakdown.non_itemised(date(2027, 1, 3), 2), None);
    }

    #[test]
    fn a_limit_hit_is_truncated_even_when_the_totals_match() {
        // 100 repositories is the cap; the aggregates agree, and it is still not
        // complete (D9's order puts Truncated before Complete).
        let entries: Vec<Value> = (0..100)
            .map(|index| {
                entry(
                    repo(&format!("owner/repo{index}"), false, false),
                    vec![contribution("2027-01-03T10:00:00Z", 1)],
                    false,
                )
            })
            .collect();
        let server =
            FakeGitHub::start(vec![breakdown_reply(entries, 100, 100, 0)]).expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 3), date(2027, 1, 3)).expect("a breakdown");

        assert_eq!(
            breakdown.windows.len(),
            1,
            "a single day cannot be narrowed"
        );
        assert_eq!(
            breakdown.windows[0].completeness,
            BreakdownCompleteness::Truncated
        );
        assert_eq!(
            breakdown.windows[0].audit.limits_hit,
            vec!["max_repositories"]
        );
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), None);
        assert!(breakdown
            .notes
            .iter()
            .any(|note| note.contains("truncated")));
    }

    #[test]
    fn a_truncated_window_is_narrowed_until_it_fits() {
        // Four days: the whole range hits the cap, each half is small enough.
        // A four-day range bisects into 1–2 January and 3–4 January, which the
        // routes below can name exactly.
        let capped: Vec<Value> = (0..100)
            .map(|index| {
                entry(
                    repo(&format!("owner/repo{index}"), false, false),
                    vec![contribution("2027-01-01T10:00:00Z", 1)],
                    false,
                )
            })
            .collect();

        let server = FakeGitHub::routed(
            vec![
                (
                    "\"to\":\"2027-01-02T00:00:00Z\"",
                    small_window("2027-01-01", 2),
                ),
                (
                    "\"from\":\"2027-01-03T00:00:00Z\"",
                    small_window("2027-01-03", 1),
                ),
                (
                    "\"to\":\"2027-01-04T00:00:00Z\"",
                    breakdown_reply(capped, 100, 100, 0),
                ),
            ],
            small_window("2027-01-01", 1),
        )
        .expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 4)).expect("a breakdown");

        assert_eq!(server.requests(), 3, "the range and its two halves");
        assert_eq!(breakdown.windows.len(), 2, "only the leaves are recorded");
        assert_eq!(breakdown.windows[0].from, date(2027, 1, 1));
        assert_eq!(breakdown.windows[0].to, date(2027, 1, 2));
        assert_eq!(breakdown.windows[1].from, date(2027, 1, 3));
        assert_eq!(breakdown.windows[1].to, date(2027, 1, 4));
        assert!(breakdown
            .windows
            .iter()
            .all(|window| window.completeness == BreakdownCompleteness::Complete));
        assert_eq!(breakdown.commits_on(date(2027, 1, 1)), Some(2));
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), Some(1));
    }

    #[test]
    fn a_page_of_contributions_that_continues_is_truncated() {
        let server = FakeGitHub::start(vec![breakdown_reply(
            vec![entry(
                repo("owner/busy", false, false),
                vec![contribution("2027-01-03T10:00:00Z", 100)],
                true,
            )],
            100,
            1,
            0,
        )])
        .expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 3), date(2027, 1, 3)).expect("a breakdown");

        assert_eq!(
            breakdown.windows[0].completeness,
            BreakdownCompleteness::Truncated
        );
        assert_eq!(
            breakdown.windows[0].audit.limits_hit,
            vec!["contributions_page"]
        );
    }

    #[test]
    fn differing_totals_with_restricted_contributions_are_visibility_limited() {
        let server = FakeGitHub::start(vec![breakdown_reply(
            vec![entry(
                repo("owner/one", false, false),
                vec![contribution("2027-01-03T10:00:00Z", 3)],
                false,
            )],
            10,
            1,
            7,
        )])
        .expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        assert_eq!(
            breakdown.windows[0].completeness,
            BreakdownCompleteness::VisibilityLimited
        );
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), None);
        assert!(breakdown.windows[0].audit.reason.contains("restricted"));
    }

    #[test]
    fn differing_totals_without_restricted_contributions_are_a_mismatch() {
        let server = FakeGitHub::start(vec![breakdown_reply(
            vec![entry(
                repo("owner/one", false, false),
                vec![contribution("2027-01-03T10:00:00Z", 3)],
                false,
            )],
            10,
            1,
            0,
        )])
        .expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        assert_eq!(
            breakdown.windows[0].completeness,
            BreakdownCompleteness::Mismatch
        );
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), None);
    }

    #[test]
    fn missing_aggregates_are_unknown() {
        let server = FakeGitHub::start(vec![Reply::Data(json!({ "viewer": {
            "contributionsCollection": {
                "commitContributionsByRepository": []
            }
        } }))])
        .expect("server");

        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        assert_eq!(
            breakdown.windows[0].completeness,
            BreakdownCompleteness::Unknown
        );
        assert_eq!(breakdown.commits_on(date(2027, 1, 3)), None);
    }

    #[test]
    fn a_day_no_window_covers_is_unknown() {
        let server = FakeGitHub::start(vec![small_window("2027-01-03", 1)]).expect("server");
        let breakdown =
            breakdown(&client(&server), date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        assert_eq!(
            breakdown.completeness_on(date(2027, 6, 1)),
            BreakdownCompleteness::Unknown
        );
        assert_eq!(breakdown.commits_on(date(2027, 6, 1)), None);
    }

    #[test]
    fn an_unreadable_permission_is_none_rather_than_read() {
        let mut node = repo("owner/one", false, false);
        node["viewerPermission"] = Value::Null;
        let server = FakeGitHub::start(vec![Reply::Data(json!({ "viewer": { "repositories": {
            "totalCount": 1,
            "pageInfo": { "hasNextPage": false, "endCursor": Value::Null },
            "nodes": [node]
        } } }))])
        .expect("server");

        let list = list(&client(&server)).expect("a list");

        assert_eq!(list.repos.len(), 1);
        assert_eq!(list.repos[0].viewer_permission, None);
        assert!(list.complete);
    }

    #[test]
    fn the_list_is_paginated() {
        let page = |name: &str, next: bool, cursor: &str, total: u64| {
            Reply::Data(json!({ "viewer": { "repositories": {
                "totalCount": total,
                "pageInfo": { "hasNextPage": next, "endCursor": cursor },
                "nodes": [repo(name, false, false)]
            } } }))
        };

        let server = FakeGitHub::start(vec![
            page("owner/one", true, "cursor-1", 2),
            page("owner/two", false, "cursor-2", 2),
        ])
        .expect("server");

        let list = list(&client(&server)).expect("a list");

        assert_eq!(list.repos.len(), 2);
        assert!(list.complete, "two fetched of two reported");
        assert_eq!(server.requests(), 2);
    }

    #[test]
    fn a_list_that_exceeds_the_page_guard_is_incomplete() {
        let server = FakeGitHub::start(vec![Reply::Data(json!({ "viewer": { "repositories": {
            "totalCount": 9_999,
            "pageInfo": { "hasNextPage": true, "endCursor": "always-more" },
            "nodes": [repo("owner/one", false, false)]
        } } }))])
        .expect("server");

        let list = list(&client(&server)).expect("a list");

        assert!(!list.complete);
        assert_eq!(server.requests(), PAGE_GUARD);
    }

    #[test]
    fn organisations_that_cannot_be_read_are_none() {
        let server = FakeGitHub::start(vec![Reply::Forbidden]).expect("server");

        let organizations = organizations(&client(&server)).expect("no error");

        assert_eq!(organizations, None);
    }

    #[test]
    fn organisations_are_paginated_and_sorted() {
        let server = FakeGitHub::start(vec![
            Reply::Data(json!({ "viewer": { "organizations": {
                "totalCount": 2,
                "pageInfo": { "hasNextPage": true, "endCursor": "more" },
                "nodes": [{ "login": "zeta" }]
            } } })),
            Reply::Data(json!({ "viewer": { "organizations": {
                "totalCount": 2,
                "pageInfo": { "hasNextPage": false, "endCursor": "end" },
                "nodes": [{ "login": "alpha" }]
            } } })),
        ])
        .expect("server");

        let organizations = organizations(&client(&server)).expect("organisations");

        assert_eq!(
            organizations,
            Some(vec!["alpha".to_string(), "zeta".to_string()])
        );
    }

    #[test]
    fn the_list_gains_repositories_the_breakdown_saw() {
        let server = FakeGitHub::start(vec![
            Reply::Data(json!({ "viewer": { "repositories": {
                "totalCount": 1,
                "pageInfo": { "hasNextPage": false, "endCursor": Value::Null },
                "nodes": [repo("owner/listed", false, false)]
            } } })),
            breakdown_reply(
                vec![entry(
                    repo("owner/unlisted", true, false),
                    vec![contribution("2027-01-03T10:00:00Z", 1)],
                    false,
                )],
                1,
                1,
                0,
            ),
        ])
        .expect("server");

        let client = client(&server);
        let mut list = list(&client).expect("a list");
        let breakdown =
            breakdown(&client, date(2027, 1, 1), date(2027, 1, 31)).expect("a breakdown");

        assert_eq!(list.repos.len(), 1);
        list.merge_contributions(&breakdown);

        assert_eq!(list.repos.len(), 2);
        assert_eq!(list.repos[0].repo.name_with_owner, "owner/listed");
        assert_eq!(list.repos[1].repo.name_with_owner, "owner/unlisted");
        assert!(list.repos[1].repo.is_private);
        assert_eq!(list.repos[1].owner, "owner");
        assert_eq!(list.repos[1].viewer_permission, None, "unknown, not READ");
        assert!(list.complete, "the API's own list was complete");
    }

    #[test]
    fn permissions_parse_only_what_github_returns() {
        assert_eq!(
            RepositoryPermission::from_api("ADMIN"),
            Some(RepositoryPermission::Admin)
        );
        assert_eq!(
            RepositoryPermission::from_api("READ"),
            Some(RepositoryPermission::Read)
        );
        assert_eq!(RepositoryPermission::from_api("OWNER"), None);
        assert_eq!(RepositoryPermission::from_api("read"), None);
        assert_eq!(RepositoryPermission::Read.as_str(), "READ");
    }

    #[test]
    fn the_day_of_a_contribution_follows_its_own_offset() {
        // D5: 23:30 at +05:00 is still the 25th, though it is the 25th in UTC
        // too; 20:00 at -08:00 is the 27th, though UTC has moved to the 28th.
        let server = FakeGitHub::start(vec![breakdown_reply(
            vec![entry(
                repo("owner/one", false, false),
                vec![
                    contribution("2026-12-27T20:00:00-08:00", 1),
                    contribution("2026-12-25T23:30:00+05:00", 1),
                ],
                false,
            )],
            2,
            1,
            0,
        )])
        .expect("server");

        let breakdown = breakdown(&client(&server), date(2026, 12, 1), date(2026, 12, 31))
            .expect("a breakdown");

        assert_eq!(breakdown.commits_on(date(2026, 12, 27)), Some(1));
        assert_eq!(breakdown.commits_on(date(2026, 12, 25)), Some(1));
        assert_eq!(breakdown.commits_on(date(2026, 12, 28)), Some(0));
    }
}
