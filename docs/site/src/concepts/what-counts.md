# What counts as a contribution

This page explains what GitHub counts on a contribution graph, which commits
`contribmap` treats as eligible, and what the tool can and cannot attribute to a
repository.

Every statement about GitHub's behaviour below carries the evidence it rests on:

- **(documented by GitHub)** — stated in GitHub's own documentation;
- **(verified by experiment, 2026-12-06)** or **(2026-12-07)** — measured on a
  throwaway account; the results are in
  [`docs/experiments.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/experiments.md);
- **(estimate)** — neither documented nor measured.

**On this page**

- [What GitHub counts](#what-github-counts)
- [Which commits GitHub counts](#which-commits-github-counts)
- [How the tool evaluates eligibility](#how-the-tool-evaluates-eligibility)
- [Result per commit](#result-per-commit)
- [Limits the tool knows about](#limits-the-tool-knows-about)
- [What the tool can and cannot attribute](#what-the-tool-can-and-cannot-attribute)

## What GitHub counts

GitHub counts a day's contributions from commits, issues opened, pull requests
opened, pull request reviews, repositories created and discussions
**(documented by GitHub)**. The calendar returns one count per day, a level
(`NONE`, `FIRST_QUARTILE` … `FOURTH_QUARTILE`) and a colour string
**(documented by GitHub; level and colour observed by the 2026-12-07
verification run)**.

- **The day of a commit** is the date in the commit's **own** UTC offset, not
  UTC: a commit at `2026-12-26T00:30:00+05:00` appeared on 26 December and one
  at `2026-12-27T20:00:00-08:00` appeared on 27 December **(verified by
  experiment, 2026-12-06)**. The local layer assigns commits the same way.
- **A merge commit** counts once, like any other commit: a `--no-ff` merge
  raised its day from 1 to 2 **(verified by experiment, 2026-12-07)**. The local
  scan counts merge commits by default; `--no-merges` or
  `count_merge_commits = false` opts out.
- **A future-dated commit** renders as soon as it is pushed, **provided its year
  already has a contribution tab**; a year that has not started has no tab, so
  its contributions stay invisible until 1 January **(verified by experiment,
  2026-12-06; partial)**. The API agrees: a `to` 30 days ahead is accepted and
  the future days come back with a count of 0 **(verified by the 2026-12-07
  verification run)** — which is why `unreflected_future` exists.
- **Ties** resolve consistently: 135 days tied at 12 commits all received one
  level, and 30 days tied at 7 likewise **(verified by experiment, 2026-12-07)**.

The calendar includes contributions in private repositories, which the API
returns only as a count — `restrictedContributionsCount` — when your profile
shares private contribution counts **(documented by GitHub; a non-zero restricted
count and 7 private repositories were observed in the 2026-12-07 run)**.

## Which commits GitHub counts

GitHub counts a commit only if **all** of these hold **(documented by GitHub,
"What counts as a contribution")**:

1. the author e-mail is linked to your account;
2. the repository is standalone — not a fork;
3. the commit is on the default branch, or on `gh-pages` for a repository with a
   project site;
4. **and** at least one of: you are a collaborator on the repository or a member
   of the organisation that owns it; you have forked it; or you have opened an
   issue or pull request in it.

Everything the graph leaves out follows from these rules: commits from unlinked
e-mail addresses, commits on other branches, commits in forks, and — until the
year has a tab — future-dated commits.

## How the tool evaluates eligibility

The local layer cannot know what GitHub will do with a commit, so
`contribmap` evaluates each condition separately as `established`,
`failed(reason)` or `unknown(reason)`, and a condition is established **only by
positive evidence**. Visibility, `READ` permission and an organisation merely
appearing in your list are never evidence.

| Condition | Established by | Failed by |
|---|---|---|
| Identity | the author e-mail is in `local.emails` | any other address (`email_not_linked`) |
| Standalone | the matched repository has `isFork = false` | `isFork = true` (`fork`) |
| Branch | the repository's `defaultBranchRef` agrees with the local default ref | `gh-pages` commits are `unknown(gh_pages)` unless you assert `[[local.repo]] pages_site = true` |
| Relationship | `viewerPermission` ADMIN, MAINTAIN, WRITE or TRIAGE; owner = your login; the owner is one of your organisations; you own a fork of it; or it appears in your issue/PR contributions | never — absence cannot be proven, so it stays `unknown(relationship)` |

The relationship evidence is read from the API per repository, stored in the
report, and shown by `contribmap repos` and in the web interface's day drawer.
A clone that matches no GitHub repository is `unknown(unmatched)`; an empty
`local.emails` is `unknown(identity_unknown)`. The `gh-pages` condition cannot be
read through GraphQL — no Pages field exists in the schema **(verified by the
schema probe, 2026-12-13)** — which is why `[[local.repo]] pages_site = true`
exists as your explicit assertion.

## Result per commit

| Verdict | When | Effect |
|---|---|---|
| `eligible(basis)` | every condition is established | counted, with the evidence named |
| `uncertain(reasons)` | no condition failed, at least one is unknown | projected, but flagged: the projection is marked `uncertain` and an `eligibility_uncertain` warning is raised |
| `ineligible(reason)` | a condition failed (`fork`, `email_not_linked`) | excluded from projections, listed with its reason |

A commit that fails both identity and fork conditions is reported in the fixed
order `fork`, `email_not_linked`. `ineligible` commits never silently vanish:
they are listed with their reason so you can see why a commit you expected did
not count.

## Limits the tool knows about

- **Squash merges.** A squash merge rewrites history into one new commit dated
  at the merge. The projection models regular and rebase merges — commits keep
  their author dates — and **squash merges break "pending commits count after
  the merge"**: the branch's commits never land, and the single squashed commit
  is dated at the merge rather than at each original author date **(estimate;
  experiment 3 was not run because it is not applicable to a read-only tool)**.
- **Reachability is not counting.** A commit on the remote-tracking default ref
  is reachable from it; that does not prove GitHub credits it. The tool reports
  `on_remote_default_branch` as a state, never as a contribution.
- **No clone, no local view.** Commits in repositories you have not cloned are
  counted by GitHub and invisible to the scan; they are listed under
  `not_cloned` and excluded from the like-for-like comparison — see
  [Completeness](completeness.md).

## What the tool can and cannot attribute

Both the API's per-repository breakdown and the local scan attribute **commits**,
and only commits. The repository distribution and `contribmap distribution` are
therefore commit-only by construction and labelled "commit contributions"
everywhere.

Issues, pull requests, reviews and repositories created are itemised per day and
per type — each with the repository it belongs to — but they are not part of the
repository-wise commit distribution. Two categories cannot be itemised: forks
and discussions have no contribution field in the GraphQL schema, and the
contribution union also carries `JoinedGitHubContribution` and
`RestrictedContribution`, which no per-type field names **(verified by the
schema probe, 2026-12-13)**. They stay in the `not itemised` remainder, which is
`unknown` — never zero — whenever a type could not be read in full or the
itemisation claims more than the remainder holds.

GitHub's API caps what it will enumerate: `maxRepositories` at 100 and one page
per repository's `contributions` connection **(the 100 cap is documented by
GitHub; the one-page cap was found when paging was written)**. The tool bisects a
window that hits either cap down to a single day, and marks a window it cannot
narrow `Truncated` with the limit named — see [Completeness](completeness.md).

## See also

- [The two layers](the-two-layers.md) — actual and local, and what each cannot see.
- [Completeness](completeness.md) — what the tool says when a layer is incomplete.
- [Provenance](provenance.md) — how a count says where it came from.
- [GitHub verification](../under-the-hood/github-verification.md) — the live API report these rules rest on.
- [FAQ](../faq.md) — the same rules in question-and-answer form.
