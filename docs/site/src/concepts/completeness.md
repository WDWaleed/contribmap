# Completeness

This page explains what the tool says when a layer could not be read in full —
the completeness states of the API breakdown and of the local scan — and what
`contribmap check` does with them.

**On this page**

- [Why completeness is reported at all](#why-completeness-is-reported-at-all)
- [The API breakdown's states](#the-api-breakdowns-states)
- [The local scan's states](#the-local-scans-states)
- [What a degraded input changes](#what-a-degraded-input-changes)
- [What check does with it](#what-check-does-with-it)

## Why completeness is reported at all

A figure that is missing is not zero. If GitHub did not enumerate a repository's
commits, or a clone was too shallow to read, or the figures come from a cache
that is past its lifetime, then a number computed from that data is at best a
lower bound — and a decision that rests on it is neither a pass nor a failure.
The tool names the state and the reason instead of averaging the gap away.

Three things are tracked separately:

| What | Where | Degraded when |
|---|---|---|
| GitHub's data is stale | `stale` on the report and on warnings | served from the cache after a failed refetch |
| The API breakdown is incomplete | per fetch window | any state but `complete` |
| The local scan is incomplete | per repository, and the discovery walk | a repository is `partial` or `failed`, or the walk recorded an error |

## The API breakdown's states

The per-repository commit breakdown is fetched per window. For each window the
report keeps the raw aggregates — `totalCommitContributions`,
`totalRepositoriesWithContributedCommits`, `restrictedContributionsCount` — the
enumerated totals and the limits hit, and assigns the state in this fixed
order:

| State | Meaning |
|---|---|
| `unknown` | the aggregates were not retrieved |
| `truncated` | a limit was hit — `maxRepositories` that could not be narrowed, the page guard or the one-page cap — **even if the totals happen to match** |
| `complete` | enumerated commits and repositories equal the aggregates |
| `visibility_limited` | the totals differ and restricted contributions exist: `restrictedContributionsCount` > 0 or `hasAnyRestrictedContributions` |
| `mismatch` | the totals differ, unexplained |

The tool bisects a window that hits a cap down to a single day, so `truncated`
means the cap could not be narrowed even at one day. Unless the state is
`complete`, repository-level figures — `api_commits`, the per-repository split,
the `not itemised` remainder, `unreflected` and `mismatch_past` — are `unknown`
for the window, and `breakdown_incomplete` is raised with the state and reason.
No calculation assumes a missing repository contributed zero.

The itemised contribution types (issues, pull requests, reviews, repositories
created) carry their own completeness state, and the `all types` row of
`status` is a **floor** unless every type is complete. A `+` after a number
means "at least this many".

## The local scan's states

Each scanned repository reports:

| State | Meaning |
|---|---|
| `complete` | the whole history was read |
| `partial` | a shallow clone: history before `complete_from` is missing |
| `failed` | a timeout, an unreadable repository or a git error, with the reason |

A repository that fails is reported and skipped, never fatal — one unreadable
clone does not stop a run. A date is **locally complete** only when every
included repository is `complete` for it and the discovery walk recorded no
errors. Otherwise every local-derived number is a lower bound and
`scan_incomplete` is raised. The report's `local_scan` section lists each
repository's state and the walk errors (`scan_errors`).

A projection that contains incomplete local data is flagged `incomplete` in
addition to its count.

## What a degraded input changes

Every warning records which layers it depends on — `actual`, `local` or
`projection` — and a warning or status that rests on degraded input carries one
of three flags:

| Flag | Meaning |
|---|---|
| `stale` | the figure comes from stale GitHub data |
| `local_incomplete` | the figure depends on an incomplete local scan |
| `breakdown_incomplete` | the figure depends on an incomplete API breakdown |

A result carrying one of these is never reported as a reliable failure or a
reliable pass. In `check` it is printed as `unknown (<reason>)`; in `status` it
is counted under `unknown` rather than `short`; in the JSON it is `unknown`, not
a number.

## What check does with it

`contribmap check` reduces the report to an exit code:

| Exit | Meaning |
|---|---|
| `0` | nothing critical |
| `3` | a definite critical finding — one that does not rest on stale data, an incomplete scan or an incomplete breakdown |
| `4` | a decision that rests on degraded input, or a GitHub layer that was required and was not available |

So a definite critical finding always exits 3; a critical finding whose input
was degraded is reported as unknown and exits 4. `--strict` raises the threshold
from critical findings to warnings as well; `--require-fresh` refuses a cached
answer by refetching inside the cache lifetime, and a failure to refetch is
itself exit 4.

## See also

- [The two layers](the-two-layers.md) — where the data comes from.
- [Provenance](provenance.md) — how an `unknown` figure is classified.
- [Caches and staleness](caches-and-staleness.md) — what `stale` means.
- [Automation and check](../guides/automation.md) — using the exit codes in a hook or CI.
- [FAQ](../faq.md) — the same states in question-and-answer form.
