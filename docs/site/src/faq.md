# FAQ

Every statement about GitHub's behaviour carries one of three tags:

- **(documented by GitHub)** — stated in GitHub's own documentation.
- **(verified by experiment, 2026-12-06)** — measured on a throwaway account; the
  results are in [`experiments.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/experiments.md).
- **(estimate)** — neither documented nor measured; treat it as a guess.

The live API verification run of 2026-12-07 is in
[`github-verification.md`](under-the-hood/github-verification.md). Decision ids such as D9
refer to [`decisions.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/decisions.md).

## What do "actual", "local" and "projected" mean?

- **Actual** — what GitHub's contribution calendar returns for a day: count,
  level and colour. It is the source of truth for what the graph shows (D4).
- **Local** — what a read-only scan of your clones finds.
- **Projected** — actual plus local-only activity (unpushed commits, commits on
  other branches, future-dated commits). It is an **estimate of what the
  calendar will show if the conditions hold, never a guarantee**, and it is
  always labelled as a projection (D4, D9).
- **Derived** — a statistic computed from other numbers; it is as reliable as
  the weakest input it names (D15).

A day whose projected count equals GitHub's uses GitHub's level; any other day
uses the level model, and its name and fit are shown beside the number.

## How does GitHub count a contribution?

GitHub counts a day's contributions from commits, issues opened, pull requests
opened, pull request reviews, repositories created and discussions
**(documented by GitHub)**. The calendar returns one count per day, a level
(`NONE`, `FIRST_QUARTILE` … `FOURTH_QUARTILE`) and a colour
**(documented by GitHub; level and colour observed by the M1.2 run,
2026-12-07)**.

The day a commit lands on is the date in the commit's **own** UTC offset, not
UTC: a commit at `2026-12-26T00:30:00+05:00` appeared on 26 December and one at
`2026-12-27T20:00:00-08:00` appeared on 27 December **(verified by experiment,
2026-12-06)**.

A future-dated commit renders as soon as it is pushed, **provided its year
already has a contribution tab**; a year that has not started has no tab, so its
contributions stay invisible until 1 January **(verified by experiment,
2026-12-06; partial)**. The API agrees: a `to` 30 days ahead is accepted and the
future days come back with a count of 0 **(verified by the M1.2 run,
2026-12-07)** — which is why `unreflected_future` exists.

A merge commit counts once, like any other commit: a `--no-ff` merge raised its
day from 1 to 2 **(verified by experiment, 2026-12-07)**. Many days tied at the
same count all received one level — 135 days at 12 commits, 30 days at 7
**(verified by experiment, 2026-12-07)**.

## Which commits count?

GitHub counts a commit only if **all** of these hold **(documented by GitHub,
"What counts as a contribution")**:

1. the author e-mail is linked to your account;
2. the repository is standalone — not a fork;
3. the commit is on the default branch, or on `gh-pages` for a repository with a
   project site;
4. **and** at least one of: you are a collaborator on the repository or a member
   of the organisation that owns it; you have forked it; or you have opened an
   issue or pull request in it.

`contribmap` evaluates each condition separately as `established`,
`failed(reason)` or `unknown(reason)`, and a condition is established **only by
positive evidence** (D4). Visibility, `READ` permission and an organisation
merely appearing in your list are never evidence. The evidence it uses:

| Condition | Established by | Failed by |
|---|---|---|
| Identity | author e-mail is in `local.emails` | any other address (`email_not_linked`) |
| Standalone | the matched repository has `isFork = false` | `isFork = true` (`fork`) |
| Branch | the repository's `defaultBranchRef` agrees with the local default ref | `gh-pages` commits are `unknown(gh_pages)` unless you assert `[[local.repo]] pages_site = true` |
| Relationship | `viewerPermission` ADMIN/MAINTAIN/WRITE/TRIAGE, owner = your login, owner is one of your organisations, you own a fork of it, or it appears in your issue/PR contributions | never — absence cannot be proven, so it stays `unknown(relationship)` |

`ineligible` commits are excluded from projections and listed with their reason;
`uncertain` commits are projected but flagged.

## Why are unpushed and other-branch commits separate?

Because they are not on GitHub yet. The scan classifies every commit by
reachability (D4):

- `on_remote_default_branch` — reachable from the remote-tracking default ref as
  of the last fetch (reachability only; it does not prove GitHub counts it);
- `unpushed` — reachable from the local default branch but not from the remote
  default ref;
- `pending` — reachable only from other branches.

A repository with no remote has no `on_remote_default_branch` commits; its
default-branch commits are `unpushed`. The projection adds `unpushed` and
`pending` because they are what a push would send; a `pending` commit does not
count until it is merged to the default branch.

## What does the scan cover?

The refs present in each clone: local branches and remote-tracking branches as
last fetched, read with `git log --branches --remotes`. Tags, `refs/stash`, notes
and other refs are excluded, and replacement objects are ignored (D4). So the
scan shows **what a push of those branches would send, not every branch that
exists on GitHub**. A branch that exists only on the remote, never fetched, is
not in the scan.

## Why may a repository be "not cloned"?

GitHub knows repositories you have contributed to that have no local clone. They
are listed under `not_cloned` and excluded from the local-versus-API comparison,
because there is nothing to scan. Their commits still appear in GitHub's
calendar, which is why "GitHub counted 30, I see 28" is not automatically a
mismatch (D9).

## Why are repository-wise numbers commit-only?

Both the API's per-repository breakdown and the local scan attribute **commits**,
and only commits. The distribution table and `distribution` are therefore
commit-only by construction and labelled "commit contributions" everywhere
(D14). Issues, pull requests, reviews and repositories created are itemised per
day and per type (M7) — each with the repository it belongs to — but they are
not part of the repository-wise commit distribution.

## What does the calendar total include, and what does it leave out?

It includes every contribution GitHub counts for the day: commits, issues,
pull requests, reviews, repositories created and discussions **(documented by
GitHub)**. It also includes contributions in private repositories, which the API
returns only as a count — `restrictedContributionsCount` — when your profile
shares private contribution counts **(documented by GitHub; a non-zero restricted
count and 7 private repositories were observed in the M1.2 run, 2026-12-07)**.

It leaves out everything GitHub does not count: commits from unlinked e-mail
addresses, commits on branches other than the default (or `gh-pages`), commits in
forks, and — until the year has a contribution tab — future-dated commits.

**Which categories cannot be itemised.** Forks and discussions have no
contribution field in the GraphQL schema, and the union also carries
`JoinedGitHubContribution` and `RestrictedContribution`, which no per-type field
names **(verified by the schema probe, 2026-12-13)**. They stay in the
`not itemised` remainder. A remainder is never attributed to a type without data
behind it, and it is `unknown` — not zero — whenever a type could not be read in
full or the itemisation claims more than the remainder holds (D9, M7.3).

**Display and enumeration limits.** GitHub's contribution graph shows a day's
count as a number and a level; its API caps what it will enumerate:
`maxRepositories` at 100 and one page per repository's `contributions`
connection **(the 100 cap is documented by GitHub; the one-page cap was found
when the tool's paging was written, M1.4)**. The tool bisects a window that hits
either cap down to a single day, and marks a window it cannot narrow `Truncated`
with the limit named. The exact number of issues, pull requests or discussions
GitHub will display is not documented in a form the tool can rely on
**(estimate)** — which is why every itemised type carries its own completeness
state instead of a bare total.

## What are the completeness states, and what does `check` do with them?

**The API breakdown**, per fetch window (D9):

| State | Meaning |
|---|---|
| `Complete` | enumerated commits and repositories equal the aggregates |
| `Truncated` | a limit was hit (`maxRepositories`, page guard or page cap) — even if the totals happen to match |
| `VisibilityLimited` | the totals differ and restricted contributions exist |
| `Mismatch` | the totals differ, unexplained |
| `Unknown` | the aggregates were not retrieved |

**A local scan**, per repository (D25a):

| State | Meaning |
|---|---|
| `Complete` | the whole history was read |
| `Partial { complete_from, reason }` | a shallow clone: dates before `complete_from` are incomplete |
| `Failed(reason)` | timeout, unreadable repository or a git error |

A date is locally complete only when every included repository is `Complete` for
it and the discovery walk recorded no errors. Otherwise every local-derived
number is a **lower bound**, and `scan_incomplete` is raised.

Unless the breakdown is `Complete`, repository-level figures and the remainder
are `unknown` — never a missing repository assumed to have zero commits.

`contribmap check` uses these (D23): it exits **3** when a critical finding is
definite, **4** when a decision rests on degraded input (stale data, an
incomplete scan, an incomplete breakdown), and **0** otherwise. `--strict` raises
the threshold to warnings; `--require-fresh` refuses a cached answer.

## What do the calibration fits mean?

`contribmap calibrate` measures how well a model reproduces the levels GitHub
**already displayed** on past days. It does not validate, and does not
reverse-engineer, GitHub's algorithm (D11).

- The **historical fit** is in-sample: the model was selected on those days, so
  it is a diagnostic, not a prediction.
- The **holdout fit** is measured on the last 30% of past active days, with the
  model chosen on the earlier 70% only. It describes the selection *procedure*,
  not the final model.
- The split is fixed before any model is scored; the holdout is unavailable
  below 40 active days.

A high fit is **not proof of future reliability** — a future year whose
population differs from the past is settled only by experiment 4, and GitHub's
actual levels stay authoritative. `projection_unreliable` is raised when the
historical fit is below `projection.min_fit` (default 0.9) or a holdout fit
exists and is below it, and when fewer than 20 active days exist
(`insufficient_data`). `projection_extrapolated` is raised when the projected
population is unlike the calibration population.

## What are the provenance classes in JSON?

Every numeric field of every machine-readable output carries a class (D15):

| Class | Meaning |
|---|---|
| `github` | returned by GitHub, as returned |
| `local` | found in a clone |
| `projection` | computed by the projection rules |
| `derived` | a statistic computed from other fields; names its inputs |
| `config` | a setting you chose |
| `meta` | a version, a count, an age or a duration |

Numbers inside a layer container (`actual`, `api`, `local`, `projected`) take
that container's class; every other number is a `Stat { value, provenance, from }`
wrapper or is listed in the `FIELD_PROVENANCE` registry. A contract test fails on
a numeric path with no class and on a registry entry that matches nothing. Every
document carries `schema_version: 1`; breaking a JSON shape after 1.0.0 requires
a `schema_version` bump.

## What about squash merges?

A squash merge rewrites history into one new commit dated at the merge. The
projection models regular and rebase merges — commits keep their author dates —
and **squash merges break "pending commits count after the merge"**: the branch's
commits never land, and the single squashed commit is dated at the merge rather
than at each original author date **(estimate; experiment 3 was not run because
it is not applicable to a read-only tool)** (D7).

## What do the caches hold, and how do I clear them?

Three caches, all under the OS cache directory (`CONTRIBMAP_CACHE_DIR`
overrides it; `contribmap cache info` prints the path) (D17):

| Cache | Holds | May contain |
|---|---|---|
| API responses | the raw response, `fetched_at`, request count; keyed by viewer, date range, query-set version, credential fingerprint, token kind and scopes | private repository names the token can see |
| Local scan | parsed commit records per repository, keyed by path and a validation fingerprint | commit subjects and e-mails from your clones |
| Discovery | the map of normalised remote URL to local paths | repository paths |

`contribmap cache clear` removes them; `--api`, `--scan` and `--discovery`
select one. `--no-cache` bypasses the API and scan caches for one run;
`--refresh` refetches inside the cache lifetime. A cache that fails to parse is
discarded, never fatal. The token is never in a cache: the API namespace is
derived from a per-install salt and a hash of the token, so the directory reveals
nothing about the credential (D17).

## Why does the calendar need a token, and what does each token allow?

The contribution calendar is per-account and needs an authenticated request; the
tool asks `api.github.com` over GraphQL with your token **(documented by
GitHub)**.

- **Fine-grained personal access token (recommended, and the only one the owner
  uses).** Resource owner = your account; all repositories; read-only
  permissions (Metadata read, Contents read); an expiry. Documented limits: a
  single resource owner, so organisation-owned repositories need another token;
  it cannot be used on repositories where you are only an outside or repository
  collaborator; an organisation token may need owner approval
  **(documented by GitHub)**. In the M1.2 run (2026-12-07) a fine-grained token
  reached the calendar, the breakdown, the repository list and every
  relationship field, and sent no `X-OAuth-Scopes` header **(verified by the
  M1.2 run)**.
- **Classic token** — `read:user` + `repo`. The owner declined it on 2026-12-07
  because `repo` can write to private repositories. If you supply one, the tool
  still sends only GraphQL queries, never stores or logs it, and warns through
  `token_scope` when a scope is missing or broader than needed (D21).

`contribmap github verify` runs a fixed battery of read-only probes and prints
separate verdicts, ending with `token sufficient: yes | partial | no`. Its report
for this account is [`github-verification.md`](under-the-hood/github-verification.md).

## A worked example

The example uses the commit-art plan of `plans/commit_dates_2027.txt`: 135 text
days, twelve commits each, one glyph per day.

1. **Write a configuration.** `contribmap init` copies the shipped example to
   `contribmap.toml`. Set `plan`, `emails` and `roots`, and set
   `CONTRIBMAP_GITHUB_TOKEN` (or `token_source = "gh"`).

   ```sh
   contribmap init
   contribmap status
   ```

2. **Find and scan the clones.** The walk is cached; `--rediscover` reads the
   disk again. `scan` reads the branches; `--fetch` runs `git fetch` in every
   clone first and says so.

   ```sh
   contribmap discover
   contribmap scan
   ```

3. **See where the year stands.** `status` shows the text days met and short,
   the itemised contribution types, the warnings and the next day that needs
   commits.

   ```sh
   contribmap status
   contribmap graph --mode projected
   ```

4. **Ask about one day or one date.**

   ```sh
   contribmap day 2027-01-03
   contribmap plan --date 2027-01-24
   ```

5. **Gate a hook.** `check` exits 3 on a definite critical, 4 when a decision
   rests on degraded input, and 0 otherwise.

   ```sh
   contribmap check
   ```

6. **Look at it in a browser.** `serve` starts the local server and prints its
   URL with the token in the fragment.

   ```sh
   contribmap serve --open
   ```

7. **Take the report with you.**

   ```sh
   contribmap export --format json --out report.json
   ```

## Does `contribmap` send anything anywhere?

With the GitHub layer enabled the tool sends the user's token and GraphQL queries
(account identity, date ranges, repository and contribution fields) to
`api.github.com` and nothing else, nowhere else. Retrieved data is processed on
this machine and cached locally (D17), including private repository names the
token can see; the cache can be cleared with `contribmap cache clear`. The tool
collects no analytics and makes no other external requests. With
`source = "local"` it makes no network requests at all. The token is never
stored or logged by the tool. (D27)
