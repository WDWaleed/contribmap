//! `github verify`: measure the API facts the plan depends on (D21, M1.2).
//!
//! The battery is fixed and read-only. It prints what the API was asked and
//! whether it answered — pass, fail, or unexpected — plus four separate verdicts
//! and one overall one. It never prints a repository name, and it prints private
//! activity only as a count, because the point is to learn what the token can
//! see, not to leak what it saw.
//!
//! Nothing here decides anything on its own: the report is the user's to read,
//! and the limits it measures are copied into `docs/decisions.md` by hand.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use chrono::{Duration as Span, NaiveDate};
use serde_json::{json, Value};

use crate::github::auth::TokenKind;
use crate::github::client::Client;
use crate::github::{GithubError, Viewer};

const IDENTITY: &str = r#"query VerifyIdentity {
  viewer { login id organizations(first: 1) { totalCount } }
  rateLimit { limit cost remaining resetAt }
}"#;

const CALENDAR: &str = r#"query VerifyCalendar($from: DateTime!, $to: DateTime!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      totalCommitContributions
      totalRepositoriesWithContributedCommits
      restrictedContributionsCount
      contributionCalendar {
        totalContributions
        weeks { contributionDays { date contributionCount contributionLevel color } }
      }
    }
  }
}"#;

const BREAKDOWN: &str = r#"query VerifyBreakdown($from: DateTime!, $to: DateTime!, $max: Int!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      commitContributionsByRepository(maxRepositories: $max) {
        repository {
          nameWithOwner
          isPrivate
          isFork
          viewerPermission
          defaultBranchRef { name }
          parent { nameWithOwner }
        }
        contributions(first: 1) { totalCount }
      }
    }
  }
}"#;

const REPOSITORIES: &str = r#"query VerifyRepositories($first: Int!) {
  viewer {
    repositories(first: $first, ownerAffiliations: OWNER, orderBy: { field: PUSHED_AT, direction: DESC }) {
      totalCount
      nodes { nameWithOwner isPrivate defaultBranchRef { name } viewerPermission }
    }
  }
}"#;

const ORGANIZATIONS: &str = r#"query VerifyOrganizations {
  viewer { organizations(first: 1) { totalCount nodes { login viewerIsAMember } } }
}"#;

const ISSUE_PR: &str = r#"query VerifyIssuePr($from: DateTime!, $to: DateTime!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      issueContributionsByRepository(maxRepositories: 1) {
        repository { nameWithOwner }
        contributions(first: 1) { totalCount }
      }
      pullRequestContributionsByRepository(maxRepositories: 1) {
        repository { nameWithOwner }
        contributions(first: 1) { totalCount }
      }
    }
  }
}"#;

const OCCURRED: &str = r#"query VerifyOccurred($from: DateTime!, $to: DateTime!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      commitContributionsByRepository(maxRepositories: 1) {
        contributions(first: 5) {
          totalCount
          nodes { occurredAt commitCount isRestricted }
        }
      }
    }
  }
}"#;

/// The two types the relationship probe does not cover, plus the four totals
/// M7.2 cross-checks against (M7.2).
const TYPES_TOTALS: &str = r#"query VerifyTypes($from: DateTime!, $to: DateTime!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      totalIssueContributions
      totalPullRequestContributions
      totalPullRequestReviewContributions
      totalRepositoryContributions
      pullRequestReviewContributionsByRepository(maxRepositories: 1) {
        repository { nameWithOwner }
        contributions(first: 1) { totalCount }
      }
      repositoryContributions(first: 1) { totalCount }
    }
  }
}"#;

/// Whether each type's nodes carry the title and url M7.3 puts in the drawer.
///
/// The unions are named from GitHub's schema; a wrong name fails the whole
/// document, which is why this is probed separately from the totals above —
/// one failure must not hide the other answer.
const TYPE_NODES: &str = r#"query VerifyTypeNodes($from: DateTime!, $to: DateTime!) {
  viewer {
    contributionsCollection(from: $from, to: $to) {
      issueContributionsByRepository(maxRepositories: 1) {
        contributions(first: 1) {
          nodes { occurredAt ... on CreatedIssueContribution { issue { title url } } }
        }
      }
      pullRequestContributionsByRepository(maxRepositories: 1) {
        contributions(first: 1) {
          nodes { occurredAt ... on CreatedPullRequestContribution { pullRequest { title url } } }
        }
      }
      pullRequestReviewContributionsByRepository(maxRepositories: 1) {
        contributions(first: 1) {
          nodes { occurredAt ... on CreatedPullRequestReviewContribution { pullRequest { title url } } }
        }
      }
      repositoryContributions(first: 1) {
        nodes { occurredAt ... on CreatedRepositoryContribution { repository { nameWithOwner url } } }
      }
    }
  }
}"#;

/// Every contribution field `ContributionsCollection` actually has, and every
/// member of the `Contribution` union.
///
/// M7.2 asks whether forks and discussions are retrievable. Rather than guess
/// a field name and call a rejected query "not retrievable", the schema is
/// asked directly, so the answer in
/// `docs/site/src/under-the-hood/github-verification.md` is what GitHub says
/// rather than what this version assumed — and the union members are the
/// fragment conditions a per-type query is allowed to name.
const COLLECTION_FIELDS: &str = r#"query VerifySchema {
  collection: __type(name: "ContributionsCollection") { fields { name } }
  contribution: __type(name: "Contribution") { possibleTypes { name } }
}"#;

const REPOSITORY_FIELDS: &str = r#"query VerifyRepositoryFields {
  __type(name: "Repository") { fields { name } }
}"#;

/// The spans probed for the largest accepted `from`–`to` range.
const SPANS: [(i64, &str); 4] = [
    (365, "365 days"),
    (366, "366 days"),
    (400, "400 days"),
    (730, "2 years"),
];

/// How a probe ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The API did what the plan assumes.
    Pass,
    /// The API refused, or answered in a way the plan does not allow for.
    Fail,
    /// The API answered, but not as documented.
    Unexpected,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fail => "fail",
            Outcome::Unexpected => "unexpected",
        }
    }
}

/// One question and its answer.
#[derive(Debug, Clone)]
pub struct Probe {
    /// What was asked.
    pub name: &'static str,
    /// How it ended.
    pub outcome: Outcome,
    /// What was observed, in words and counts.
    pub detail: String,
}

/// A verdict's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Yes.
    Yes,
    /// Partly: something is readable, something is not.
    Partial,
    /// No.
    No,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Yes => "yes",
            State::Partial => "partial",
            State::No => "no",
        }
    }
}

/// A verdict and why.
#[derive(Debug, Clone)]
pub struct Verdict {
    /// The state.
    pub state: State,
    /// The reasons, in the order they were established.
    pub reasons: Vec<String>,
}

impl Verdict {
    fn new(state: State, reason: impl Into<String>) -> Self {
        Self {
            state,
            reasons: vec![reason.into()],
        }
    }

    fn and(mut self, reason: impl Into<String>) -> Self {
        self.reasons.push(reason.into());
        self
    }
}

/// What one `--probe-day` found.
#[derive(Debug, Clone)]
pub struct DayProbe {
    /// The day asked about.
    pub date: NaiveDate,
    /// The calendar's count for that day, if the window answered.
    pub count: Option<u64>,
    /// `occurredAt` values and their commit counts, inside the window.
    pub occurrences: Vec<(String, u64)>,
    /// Anything that went wrong.
    pub error: Option<String>,
}

/// The whole report.
#[derive(Debug, Clone)]
pub struct Report {
    /// Who the token belongs to.
    pub viewer: Viewer,
    /// The token's kind, from its prefix.
    pub kind: TokenKind,
    /// The scopes header, when GitHub sent one.
    pub scopes: Option<String>,
    /// The day the report was produced.
    pub ran_on: NaiveDate,
    /// Every probe, in the order it ran.
    pub probes: Vec<Probe>,
    /// The verdicts.
    pub calendar: Verdict,
    /// Private contributions and repositories.
    pub private_visibility: Verdict,
    /// Whether the per-repository breakdown explains the totals.
    pub attribution: Verdict,
    /// Whether relationship evidence is readable.
    pub relationship: Verdict,
    /// The overall answer.
    pub token_sufficient: Verdict,
    /// The `--probe-day` findings.
    pub days: Vec<DayProbe>,
}

impl Report {
    /// The report as Markdown.
    #[must_use]
    pub fn markdown(&self) -> String {
        let mut out = String::new();

        out.push_str("# GitHub API verification\n\n");
        let _ = writeln!(
            out,
            "Run on {}. Read-only probes; no repository names and no private \
             activity counts are reproduced here.\n",
            self.ran_on
        );

        out.push_str("## Token\n\n| Field | Value |\n|---|---|\n");
        let _ = writeln!(out, "| Viewer | `{}` |", cell(&self.viewer.login));
        let _ = writeln!(out, "| Token kind | {} |", self.kind.label());
        let _ = writeln!(
            out,
            "| `X-OAuth-Scopes` | {} |",
            self.scopes
                .as_deref()
                .map_or_else(|| "not sent".to_string(), cell)
        );

        out.push_str("\n## Probes\n\n| Probe | Outcome | Detail |\n|---|---|---|\n");
        for probe in &self.probes {
            let _ = writeln!(
                out,
                "| {} | **{}** | {} |",
                cell(probe.name),
                probe.outcome.as_str(),
                cell(&probe.detail)
            );
        }

        out.push_str("\n## Verdict\n\n");
        for (question, verdict) in [
            ("calendar access", &self.calendar),
            ("private contribution visibility", &self.private_visibility),
            ("repository attribution completeness", &self.attribution),
            ("repository relationship evidence", &self.relationship),
            ("token sufficient", &self.token_sufficient),
        ] {
            let _ = writeln!(out, "- **{question}: {}**", verdict.state.as_str());
            for reason in &verdict.reasons {
                let _ = writeln!(out, "  - {reason}");
            }
        }

        if !self.days.is_empty() {
            out.push_str("\n## Probe days\n");
            for day in &self.days {
                let _ = writeln!(out, "\n### {}\n", day.date);
                match &day.error {
                    Some(error) => {
                        let _ = writeln!(out, "- failed: {error}");
                    }
                    None => {
                        let _ = writeln!(
                            out,
                            "- calendar count: {}",
                            day.count
                                .map_or_else(|| "not returned".to_string(), |c| c.to_string())
                        );
                        if day.occurrences.is_empty() {
                            let _ = writeln!(out, "- no commit contributions with an `occurredAt`");
                        } else {
                            let listed: Vec<String> = day
                                .occurrences
                                .iter()
                                .map(|(at, count)| format!("`{at}` ({count})"))
                                .collect();
                            let _ = writeln!(out, "- `occurredAt` values: {}", listed.join(", "));
                        }
                    }
                }
            }
        }

        out.push('\n');
        out
    }
}

/// Escapes a Markdown table cell.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// Runs the battery.
///
/// The identity query is mandatory — without a viewer nothing else is worth
/// asking — and its error is returned. Every later probe records its own
/// failure and the battery continues.
///
/// # Errors
///
/// Any [`GithubError`] from the identity query.
pub fn run(
    client: &Client,
    kind: TokenKind,
    today: NaiveDate,
    probe_days: &[NaiveDate],
) -> Result<Report, GithubError> {
    let identity = client.graphql(IDENTITY, json!({}))?;
    let viewer = Viewer {
        login: identity.text(&["viewer"], "login")?,
        node_id: identity.text(&["viewer"], "id")?,
        organizations: None,
    };

    let mut battery = Battery {
        client,
        today,
        probes: Vec::new(),
        facts: Facts::default(),
    };

    battery.probe_identity(&identity, &viewer, kind);
    battery.probe_rate_limit(&identity);
    battery.probe_spans();
    battery.probe_future();
    battery.probe_breakdown();
    battery.probe_repositories();
    battery.probe_organizations();
    battery.probe_issue_and_pull_requests();
    battery.probe_per_type_detail();
    battery.probe_type_nodes();
    battery.probe_collection_fields();
    battery.probe_occurred_at();
    battery.probe_repository_fields();

    let days = battery.probe_days(probe_days);
    let facts = battery.facts;
    let (calendar, private_visibility, attribution, relationship, token_sufficient) =
        facts.verdicts();

    Ok(Report {
        viewer,
        kind,
        scopes: identity.scopes.clone(),
        ran_on: today,
        probes: battery.probes,
        calendar,
        private_visibility,
        attribution,
        relationship,
        token_sufficient,
        days,
    })
}

/// What the battery learned, in a form the verdicts can use.
#[derive(Debug, Default)]
struct Facts {
    calendar_ok: bool,
    levels: BTreeSet<String>,
    spans_accepted: Vec<(i64, &'static str)>,
    restricted: Option<u64>,
    aggregate_commits: Option<u64>,
    aggregate_repos: Option<u64>,
    enumerated_commits: Option<u64>,
    enumerated_repos: Option<u64>,
    breakdown_ok: bool,
    private_repos: usize,
    repositories_total: Option<u64>,
    repositories_fetched: u64,
    repositories_private: usize,
    viewer_permission: bool,
    orgs_readable: bool,
    org_membership: bool,
    issue_pr_readable: bool,
    occurred_readable: bool,
    /// The two types the relationship probe does not cover (M7.2).
    review_readable: bool,
    repository_creation_readable: bool,
    /// The four `total*Contributions` aggregates, when they came back.
    type_totals: Option<[u64; 4]>,
    /// Whether each type's nodes carry a title and a url (M7.3).
    type_nodes: Option<[bool; 4]>,
    /// Contribution fields the collection really has (forks, discussions).
    collection_fields: Vec<String>,
    pages_fields: Vec<String>,
}

impl Facts {
    #[allow(clippy::type_complexity)]
    fn verdicts(&self) -> (Verdict, Verdict, Verdict, Verdict, Verdict) {
        let calendar = if self.calendar_ok {
            Verdict::new(
                State::Yes,
                format!(
                    "the calendar answered for {}",
                    count(
                        self.spans_accepted.len() as u64,
                        "probed span",
                        "probed spans"
                    )
                ),
            )
        } else {
            Verdict::new(State::No, "the calendar could not be read at all")
        };

        let private_visibility = if self.restricted.is_some_and(|count| count > 0)
            || self.private_repos > 0
            || self.repositories_private > 0
        {
            Verdict::new(
                State::Yes,
                format!(
                    "{} in the breakdown and {} in the repository list; the restricted \
                     count is {}",
                    count(
                        self.private_repos as u64,
                        "private repository appears",
                        "private repositories appear"
                    ),
                    count(
                        self.repositories_private as u64,
                        "private repository appears",
                        "private repositories appear"
                    ),
                    self.restricted.map_or("absent".to_string(), |count| {
                        if count == 0 {
                            "zero".to_string()
                        } else {
                            "non-zero".to_string()
                        }
                    })
                ),
            )
        } else if self.restricted.is_some() {
            Verdict::new(
                State::Partial,
                "the restricted count is readable but zero and no private repository \
                 appeared, which is also what an account with no private activity \
                 looks like",
            )
        } else {
            Verdict::new(
                State::No,
                "neither `restrictedContributionsCount` nor a private repository was \
                 readable",
            )
        };

        let attribution = match (
            self.breakdown_ok,
            self.aggregate_commits,
            self.enumerated_commits,
            self.aggregate_repos,
            self.enumerated_repos,
        ) {
            (false, ..) => Verdict::new(State::No, "the breakdown could not be read"),
            (true, Some(aggregate), Some(enumerated), Some(repos), Some(enumerated_repos))
                if aggregate == enumerated && repos == enumerated_repos =>
            {
                let mut verdict = Verdict::new(
                    State::Yes,
                    format!(
                        "the breakdown adds up exactly: {} in {}",
                        count(enumerated, "commit", "commits"),
                        count(enumerated_repos, "repository", "repositories")
                    ),
                );
                if let Some(total) = self.repositories_total {
                    verdict = verdict.and(if self.repositories_fetched == total {
                        "the repository list fetched every entry it reported".to_string()
                    } else {
                        format!(
                            "the repository list fetched {} of the {} it reported",
                            self.repositories_fetched, total
                        )
                    });
                }
                verdict
            }
            (true, Some(aggregate), Some(enumerated), ..) => Verdict::new(
                State::Partial,
                format!(
                    "the breakdown explains {enumerated} of {aggregate} commits; the \
                     remainder is the not-itemised part of each day"
                ),
            ),
            _ => Verdict::new(
                State::No,
                "the aggregates were missing, so the breakdown cannot be checked",
            ),
        };

        let readable = [
            ("`viewerPermission`", self.viewer_permission),
            ("`viewer.organizations`", self.orgs_readable),
            ("`Organization.viewerIsAMember`", self.org_membership),
            (
                "issue and pull request contributions",
                self.issue_pr_readable,
            ),
        ];
        let found: Vec<&str> = readable
            .iter()
            .filter(|(_, ok)| *ok)
            .map(|(name, _)| *name)
            .collect();
        let relationship = match found.len() {
            4 => Verdict::new(State::Yes, "every relationship field is readable"),
            0 => Verdict::new(State::No, "no relationship field is readable"),
            _ => Verdict::new(
                State::Partial,
                format!(
                    "readable: {}; not readable: {}",
                    found.join(", "),
                    readable
                        .iter()
                        .filter(|(_, ok)| !*ok)
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
        };

        let token_sufficient = match (calendar.state, attribution.state) {
            (State::No, _) => Verdict::new(
                State::No,
                "the calendar is the one thing the tool cannot do without",
            ),
            (_, State::No) => Verdict::new(
                State::Partial,
                "the calendar works but the per-repository breakdown does not",
            ),
            (State::Yes, State::Yes) if private_visibility.state == State::Yes => {
                Verdict::new(State::Yes, "the calendar and the breakdown both work")
            }
            _ => Verdict::new(
                State::Partial,
                "the calendar works; see the lines above for what does not",
            ),
        };

        (
            calendar,
            private_visibility,
            attribution,
            relationship,
            token_sufficient,
        )
    }
}

struct Battery<'a> {
    client: &'a Client,
    today: NaiveDate,
    probes: Vec<Probe>,
    facts: Facts,
}

impl Battery<'_> {
    fn record(&mut self, name: &'static str, outcome: Outcome, detail: impl Into<String>) {
        self.probes.push(Probe {
            name,
            outcome,
            detail: detail.into(),
        });
    }

    fn window(&self, days_back: i64) -> (NaiveDate, NaiveDate) {
        (self.today - Span::days(days_back), self.today)
    }

    fn calendar(&self, from: NaiveDate, to: NaiveDate) -> Result<Value, GithubError> {
        let response = self
            .client
            .graphql(CALENDAR, json!({ "from": stamp(from), "to": stamp(to) }))?;
        Ok(response.data)
    }

    fn probe_identity(
        &mut self,
        identity: &crate::github::Response,
        viewer: &Viewer,
        kind: TokenKind,
    ) {
        self.record(
            "viewer",
            Outcome::Pass,
            format!("the token belongs to `{}`", viewer.login),
        );

        let organizations = identity
            .data
            .get("viewer")
            .and_then(|viewer| viewer.get("organizations"))
            .and_then(|orgs| orgs.get("totalCount"))
            .and_then(Value::as_u64);
        self.facts.orgs_readable = organizations.is_some();
        self.record(
            "organisations",
            if organizations.is_some() {
                Outcome::Pass
            } else {
                Outcome::Fail
            },
            match organizations {
                Some(total) => format!("`viewer.organizations` is readable ({total} total)"),
                None => "`viewer.organizations` was not returned".to_string(),
            },
        );

        let scopes = identity.scopes.as_deref();
        match kind {
            TokenKind::FineGrained => self.record(
                "token kind",
                Outcome::Pass,
                match scopes {
                    Some(scopes) => format!(
                        "fine-grained; GitHub also sent `X-OAuth-Scopes: {scopes}`, which is unexpected for this kind"
                    ),
                    None => "fine-grained; no `X-OAuth-Scopes` header, as expected".to_string(),
                },
            ),
            TokenKind::Classic => {
                let missing: Vec<&str> = ["repo", "read:user"]
                    .into_iter()
                    .filter(|needed| !scopes.is_some_and(|text| text.contains(needed)))
                    .collect();
                self.record(
                    "token kind",
                    if missing.is_empty() {
                        Outcome::Pass
                    } else {
                        Outcome::Fail
                    },
                    match scopes {
                        Some(scopes) if missing.is_empty() => {
                            format!("classic, scopes `{scopes}`")
                        }
                        Some(scopes) => format!("classic, scopes `{scopes}`, missing {}", missing.join(", ")),
                        None => "classic, and no `X-OAuth-Scopes` header was sent, so the scopes cannot be checked".to_string(),
                    },
                );
            }
            TokenKind::Unknown => self.record(
                "token kind",
                Outcome::Unexpected,
                "the token's prefix names no kind; it may be an OAuth token from `gh`",
            ),
        }
    }

    fn probe_rate_limit(&mut self, identity: &crate::github::Response) {
        let limit = identity.data.get("rateLimit");
        let number = |field: &str| {
            limit
                .and_then(|value| value.get(field))
                .and_then(Value::as_u64)
        };
        match (number("remaining"), number("limit"), number("cost")) {
            (Some(remaining), Some(total), cost) => self.record(
                "rate limit",
                Outcome::Pass,
                format!(
                    "{remaining} of {total} remaining, this query cost {}",
                    cost.map_or_else(|| "unknown".to_string(), |cost| cost.to_string())
                ),
            ),
            _ => self.record(
                "rate limit",
                Outcome::Unexpected,
                "`rateLimit` did not return `remaining` and `limit`",
            ),
        }
    }

    fn probe_spans(&mut self) {
        let mut accepted = Vec::new();
        let mut notes = Vec::new();

        for (days, label) in SPANS {
            let (from, to) = self.window(days);
            match self.calendar(from, to) {
                Ok(data) => {
                    let totals = data
                        .get("viewer")
                        .and_then(|viewer| viewer.get("contributionsCollection"));
                    match totals {
                        Some(collection) => {
                            accepted.push((days, label));
                            self.facts.calendar_ok = true;
                            self.collect_levels(collection);
                            if days == 365 {
                                self.facts.aggregate_commits =
                                    number(collection, "totalCommitContributions");
                                self.facts.aggregate_repos =
                                    number(collection, "totalRepositoriesWithContributedCommits");
                                self.facts.restricted =
                                    number(collection, "restrictedContributionsCount");
                            }
                            notes.push(format!("{label}: accepted"));
                        }
                        None => notes.push(format!("{label}: answered without a collection")),
                    }
                }
                Err(error) => notes.push(format!("{label}: {error}")),
            }
        }

        self.facts.spans_accepted = accepted.clone();
        let outcome = if accepted.iter().any(|(days, _)| *days == 365) {
            Outcome::Pass
        } else {
            Outcome::Fail
        };
        let largest = accepted
            .last()
            .map_or("none".to_string(), |(_, label)| (*label).to_string());
        self.record(
            "calendar spans",
            outcome,
            format!("largest accepted: {largest}. {}", notes.join("; ")),
        );

        self.record(
            "contribution levels",
            if self.facts.levels.is_empty() {
                Outcome::Fail
            } else {
                Outcome::Pass
            },
            if self.facts.levels.is_empty() {
                "no `contributionLevel` value was returned".to_string()
            } else {
                format!(
                    "values seen: {}",
                    self.facts
                        .levels
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            },
        );
    }

    fn collect_levels(&mut self, collection: &Value) {
        let days = collection
            .get("contributionCalendar")
            .and_then(|calendar| calendar.get("weeks"))
            .and_then(Value::as_array);
        if let Some(weeks) = days {
            for week in weeks {
                let Some(week_days) = week.get("contributionDays").and_then(Value::as_array) else {
                    continue;
                };
                for day in week_days {
                    if let Some(level) = day.get("contributionLevel").and_then(Value::as_str) {
                        self.facts.levels.insert(level.to_string());
                    }
                }
            }
        }
    }

    fn probe_future(&mut self) {
        let (from, to) = (self.today - Span::days(30), self.today + Span::days(30));
        match self.calendar(from, to) {
            Ok(data) => {
                let days = data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("contributionsCollection"))
                    .and_then(|collection| collection.get("contributionCalendar"))
                    .and_then(|calendar| calendar.get("weeks"))
                    .and_then(Value::as_array);

                let beyond = days.map_or(0, |weeks| {
                    weeks
                        .iter()
                        .filter_map(|week| week.get("contributionDays").and_then(Value::as_array))
                        .flatten()
                        .filter(|day| {
                            day.get("date")
                                .and_then(Value::as_str)
                                .and_then(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
                                .is_some_and(|date| date > self.today)
                        })
                        .count()
                });

                self.record(
                    "future `to`",
                    Outcome::Pass,
                    format!("a `to` 30 days ahead was accepted and {beyond} future days came back"),
                );
            }
            Err(error) => self.record(
                "future `to`",
                Outcome::Unexpected,
                format!("a `to` 30 days ahead was refused: {error}"),
            ),
        }
    }

    fn probe_breakdown(&mut self) {
        let (from, to) = self.window(365);
        let mut notes = Vec::new();
        let mut ok = true;

        for max in [25_u64, 100] {
            let response = self.client.graphql(
                BREAKDOWN,
                json!({ "from": stamp(from), "to": stamp(to), "max": max }),
            );
            match response {
                Ok(response) => {
                    let Some(entries) = response
                        .data
                        .get("viewer")
                        .and_then(|viewer| viewer.get("contributionsCollection"))
                        .and_then(|collection| collection.get("commitContributionsByRepository"))
                        .and_then(Value::as_array)
                    else {
                        ok = false;
                        notes.push(format!("maxRepositories {max}: no array returned"));
                        continue;
                    };
                    notes.push(format!(
                        "maxRepositories {max}: accepted, {}",
                        count(entries.len() as u64, "entry", "entries")
                    ));
                    if max == 25 {
                        self.read_breakdown(entries);
                    }
                }
                Err(error) => {
                    ok = false;
                    notes.push(format!("maxRepositories {max}: {error}"));
                }
            }
        }

        self.facts.breakdown_ok = ok;
        self.record(
            "`maxRepositories`",
            if ok { Outcome::Pass } else { Outcome::Fail },
            notes.join("; "),
        );
    }

    fn read_breakdown(&mut self, entries: &[Value]) {
        let mut commits = 0_u64;
        let mut repositories = 0_u64;
        let mut private = 0_usize;
        let mut permission = false;
        let mut fork_and_parent = false;

        for entry in entries {
            let Some(repository) = entry.get("repository") else {
                continue;
            };
            repositories += 1;
            if repository.get("isPrivate").and_then(Value::as_bool) == Some(true) {
                private += 1;
            }
            if repository
                .get("viewerPermission")
                .and_then(Value::as_str)
                .is_some()
            {
                permission = true;
            }
            if repository.get("isFork").and_then(Value::as_bool).is_some()
                && repository.get("parent").is_some()
            {
                fork_and_parent = true;
            }
            commits += entry
                .get("contributions")
                .and_then(|contributions| contributions.get("totalCount"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
        }

        self.facts.enumerated_commits = Some(commits);
        self.facts.enumerated_repos = Some(repositories);
        self.facts.private_repos = private;
        self.facts.viewer_permission = permission;

        self.record(
            "breakdown",
            Outcome::Pass,
            format!(
                "{}, {}",
                count(repositories, "repository", "repositories"),
                count(commits, "commit contribution", "commit contributions")
            ),
        );
        self.record(
            "`contributions` connection",
            if entries.is_empty() || commits > 0 {
                Outcome::Pass
            } else {
                Outcome::Unexpected
            },
            "`contributions(first: 1) { totalCount }` is readable",
        );
        self.record(
            "fork and parent",
            if entries.is_empty() || fork_and_parent {
                Outcome::Pass
            } else {
                Outcome::Unexpected
            },
            "`isFork` and `parent` are readable",
        );
    }

    fn probe_repositories(&mut self) {
        match self.client.graphql(REPOSITORIES, json!({ "first": 100 })) {
            Ok(response) => {
                let Some(repositories) = response
                    .data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("repositories"))
                else {
                    self.record(
                        "repository list",
                        Outcome::Fail,
                        "`viewer.repositories` was not returned",
                    );
                    return;
                };
                let total = repositories.get("totalCount").and_then(Value::as_u64);
                let nodes = repositories
                    .get("nodes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let private = nodes
                    .iter()
                    .filter(|node| node.get("isPrivate").and_then(Value::as_bool) == Some(true))
                    .count();
                self.facts.repositories_total = total;
                self.facts.repositories_fetched = nodes.len() as u64;
                self.facts.repositories_private = private;
                self.record(
                    "repository list",
                    Outcome::Pass,
                    format!(
                        "{} returned of {}, {private} private",
                        count(nodes.len() as u64, "entry", "entries"),
                        total.map_or_else(
                            || "an unknown total".to_string(),
                            |total| total.to_string()
                        )
                    ),
                );
            }
            Err(error) => self.record("repository list", Outcome::Fail, error.to_string()),
        }
    }

    fn probe_organizations(&mut self) {
        match self.client.graphql(ORGANIZATIONS, json!({})) {
            Ok(response) => {
                let orgs = response
                    .data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("organizations"));
                let total = orgs
                    .and_then(|orgs| orgs.get("totalCount"))
                    .and_then(Value::as_u64);
                let membership = orgs
                    .and_then(|orgs| orgs.get("nodes"))
                    .and_then(Value::as_array)
                    .is_some_and(|nodes| {
                        nodes
                            .iter()
                            .all(|node| node.get("viewerIsAMember").is_some())
                    });
                self.facts.org_membership = membership;
                self.record(
                    "`viewerIsAMember`",
                    if membership {
                        Outcome::Pass
                    } else {
                        Outcome::Fail
                    },
                    match total {
                        Some(total) => format!(
                            "readable; the viewer belongs to {}",
                            count(total, "organisation", "organisations")
                        ),
                        None => "not returned".to_string(),
                    },
                );
            }
            Err(error) => self.record("`viewerIsAMember`", Outcome::Fail, error.to_string()),
        }
    }

    fn probe_issue_and_pull_requests(&mut self) {
        let (from, to) = self.window(365);
        match self
            .client
            .graphql(ISSUE_PR, json!({ "from": stamp(from), "to": stamp(to) }))
        {
            Ok(response) => {
                let collection = response
                    .data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("contributionsCollection"));
                let readable = collection.is_some_and(|collection| {
                    collection.get("issueContributionsByRepository").is_some()
                        && collection
                            .get("pullRequestContributionsByRepository")
                            .is_some()
                });
                self.facts.issue_pr_readable = readable;
                self.record(
                    "issue and pull request contributions",
                    if readable { Outcome::Pass } else { Outcome::Fail },
                    if readable {
                        "`issueContributionsByRepository` and `pullRequestContributionsByRepository` are readable"
                    } else {
                        "one of the two connections was not returned"
                    },
                );
            }
            Err(error) => self.record(
                "issue and pull request contributions",
                Outcome::Fail,
                error.to_string(),
            ),
        }
    }

    /// Whether reviews and repository creation are readable, and whether the
    /// four per-type totals come back (M7.2).
    fn probe_per_type_detail(&mut self) {
        let (from, to) = self.window(365);
        match self.client.graphql(
            TYPES_TOTALS,
            json!({ "from": stamp(from), "to": stamp(to) }),
        ) {
            Ok(response) => {
                let collection = response
                    .data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("contributionsCollection"));
                let review = collection
                    .and_then(|collection| {
                        collection.get("pullRequestReviewContributionsByRepository")
                    })
                    .is_some();
                let creation = collection
                    .and_then(|collection| collection.get("repositoryContributions"))
                    .is_some();
                self.facts.review_readable = review;
                self.facts.repository_creation_readable = creation;
                self.record(
                    "review and repository-creation contributions",
                    if review && creation {
                        Outcome::Pass
                    } else {
                        Outcome::Fail
                    },
                    format!(
                        "`pullRequestReviewContributionsByRepository`: {}; \
                         `repositoryContributions`: {}",
                        if review { "readable" } else { "not readable" },
                        if creation { "readable" } else { "not readable" }
                    ),
                );

                let totals = collection.map(|collection| {
                    [
                        "totalIssueContributions",
                        "totalPullRequestContributions",
                        "totalPullRequestReviewContributions",
                        "totalRepositoryContributions",
                    ]
                    .map(|field| collection.get(field).and_then(Value::as_u64))
                });
                let present: Option<[u64; 4]> = totals.and_then(|fields| {
                    let mut out = [0_u64; 4];
                    for (slot, field) in out.iter_mut().zip(fields) {
                        *slot = field?;
                    }
                    Some(out)
                });
                self.facts.type_totals = present;
                self.record(
                    "per-type totals",
                    if present.is_some() {
                        Outcome::Pass
                    } else {
                        Outcome::Fail
                    },
                    match present {
                        Some([issues, pulls, reviews, created]) => format!(
                            "issues {issues}, pull requests {pulls}, reviews {reviews}, \
                             repositories created {created}"
                        ),
                        None => {
                            "one or more `total*Contributions` fields was absent or not a number"
                                .to_string()
                        }
                    },
                );
            }
            Err(error) => {
                self.record(
                    "review and repository-creation contributions",
                    Outcome::Fail,
                    error.to_string(),
                );
                self.record("per-type totals", Outcome::Fail, error.to_string());
            }
        }
    }

    /// Whether each type's nodes carry a title and a url, which is what M7.3
    /// needs to put a name against an itemised contribution.
    fn probe_type_nodes(&mut self) {
        let (from, to) = self.window(365);
        match self
            .client
            .graphql(TYPE_NODES, json!({ "from": stamp(from), "to": stamp(to) }))
        {
            Ok(response) => {
                let collection = response
                    .data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("contributionsCollection"));
                let fields = [
                    "issueContributionsByRepository",
                    "pullRequestContributionsByRepository",
                    "pullRequestReviewContributionsByRepository",
                    // Repository creation has no `ByRepository` connection: a
                    // created repository is its own repository, so the bare
                    // connection is the only shape GitHub offers.
                    "repositoryContributions",
                ];
                let mut titles = [false; 4];
                for (slot, field) in titles.iter_mut().zip(fields) {
                    *slot = collection
                        .and_then(|collection| collection.get(field))
                        .and_then(|connection| {
                            connection
                                .get("contributions")
                                .and_then(|contributions| contributions.get("nodes"))
                                .or_else(|| connection.get("nodes"))
                        })
                        .and_then(Value::as_array)
                        .and_then(|nodes| nodes.first())
                        .is_some_and(|node| node.get("occurredAt").is_some());
                }
                self.facts.type_nodes = Some(titles);
                let found = titles.iter().filter(|found| **found).count();
                // A document that parsed at all proves every fragment condition
                // and every selection inside it is valid: GraphQL rejects the
                // whole query otherwise. What `found` adds is only how many
                // types had a node to look at, which is a fact about the
                // account, not about the schema.
                self.record(
                    "per-type node fields",
                    Outcome::Pass,
                    format!(
                        "all four fragment selections were accepted; {found} of 4 had a node \
                         to inspect (the others are empty for this account)"
                    ),
                );
            }
            Err(error) => self.record("per-type node fields", Outcome::Fail, error.to_string()),
        }
    }

    /// Which contribution fields the collection actually has, so forks and
    /// discussions are reported from the schema rather than assumed.
    fn probe_collection_fields(&mut self) {
        match self.client.graphql(COLLECTION_FIELDS, json!({})) {
            Ok(response) => {
                let mut found: Vec<String> = response
                    .data
                    .get("collection")
                    .and_then(|kind| kind.get("fields"))
                    .and_then(Value::as_array)
                    .map(|fields| {
                        fields
                            .iter()
                            .filter_map(|field| field.get("name").and_then(Value::as_str))
                            .filter(|name| {
                                name.contains("Contributions") && !name.starts_with("total")
                            })
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                found.sort();

                let mut unions: Vec<String> = response
                    .data
                    .get("contribution")
                    .and_then(|kind| kind.get("possibleTypes"))
                    .and_then(Value::as_array)
                    .map(|types| {
                        types
                            .iter()
                            .filter_map(|kind| kind.get("name").and_then(Value::as_str))
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                unions.sort();

                let forks = found.iter().any(|name| name.contains("Fork"));
                let discussions = found.iter().any(|name| name.contains("Discussion"));
                self.facts.collection_fields = found.clone();
                self.record(
                    "fork and discussion contributions",
                    Outcome::Pass,
                    format!(
                        "fork contributions: {}; discussion contributions: {}",
                        if forks {
                            "retrievable"
                        } else {
                            "not retrievable"
                        },
                        if discussions {
                            "retrievable"
                        } else {
                            "not retrievable"
                        }
                    ),
                );
                // The names themselves, because M7.2 has to write a query
                // against them and guessing one costs a rejected request.
                self.record("contribution field names", Outcome::Pass, found.join(", "));
                self.record(
                    "contribution union members",
                    Outcome::Pass,
                    unions.join(", "),
                );
            }
            Err(error) => self.record(
                "fork and discussion contributions",
                Outcome::Fail,
                error.to_string(),
            ),
        }
    }

    fn probe_occurred_at(&mut self) {
        let (from, to) = self.window(365);
        match self
            .client
            .graphql(OCCURRED, json!({ "from": stamp(from), "to": stamp(to) }))
        {
            Ok(response) => {
                let nodes: Vec<&Value> = response
                    .data
                    .get("viewer")
                    .and_then(|viewer| viewer.get("contributionsCollection"))
                    .and_then(|collection| collection.get("commitContributionsByRepository"))
                    .and_then(Value::as_array)
                    .map(|entries| {
                        entries
                            .iter()
                            .filter_map(|entry| entry.get("contributions"))
                            .filter_map(|contributions| contributions.get("nodes"))
                            .filter_map(Value::as_array)
                            .flatten()
                            .collect()
                    })
                    .unwrap_or_default();

                let timestamped = nodes.iter().any(|node| {
                    node.get("occurredAt")
                        .and_then(Value::as_str)
                        .is_some_and(|text| text.contains('T'))
                });
                let counted = nodes
                    .iter()
                    .all(|node| node.get("commitCount").and_then(Value::as_u64).is_some());
                let restricted = nodes.iter().any(|node| node.get("isRestricted").is_some());

                self.facts.occurred_readable = timestamped && counted;
                self.record(
                    "`occurredAt` and `commitCount`",
                    if self.facts.occurred_readable {
                        Outcome::Pass
                    } else {
                        Outcome::Unexpected
                    },
                    format!(
                        "{} sampled; `occurredAt` is a timestamp: {timestamped}; \
                         `commitCount` is a number: {counted}; `isRestricted` present: {restricted}",
                        count(nodes.len() as u64, "contribution", "contributions")
                    ),
                );
            }
            Err(error) => self.record(
                "`occurredAt` and `commitCount`",
                Outcome::Fail,
                error.to_string(),
            ),
        }
    }

    fn probe_repository_fields(&mut self) {
        match self.client.graphql(REPOSITORY_FIELDS, json!({})) {
            Ok(response) => {
                let fields: Vec<String> = response
                    .data
                    .get("__type")
                    .and_then(|kind| kind.get("fields"))
                    .and_then(Value::as_array)
                    .map(|fields| {
                        fields
                            .iter()
                            .filter_map(|field| field.get("name").and_then(Value::as_str))
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();

                let pages: Vec<String> = fields
                    .iter()
                    .filter(|name| name.to_lowercase().contains("pages"))
                    .cloned()
                    .collect();
                self.facts.pages_fields = pages.clone();
                self.record(
                    "GitHub Pages field",
                    if pages.is_empty() {
                        Outcome::Unexpected
                    } else {
                        Outcome::Pass
                    },
                    if pages.is_empty() {
                        "no Pages field appears on `Repository`, so `gh-pages` commits stay uncertain (D4)".to_string()
                    } else {
                        format!("fields seen: {}", pages.join(", "))
                    },
                );
            }
            Err(error) => self.record("GitHub Pages field", Outcome::Fail, error.to_string()),
        }
    }

    fn probe_days(&mut self, days: &[NaiveDate]) -> Vec<DayProbe> {
        let mut found = Vec::new();

        for date in days {
            let (from, to) = (*date - Span::days(1), *date + Span::days(1));
            let date_text = date.format("%Y-%m-%d").to_string();
            let mut probe = DayProbe {
                date: *date,
                count: None,
                occurrences: Vec::new(),
                error: None,
            };

            match self.calendar(from, to) {
                Ok(data) => {
                    probe.count = data
                        .get("viewer")
                        .and_then(|viewer| viewer.get("contributionsCollection"))
                        .and_then(|collection| collection.get("contributionCalendar"))
                        .and_then(|calendar| calendar.get("weeks"))
                        .and_then(Value::as_array)
                        .map(|weeks| {
                            weeks
                                .iter()
                                .filter_map(|week| {
                                    week.get("contributionDays").and_then(Value::as_array)
                                })
                                .flatten()
                                .find(|day| {
                                    day.get("date").and_then(Value::as_str)
                                        == Some(date_text.as_str())
                                })
                                .and_then(|day| day.get("contributionCount"))
                                .and_then(Value::as_u64)
                                .unwrap_or(0)
                        });
                }
                Err(error) => probe.error = Some(error.to_string()),
            }

            if probe.error.is_none() {
                match self
                    .client
                    .graphql(OCCURRED, json!({ "from": stamp(from), "to": stamp(to) }))
                {
                    Ok(response) => {
                        let nodes = response
                            .data
                            .get("viewer")
                            .and_then(|viewer| viewer.get("contributionsCollection"))
                            .and_then(|collection| {
                                collection.get("commitContributionsByRepository")
                            })
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        for entry in nodes {
                            let Some(list) = entry
                                .get("contributions")
                                .and_then(|contributions| contributions.get("nodes"))
                                .and_then(Value::as_array)
                            else {
                                continue;
                            };
                            for node in list {
                                let at = node
                                    .get("occurredAt")
                                    .and_then(Value::as_str)
                                    .unwrap_or("(no timestamp)")
                                    .to_string();
                                let count =
                                    node.get("commitCount").and_then(Value::as_u64).unwrap_or(0);
                                probe.occurrences.push((at, count));
                            }
                        }
                        probe.occurrences.sort();
                    }
                    Err(error) => probe.error = Some(error.to_string()),
                }
            }

            found.push(probe);
        }

        found
    }
}

/// `1 repository`, `3 repositories`.
fn count(n: u64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// A `u64` field of an object, if it is there.
fn number(value: &Value, field: &str) -> Option<u64> {
    value.get(field).and_then(Value::as_u64)
}

/// A `DateTime` argument at midnight UTC.
fn stamp(date: NaiveDate) -> String {
    format!("{}T00:00:00Z", date.format("%Y-%m-%d"))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;

    use contribmap_testkit::fake_github::{FakeGitHub, Reply};
    use serde_json::json;

    use crate::github::Secret;

    const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";
    const DAY: &str = "2026-12-06";

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 7).expect("a date")
    }

    fn calendar(restricted: Option<u64>, repositories: u64) -> Value {
        let mut collection = json!({
            "totalCommitContributions": 100,
            "totalRepositoriesWithContributedCommits": repositories,
            "contributionCalendar": {
                "totalContributions": 120,
                "weeks": [{ "contributionDays": [
                    { "date": DAY, "contributionCount": 2, "contributionLevel": "FIRST_QUARTILE", "color": "#9be9a8" },
                    { "date": "2026-12-07", "contributionCount": 0, "contributionLevel": "NONE", "color": "#ebedf0" }
                ]}]
            }
        });
        if let Some(count) = restricted {
            collection["restrictedContributionsCount"] = json!(count);
        }
        json!({ "viewer": { "contributionsCollection": collection } })
    }

    fn breakdown(private: bool) -> Value {
        json!({ "viewer": { "contributionsCollection": { "commitContributionsByRepository": [
            {
                "repository": {
                    "nameWithOwner": "octocat/secret-thing",
                    "isPrivate": private,
                    "isFork": false,
                    "viewerPermission": "ADMIN",
                    "defaultBranchRef": { "name": "main" },
                    "parent": null
                },
                "contributions": { "totalCount": 60 }
            },
            {
                "repository": {
                    "nameWithOwner": "octocat/public-thing",
                    "isPrivate": false,
                    "isFork": true,
                    "viewerPermission": "WRITE",
                    "defaultBranchRef": { "name": "main" },
                    "parent": { "nameWithOwner": "upstream/public-thing" }
                },
                "contributions": { "totalCount": 40 }
            }
        ] } } })
    }

    fn routes(restricted: Option<u64>, private: bool) -> Vec<(&'static str, Reply)> {
        vec![
            (
                "VerifyIdentity",
                Reply::Data(json!({
                    "viewer": { "login": "octocat", "id": "MDQ6VXNlcjE=", "organizations": { "totalCount": 2 } },
                    "rateLimit": { "limit": 5000, "cost": 1, "remaining": 4999, "resetAt": "2026-12-07T09:00:00Z" }
                })),
            ),
            ("VerifyCalendar", Reply::Data(calendar(restricted, 2))),
            ("VerifyBreakdown", Reply::Data(breakdown(private))),
            (
                "VerifyRepositoryFields",
                Reply::Data(
                    json!({ "__type": { "fields": [{ "name": "nameWithOwner" }, { "name": "isPrivate" }] } }),
                ),
            ),
            (
                "VerifyRepositories",
                Reply::Data(
                    json!({ "viewer": { "repositories": { "totalCount": 1, "nodes": [
                    { "nameWithOwner": "octocat/secret-thing", "isPrivate": private, "defaultBranchRef": { "name": "main" }, "viewerPermission": "ADMIN" }
                ] } } }),
                ),
            ),
            (
                "VerifyOrganizations",
                Reply::Data(
                    json!({ "viewer": { "organizations": { "totalCount": 2, "nodes": [{ "login": "acme", "viewerIsAMember": true }] } } }),
                ),
            ),
            (
                "VerifyIssuePr",
                Reply::Data(json!({ "viewer": { "contributionsCollection": {
                    "issueContributionsByRepository": [],
                    "pullRequestContributionsByRepository": []
                } } })),
            ),
            (
                "VerifyOccurred",
                Reply::Data(
                    json!({ "viewer": { "contributionsCollection": { "commitContributionsByRepository": [
                    { "contributions": { "totalCount": 2, "nodes": [
                        { "occurredAt": "2026-12-06T10:00:00Z", "commitCount": 2, "isRestricted": false }
                    ] } }
                ] } } }),
                ),
            ),
        ]
    }

    fn run_against(routes: Vec<(&'static str, Reply)>, days: &[NaiveDate]) -> (FakeGitHub, Report) {
        let server = FakeGitHub::routed(routes, Reply::Forbidden).expect("server");
        let client = Client::at(server.url(), Secret::new(TOKEN), Duration::from_secs(5));
        let report = run(&client, TokenKind::FineGrained, today(), days).expect("a report");
        (server, report)
    }

    fn probe<'a>(report: &'a Report, name: &str) -> &'a Probe {
        report
            .probes
            .iter()
            .find(|probe| probe.name == name)
            .unwrap_or_else(|| panic!("no probe named {name}"))
    }

    #[test]
    fn a_healthy_token_answers_every_question() {
        let (_server, report) = run_against(routes(Some(4), true), &[]);

        assert_eq!(probe(&report, "viewer").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "rate limit").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "calendar spans").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "contribution levels").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "`maxRepositories`").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "breakdown").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "repository list").outcome, Outcome::Pass);
        assert_eq!(probe(&report, "`viewerIsAMember`").outcome, Outcome::Pass);
        assert_eq!(report.calendar.state, State::Yes);
        assert_eq!(report.private_visibility.state, State::Yes);
        assert_eq!(report.attribution.state, State::Yes);
        assert_eq!(report.relationship.state, State::Yes);
        assert_eq!(report.token_sufficient.state, State::Yes);
    }

    #[test]
    fn the_largest_span_is_the_largest_that_answered() {
        let (_server, report) = run_against(routes(Some(4), true), &[]);
        let spans = probe(&report, "calendar spans");

        assert!(
            spans.detail.contains("2 years: accepted"),
            "{}",
            spans.detail
        );
        assert!(
            spans.detail.contains("largest accepted: 2 years"),
            "{}",
            spans.detail
        );
    }

    #[test]
    fn a_zero_restricted_count_without_private_repositories_is_only_partial() {
        let (_server, report) = run_against(routes(Some(0), false), &[]);

        assert_eq!(report.private_visibility.state, State::Partial);
        assert_eq!(report.token_sufficient.state, State::Partial);
    }

    #[test]
    fn a_missing_restricted_count_is_reported_as_such() {
        let (_server, report) = run_against(routes(None, false), &[]);

        assert_eq!(report.private_visibility.state, State::No);
        assert!(report.private_visibility.reasons[0].contains("restrictedContributionsCount"));
    }

    #[test]
    fn a_failing_breakdown_does_not_stop_the_battery() {
        let mut routes = routes(Some(4), true);
        routes[2] = ("VerifyBreakdown", Reply::Forbidden);

        let (_server, report) = run_against(routes, &[]);

        assert_eq!(probe(&report, "`maxRepositories`").outcome, Outcome::Fail);
        assert_eq!(report.attribution.state, State::No);
        // The probes after the failure still ran.
        assert_eq!(probe(&report, "repository list").outcome, Outcome::Pass);
        assert_eq!(report.calendar.state, State::Yes);
        assert_eq!(report.token_sufficient.state, State::Partial);
    }

    #[test]
    fn the_report_names_no_repository() {
        let (_server, report) = run_against(routes(Some(4), true), &[]);
        let markdown = report.markdown();

        assert!(!markdown.contains("secret-thing"), "{markdown}");
        assert!(!markdown.contains("public-thing"), "{markdown}");
        assert!(!markdown.contains("octocat/"), "{markdown}");
        assert!(!markdown.contains(TOKEN), "{markdown}");
    }

    #[test]
    fn the_report_has_one_line_per_verdict() {
        let (_server, report) = run_against(routes(Some(4), true), &[]);
        let markdown = report.markdown();

        for question in [
            "calendar access",
            "private contribution visibility",
            "repository attribution completeness",
            "repository relationship evidence",
            "token sufficient",
        ] {
            assert!(
                markdown.contains(&format!("**{question}: ")),
                "missing {question} in {markdown}"
            );
        }
    }

    #[test]
    fn a_probe_day_reports_its_count_and_timestamps() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 6).expect("a date");
        let (_server, report) = run_against(routes(Some(4), true), &[day]);

        assert_eq!(report.days.len(), 1);
        let probe = &report.days[0];
        assert_eq!(probe.count, Some(2), "{probe:?}");
        assert_eq!(
            probe.occurrences,
            vec![("2026-12-06T10:00:00Z".to_string(), 2)]
        );

        let markdown = report.markdown();
        assert!(markdown.contains("### 2026-12-06"), "{markdown}");
        assert!(markdown.contains("calendar count: 2"), "{markdown}");
    }

    #[test]
    fn a_bad_token_stops_the_run() {
        let server = FakeGitHub::routed(
            vec![("VerifyIdentity", Reply::Unauthorized)],
            Reply::Forbidden,
        )
        .expect("server");
        let client = Client::at(server.url(), Secret::new(TOKEN), Duration::from_secs(5));

        let error = run(&client, TokenKind::FineGrained, today(), &[]).expect_err("a rejection");

        assert!(matches!(error, GithubError::Unauthorized), "{error}");
    }
}
