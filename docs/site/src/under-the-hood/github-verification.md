# GitHub verification report

This page records what was checked against the live GitHub API — the verification
run and the behaviour experiments the tool's rules rest on.

**On this page**

- [How to produce it](#how-to-produce-it)
- [Environment](#environment)
- [Calendar](#calendar)
- [Attribution completeness](#attribution-completeness)
- [Schema probe](#schema-probe)
- [Verdict](#verdict)
- [The experiments behind the rules](#the-experiments-behind-the-rules)
- [The report as produced](#the-report-as-produced)
- [What the probe days did not settle](#what-the-probe-days-did-not-settle)

The report below was produced by `contribmap github verify` (M1.2) against the
live API, using the token the owner created. Filled on **2026-12-07**; every figure below comes from
that run and nothing was inferred, remembered or copied from documentation.

The agent never sees the token. The login is redacted to `(owner)` here, which is
the rule this template set for itself; the report is otherwise reproduced
verbatim.

## How to produce it

```bash
export CONTRIBMAP_GITHUB_TOKEN=github_pat_...
cargo run -q -p contribmap-cli -- github verify --out github_verify.md
```

Add `--probe-day 2026-12-25 --probe-day 2026-12-26 --probe-day 2026-12-27` to
settle how `occurredAt` relates to the calendar date. The command exits 4 when
the calendar itself cannot be read, so a scripted run notices.

## Environment

| Item | Value |
|---|---|
| Date of run | 2026-12-07 |
| `contribmap --version` | 0.0.0 |
| Token kind (fine-grained / classic / `gh`) | fine-grained personal access token |
| Token scopes as observed | no `X-OAuth-Scopes` header was sent, which is what a fine-grained token is expected to do (D21) |
| Calendar access | yes |
| Private contributions visible | yes — `restrictedContributionsCount` is non-zero and 7 of the 39 listed repositories are private |

## Calendar

| Probe | Result |
|---|---|
| `contributionsCollection` returns a calendar | yes |
| Weeks returned for the plan year | not probed; the windows were relative to the run date, not 2027 |
| `contributionLevel` values observed | `FIRST_QUARTILE`, `SECOND_QUARTILE`, `FOURTH_QUARTILE`, `NONE` — `THIRD_QUARTILE` did not occur in these windows, so its spelling is unconfirmed rather than absent |
| `color` values observed | not captured by this run; the palette is measured at M1.3 |
| Future `to` date accepted | yes — a `to` 30 days ahead was accepted, and **30 future days came back**, each with a count of 0. The window crossed into 2027 and those days came back too, so an all-zero future year is the expected answer rather than a missing one |
| Maximum `from`–`to` span accepted | **366 days**. 365 and 366 were accepted; 400 and 2 years were rejected with *"The total time spanned by 'from' and 'to' must not exceed 1 year"* |

## Attribution completeness

| Probe | Result |
|---|---|
| `totalCommitContributions` | 385 |
| Sum of `commitContributionsByRepository` | 385 over 12 repositories — **exactly equal** |
| `totalRepositoriesWithContributedCommits` | 12 |
| Repositories listed | 39, all of the reported total, 7 private |
| `maxRepositories` truncation reached | no — 25 and 100 were both accepted, and both returned the same 12 repositories |

**One finding worth its own line.** The breakdown returned 12 repositories and
**none of them private**, while the repository list shows 7 private ones. Two
readings fit: either those private repositories had no commits in the probed
window, or their contributions are not itemised for this token. The totals cannot
tell the two apart, because the breakdown agrees with the aggregate either way.
M1.3 and M1.4 have to separate them — see `docs/decisions.md`.

## Schema probe

| Field | Present | Notes |
|---|---|---|
| `issueContributionsByRepository` | yes | with `maxRepositories: 1` |
| `pullRequestContributionsByRepository` | yes | with `maxRepositories: 1` |
| `pullRequestReviewContributionsByRepository` | yes | re-probed 2026-12-13 for M7.2 |
| `repositoryContributions` | yes | re-probed 2026-12-13 for M7.2. There is **no** `repositoryContributionsByRepository`: a created repository is its own repository, so the bare connection is the only shape GitHub offers |
| fork / discussion contribution fields | **no** | `isFork` and `parent` are readable, but no contribution field names a fork or a discussion. They are *not individually retrievable* and stay in the remainder (M7.2) |
| `Repository` Pages field | **no** | no field whose name contains "pages" appears on `Repository`, so `gh-pages` commits stay `uncertain` (D4) |

### Per-type detail (probed 2026-12-13 for M7.2)

Asked of the schema rather than assumed, because three guesses were wrong and a
wrong fragment name rejects the whole query:

- **`ContributionsCollection` contribution fields**, as reported by
  introspection: `commitContributionsByRepository`, `issueContributions`,
  `issueContributionsByRepository`, `pullRequestContributions`,
  `pullRequestContributionsByRepository`, `pullRequestReviewContributions`,
  `pullRequestReviewContributionsByRepository`, `repositoryContributions`,
  plus `hasAnyContributions`, `hasAnyRestrictedContributions` and
  `restrictedContributionsCount`.
- **`Contribution` union members**: `CreatedCommitContribution`,
  `CreatedIssueContribution`, `CreatedPullRequestContribution`,
  **`CreatedPullRequestReviewContribution`**, `CreatedRepositoryContribution`,
  `JoinedGitHubContribution`, `RestrictedContribution`. The review member is
  *Created*PullRequestReviewContribution — `PullRequestReviewContribution` is
  not a type, and naming it fails the query.
- **All four `total*Contributions` aggregates** come back on one window. On the
  probed account: issues 0, pull requests 0, reviews 0, repositories created 9.
- **Titles are available**: a document naming `issue { title url }`,
  `pullRequest { title url }` and `repository { nameWithOwner url }` under the
  four fragment conditions parses and returns, so M7.3 can name an itemised
  contribution. Only one of the four connections had a node to inspect on this
  account, which is a fact about the account, not about the schema.

## Verdict

```
token sufficient: yes
```

Reason: the calendar answered for every span probed, the per-repository breakdown
adds up to `totalCommitContributions` exactly, private contributions are visible
through `restrictedContributionsCount`, and every relationship field D4 needs is
readable. Nothing D21 asked for came back as `no`.

## The experiments behind the rules

Five GitHub behaviours the tool depends on are not documented by GitHub. Each
was measured once on a throwaway account and recorded verbatim, with its date,
in [`docs/experiments.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/experiments.md)
and [`docs/decisions.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/decisions.md).

| Experiment | Date | What it established |
|---|---|---|
| 1 — future-dated commit | 2026-12-06 (partial) | a future-dated commit renders as soon as it is pushed, **provided its year already has a contribution tab**; a year that has not started has no tab, so its contributions stay invisible until 1 January |
| 2 — merge commit | 2026-12-07 | a `--no-ff` merge commit counts once, like any other commit: the day rose from 1 to 2 |
| 3 — squash merge | not run | not applicable to a read-only tool; the limitation (a squash merge dates one new commit at the merge, so pending commits never land) is recorded as an estimate |
| 4 — ties and levels | 2026-12-07 | 135 days tied at 12 commits all received one level, and 30 days tied at 7 likewise — ties resolve consistently |
| 5 — calendar date vs commit time zone | 2026-12-06 | the day a commit lands on is the date in the commit's own UTC offset, not UTC |
| deleting a repository | 2026-12-07 | deleting a repository clears its contributions from the graph |

The verification run of 2026-12-07 (the report on this page) then probed the live
API itself: the calendar, the span limit (366 days accepted, 400 rejected), the
per-repository breakdown (385 commits in 12 repositories, equal to the aggregate),
the repository list, the relationship fields, the schema fields the itemisation
needs, and the token's reach. What it could not settle — `occurredAt` on this
account — is stated at the end of the page.

## The report as produced

```text
# GitHub API verification

Run on 2026-12-07. Read-only probes; no repository names and no private activity counts are reproduced here.

## Token

| Field | Value |
|---|---|
| Viewer | `(owner)` |
| Token kind | fine-grained personal access token |
| `X-OAuth-Scopes` | not sent |

## Probes

| Probe | Outcome | Detail |
|---|---|---|
| viewer | **pass** | the token belongs to `(owner)` |
| organisations | **pass** | `viewer.organizations` is readable (0 total) |
| token kind | **pass** | fine-grained; no `X-OAuth-Scopes` header, as expected |
| rate limit | **pass** | 4999 of 5000 remaining, this query cost 1 |
| calendar spans | **pass** | largest accepted: 366 days. 365 days: accepted; 366 days: accepted; 400 days: GitHub rejected the query: The total time spanned by 'from' and 'to' must not exceed 1 year; 2 years: GitHub rejected the query: The total time spanned by 'from' and 'to' must not exceed 1 year |
| contribution levels | **pass** | values seen: FIRST_QUARTILE, FOURTH_QUARTILE, NONE, SECOND_QUARTILE |
| future `to` | **pass** | a `to` 30 days ahead was accepted and 30 future days came back |
| breakdown | **pass** | 12 repositories, 385 commit contributions |
| `contributions` connection | **pass** | `contributions(first: 1) { totalCount }` is readable |
| fork and parent | **pass** | `isFork` and `parent` are readable |
| `maxRepositories` | **pass** | maxRepositories 25: accepted, 12 entries; maxRepositories 100: accepted, 12 entries |
| repository list | **pass** | 39 entries returned of 39, 7 private |
| `viewerIsAMember` | **pass** | readable; the viewer belongs to 0 organisations |
| issue and pull request contributions | **pass** | `issueContributionsByRepository` and `pullRequestContributionsByRepository` are readable |
| `occurredAt` and `commitCount` | **pass** | 4 contributions sampled; `occurredAt` is a timestamp: true; `commitCount` is a number: true; `isRestricted` present: true |
| GitHub Pages field | **unexpected** | no Pages field appears on `Repository`, so `gh-pages` commits stay uncertain (D4) |

## Verdict

- **calendar access: yes**
  - the calendar answered for 2 probed spans
- **private contribution visibility: yes**
  - 0 private repositories appear in the breakdown and 7 private repositories appear in the repository list; the restricted count is non-zero
- **repository attribution completeness: yes**
  - the breakdown adds up exactly: 385 commits in 12 repositories
  - the repository list fetched every entry it reported
- **repository relationship evidence: yes**
  - every relationship field is readable
- **token sufficient: yes**
  - the calendar and the breakdown both work

## Probe days

### 2026-12-25

- calendar count: 0
- no commit contributions with an `occurredAt`

### 2026-12-26

- calendar count: 0
- no commit contributions with an `occurredAt`

### 2026-12-27

- calendar count: 0
- no commit contributions with an `occurredAt`
```

### What the probe days did not settle

The three probe days were the experiment-5 dates, but experiment 5 ran on the
throwaway account, not this one, so all three came back empty. They therefore
confirm only that **future days inside the current year are returned with a count
of 0**; they say nothing about `occurredAt`, and the D5 day-assignment rule still
rests on experiment 5 alone.

## See also

- [What counts as a contribution](../concepts/what-counts.md) — the rules these results support.
- [FAQ](../faq.md) — the same results in question-and-answer form.
- [Architecture](architecture.md) — where the rules are enforced.
