# GitHub verification report

Produced by `contribmap github verify` (M1.2) against the live API, using the
token the user created. **Empty until then** — no figure below may be filled in
from memory, from the documentation, or from another account.

The report is pasted here by the user (A7). The agent never sees the token, and
no token, login or repository name may appear in this file.

## How to produce it

```bash
export CONTRIBMAP_GITHUB_TOKEN=github_pat_...
cargo run -q -p contribmap-cli -- github verify --out github_verify.md
```

Add `--probe-day 2026-12-25 --probe-day 2026-12-26 --probe-day 2026-12-27` to
settle how `occurredAt` relates to the calendar date for the experiment-5 days.
The command exits 4 when the calendar itself cannot be read, so a scripted run
notices.

## Environment

| Item | Value |
|---|---|
| Date of run | |
| `contribmap --version` | |
| Token kind (fine-grained / classic / `gh`) | |
| Token scopes as observed | |
| Calendar access | |
| Private contributions visible | |

## Calendar

| Probe | Result |
|---|---|
| `contributionsCollection` returns a calendar | |
| Weeks returned for the plan year | |
| `contributionLevel` values observed | |
| `color` values observed | |
| Future `to` date accepted | |
| Maximum `from`–`to` span accepted | |

## Attribution completeness

| Probe | Result |
|---|---|
| `totalCommitContributions` | |
| Sum of `commitContributionsByRepository` | |
| `totalRepositoriesWithContributedCommits` | |
| Repositories listed | |
| `maxRepositories` truncation reached | |

## Schema probe

| Field | Present | Notes |
|---|---|---|
| `issueContributions` | | |
| `pullRequestContributions` | | |
| `pullRequestReviewContributions` | | |
| `repositoryContributions` | | |
| fork / discussion contribution fields | | |

## Verdict

```
token sufficient: yes | partial | no
```

Reason:
