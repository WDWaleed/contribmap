# Introduction

`contribmap` checks a commit-art plan against the GitHub contribution graph: it
shows what GitHub counts, what your local clones hold that GitHub has not seen
yet, and whether each planned day is landing.

**On this page**

- [What it is](#what-it-is)
- [The problem it solves](#the-problem-it-solves)
- [The two layers](#the-two-layers)
- [What it does not do](#what-it-does-not-do)
- [Where to go next](#where-to-go-next)

## What it is

A commit-art plan is a schedule of days for the contribution graph: which days
should carry a contribution, what glyph each day draws, and how many
contributions a [text day](concepts/text-days-and-plans.md) wants. You write the
plan as a plain text file — a list of dates with one character each, or a CSV
that also names background days. `contribmap` reads that file, reads GitHub's
contribution calendar, and scans your local git clones. It then reports, per
planned day, what GitHub counts, what your clones hold beyond it, and whether
the day reaches its target — in the terminal, in a local web interface served
from `127.0.0.1`, or as JSON or CSV.

Nothing in the tool is tied to a particular chart. The
[year](reference/configuration.md#top-level), the plan path and the
[target](reference/configuration.md#top-level) are configuration; a plan for
another year, another word or a plain schedule of days is read the same way.

![The year graph in the local web interface](images/graph.png)

*The year graph in the local web interface: GitHub's counts and the projection
drawn apart from them, with a provenance badge on every number. Screenshot made
with `--redact`.*

## The problem it solves

GitHub's contribution graph is the only thing that says what counted: one count
and one level per day. It knows nothing about your plan, and it cannot tell you
about the things that decide whether the picture lands:

- **What GitHub shows is not what your clones hold.** An unpushed commit, a
  commit on a branch that is not merged, a future-dated commit GitHub has not
  counted yet: none of them is on the graph, so the graph cannot report them.
- **What GitHub counts is narrower than "a commit exists".** The author e-mail
  has to be linked to your account, the repository must not be a fork, the
  commit must be on the default branch (or `gh-pages` for a project site), and
  you must have a relationship to the repository. A commit that fails any of
  these is invisible on the graph — see
  [What counts as a contribution](concepts/what-counts.md).
- **A count is not a level.** GitHub paints a level per day from the
  distribution of the year's days. You choose a count
  (`target_contributions`); the tool reports the count and the level separately
  and never claims that reaching the target guarantees the level — see
  [Levels and palettes](concepts/levels-and-palettes.md).

`contribmap` answers three questions before a push: what does GitHub count,
what do my clones hold that GitHub cannot see yet, and does the plan survive the
difference?

## The two layers

- **Actual (GitHub).** Your account's daily contribution counts, levels and
  colours exactly as GitHub's contribution calendar returns them, plus
  per-repository, per-day commit counts. It is the source of truth for what the
  graph shows, and it needs no local clones.
- **Local (git).** A read-only scan of the refs in your local clones: what a
  push of those branches would send — unpushed commits, commits reachable only
  from other branches, future-dated commits, exact timestamps.
- The tool keeps the two apart and compares both against the plan. A
  [projection](concepts/projection-model.md) is an estimate of what the calendar
  will show if the conditions hold; it is always labelled as a projection and
  never mixed into GitHub's own figures.

The full explanation is in [The two layers](concepts/the-two-layers.md).

## What it does not do

- It does not create, rewrite or push commits, and it does not edit the plan
  file. `contribmap scan --fetch` runs `git fetch --all --prune` in each clone,
  which updates remote-tracking refs and nothing else.
- It does not reverse-engineer GitHub's level algorithm. `contribmap calibrate`
  measures how well the level model reproduces levels GitHub already displayed
  on past days; GitHub's actual levels stay authoritative.
- It does not turn a count into a level. `target_contributions` is a count you
  choose; the level is relative to the year.
- It does not attribute issues, pull requests or reviews to repositories:
  per-repository figures are commit-only by construction.
- It does not host anything, and it sends nothing anywhere except the GraphQL
  queries to `api.github.com` when the GitHub layer is enabled. With
  `source = "local"` it makes no network requests at all.

## Where to go next

| Your goal | Start with |
|---|---|
| New to the tool | [Install](getting-started/install.md), then [Quick start](getting-started/quick-start.md) |
| You have a plan file and want to check it | [Your first plan](getting-started/first-plan.md), then [Text days and the plan file](concepts/text-days-and-plans.md) |
| You want a plan that is not the example's | [Your own plan](guides/your-own-plan.md) |
| You want to look up a command, a key or a field | [CLI reference](reference/cli.md), [Configuration](reference/configuration.md), [HTTP API](reference/api.md) |
| You want to know what the tool assumes about GitHub | [What counts as a contribution](concepts/what-counts.md), [GitHub verification](under-the-hood/github-verification.md), [Threat model](under-the-hood/threat-model.md) |
| You want to read the code | [Architecture](under-the-hood/architecture.md) |

## See also

- [Install](getting-started/install.md) — build the binary and put it on `PATH`.
- [Quick start](getting-started/quick-start.md) — one configuration, a token and four commands.
- [The two layers](concepts/the-two-layers.md) — actual, local and projected in full.
- [FAQ](faq.md) — GitHub's counting rules, the caches, calibration and a worked example.
