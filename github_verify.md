# GitHub API verification

Run on 2026-12-07. Read-only probes; no repository names and no private activity counts are reproduced here.

## Token

| Field | Value |
|---|---|
| Viewer | `WDWaleed` |
| Token kind | fine-grained personal access token |
| `X-OAuth-Scopes` | not sent |

## Probes

| Probe | Outcome | Detail |
|---|---|---|
| viewer | **pass** | the token belongs to `WDWaleed` |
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

