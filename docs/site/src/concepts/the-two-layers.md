# The two layers

This page explains the two layers `contribmap` reads — GitHub's contribution
calendar and a read-only scan of your local clones — what each one can and
cannot see, and how they meet in a single report.

**On this page**

- [Actual: what GitHub counts](#actual-what-github-counts)
- [Local: what your clones hold](#local-what-your-clones-hold)
- [What each layer cannot see](#what-each-layer-cannot-see)
- [Why a projection exists](#why-a-projection-exists)
- [Counted, projected and derived](#counted-projected-and-derived)
- [The pipeline](#the-pipeline)

## Actual: what GitHub counts

The **actual** layer is GitHub's own contribution calendar for your account: for
each day of the year, the count GitHub reports, the level it paints and the
colour string it returns. Nothing is recomputed — the numbers are copied as
GitHub returns them, which is why the actual layer is the source of truth for
what the graph shows.

With the same requests the tool also reads:

- the per-repository breakdown of the day's commit contributions (`api_commits`),
  which exists only for windows GitHub could enumerate completely — see
  [Completeness](completeness.md);
- the itemised non-commit contributions — issues, pull requests, reviews,
  repositories created — each with its own completeness state;
- the account's identity and the repository facts the eligibility rules need
  (fork status, default branch, the viewer's permission, organisation
  membership).

The actual layer needs a token and no local clones at all. `source = "github"`
runs with nothing but this layer.

## Local: what your clones hold

The **local** layer is a read-only scan of the refs present in each clone: local
branches and remote-tracking branches as last fetched. It is read with

```text
git --no-replace-objects log --branches --exclude=refs/remotes/*/HEAD --remotes
```

so tags, `refs/stash`, notes and other refs are left out, and replacement
objects are ignored. The scan shows what a push of those branches would send —
**not** every branch that exists on GitHub: a branch that exists only on the
remote and was never fetched is not in the scan.

Every commit is classified by reachability, per repository:

| State | Meaning |
|---|---|
| `on_remote_default_branch` | reachable from the remote-tracking default ref as of the last fetch — reachability only; it does not prove GitHub counts it |
| `unpushed` | reachable from the local default branch but not from the remote default ref |
| `pending` | reachable only from other branches |

A repository with no remote has no `on_remote_default_branch` commits: its
default-branch commits are `unpushed`. Each commit also carries its author
e-mail, timestamps, subject, merge flag, the ref it was first reached from, and
an eligibility verdict — [What counts as a contribution](what-counts.md)
explains how that verdict is reached.

Commits whose author address is not in `local.emails` are left out of the
numbers and listed with counts under `ignored.email`; commits whose eligibility
is `ineligible` are excluded from projections and listed with their reason.

## What each layer cannot see

| Question | Actual (GitHub) | Local (git) |
|---|---|---|
| What GitHub counted on a past day | yes | no — reachability is not counting |
| Unpushed commits | no | yes |
| Commits on branches not merged | no | yes |
| Future-dated commits GitHub has not counted | no | yes, as `unreflected_future` |
| Commits in a repository with no clone | yes (in the calendar) | no — listed as `not_cloned` |
| Branches never fetched | — | no |
| Issues, pull requests, reviews | yes | no |
| Private contributions | as a count, when your profile shares them | no |
| Whether GitHub credits a commit | yes | only evidence — never a guess |

The two gaps that matter most: GitHub cannot report what has not been pushed,
and a clone cannot report what it does not hold or what GitHub actually counted.

## Why a projection exists

A day in the future has no GitHub count yet: the API returns the day with a
count of 0. A day with unpushed work has a GitHub count that ignores that work.
In both cases the graph is silent about what the day would look like after a
push — so the tool computes a **projection**:

```text
projected(d) = actual(d) + unpushed(d) + pending(d) [+ unreflected(d) if d > today]
```

Each term is included only when it is enabled in `projection.include`
(`unpushed`, `pending`, `unreflected_future`; all three by default). When the
GitHub layer is absent (`source = "local"`, or `source = "both"` with
`allow_local_fallback` and no usable GitHub connection), the projection is
`local_on_default + unpushed + pending`, flagged `commits_only`: it leaves out
issues, pull requests, reviews and every other contribution type.

A projection is an **estimate of what the calendar will show if the conditions
hold, never a guarantee**. It carries two flags: `uncertain` (it contains a
commit whose eligibility is uncertain, or a level near a tie) and `incomplete`
(local data for the day is incomplete, or the projection is a lower bound). It
is always labelled as a projection in the terminal, in JSON and in the web
interface — see [Provenance](provenance.md).

## Counted, projected and derived

The vocabulary the whole tool uses:

- **counted / actual** — a number GitHub returned for the day, as returned.
- **local** — a number the scan found in your clones.
- **projected** — a number the projection rules computed from actual and local
  terms; an estimate.
- **derived** — arithmetic over other numbers (a share, a sum, a difference).
  It is as reliable as the weakest input it names: a derived value with a
  projected input is itself a projection.

A day whose projected count equals GitHub's count uses GitHub's own level; any
other day uses the level model, and the model's name and fit are shown beside
the number — see [The projection model](projection-model.md).

## The pipeline

```text
contribmap.toml ──► settings
plan file ────────► text days, glyphs, background days

GitHub GraphQL ───► actual: counts, levels, colours, breakdown, relationship evidence
local clones ─────► local: commits, states, eligibility

actual + local + plan ──► projection ──► analysis (statuses, warnings) ──► report ──► CLI / JSON / CSV / web UI
```

Every command renders the same report: `status`, `plan`, `graph`, `day`,
`check`, `export`, the API and the web interface all read one `YearReport`
document, so two views of the same run cannot disagree.

## See also

- [What counts as a contribution](what-counts.md) — the rules behind the eligibility verdict.
- [The projection model](projection-model.md) — how a projected level is chosen.
- [Provenance](provenance.md) — how each number says where it came from.
- [Architecture](../under-the-hood/architecture.md) — the crates behind the pipeline.
