# Decisions

Fixed decisions for `contribmap`. The table below is copied from
`implementation.md` §3 and is authoritative: code, tests and docs must not
contradict it. A decision is changed by adding a dated entry under *Recorded
decisions* — never by editing a row silently (§0 rules 8 and 9).

## Fixed decisions (D1–D28)

| ID | Decision |
|---|---|
| D1 | **Workspace and stack.** Cargo workspace, Rust stable pinned in `rust-toolchain.toml` (version = latest stable at M0.1, recorded in `docs/decisions.md`), edition 2021. Crates: `contribmap-core` (library: config, github/, local/, plan, levels, analysis, report, cache), `contribmap-testkit` (dev-only: fixture git repos, fake GitHub server, experiment-repo generator), `contribmap-server` (library: axum API + embedded UI), `contribmap-cli` (binary `contribmap`). Frontend in `web/` (Vite + React + TypeScript + Tailwind). GitHub access is **core**, not an optional cargo feature. |
| D2 | **Suggested crates** (pin through `Cargo.lock`; substitute only with a `docs/decisions.md` entry): `clap` (derive), `serde`, `serde_json`, `toml`, `chrono`, `anyhow`, `thiserror`, `ignore` (repo discovery), `rayon`, `ureq` with rustls (GitHub HTTP), `url`, `sha2` (cache keys), `comfy-table`, `owo-colors`, `directories`, `axum`, `tokio`, `tower-http`, `rust-embed`, `getrandom`, `subtle`; dev: `tempfile`, `proptest`, `tiny_http` (fake GitHub server), `assert_cmd`, `predicates`. Web: `vite`, `react`, `typescript`, `tailwindcss`, `vitest`, `@testing-library/react`, `eslint`, `prettier`, `@playwright/test`. |
| D3 | **Git access = the `git` binary** (local layer), spawned with argument arrays (no libgit2/gix), so behaviour matches the user's git exactly. Minimum tested git version recorded at M0.1 from A5. Every spawn: `GIT_TERMINAL_PROMPT=0`, `GIT_PAGER=cat`, `-c core.quotepath=false -c log.showSignature=false`, a timeout (default 60 s, `local.git_timeout_secs`), stdout read as bytes and decoded lossily. |
| D4 | **Layers and vocabulary.** *Actual* = what GitHub's calendar returns. *Local* = what the scan finds. *Projected* = actual plus local-only activity under D9 — an **estimate of what the calendar will show if the conditions below hold, never a guarantee**. **Scan scope:** the scan covers the refs present in each clone — local branches and remote-tracking branches as last fetched — read with `git --no-replace-objects log --branches --exclude=refs/remotes/*/HEAD --remotes`; tags, `refs/stash`, notes and other refs are excluded and replacement objects are ignored, so the scan shows what a push of those branches would send, **not** every branch that exists on GitHub. Local commits have states (by reachability, per repo): `on_remote_default_branch` = reachable from the remote-tracking default ref (`refs/remotes/origin/<default>`) as of the last fetch, or from the remote-tracking ref of a branch listed in `local.extra_projection_branches` (a classification aid that avoids double counting a branch GitHub already counted — it never establishes eligibility) — *reachability only; it does not prove that GitHub counts the commit*; `unpushed` = reachable from the local default branch but not from the remote default ref; `pending` = reachable only from other branches. A repo with no remote has no `on_remote_default_branch` commits (its default-branch commits are `unpushed`). **Eligibility.** GitHub counts a commit only if **all** of these hold: the author e-mail is linked to the account; the repository is standalone, not a fork; the commit is on the default branch or, for repositories with project sites, on `gh-pages`; **and** at least one of: the user is a collaborator on the repository or a member of the organisation that owns it, the user has forked the repository, or the user has opened an issue or pull request in it (GitHub docs, *What counts as a contribution*). Each condition is evaluated separately as `established`, `failed(reason)` or `unknown(reason)`, and a condition is `established` **only by positive evidence** — visibility is never evidence. (1) *Identity:* author e-mail in `local.emails` (D6; user-asserted, so reconciliation can still reveal an error) → established, otherwise `failed(email_not_linked)`; an empty `local.emails` → `unknown(identity_unknown)`. (2) *Standalone:* matched GitHub repository with `isFork = false` → established; `isFork = true` → `failed(fork)`; an unmatched clone → `unknown(unmatched)`. (3) *Branch,* evaluated for the branch the commit is destined for (the state above shows whether it is there yet): the matched repository's `defaultBranchRef`, agreeing with the local default ref → established; only a local guess, or a disagreement → `unknown(default_branch)`; commits reachable only from `gh-pages` → `unknown(gh_pages)`, because the Pages condition cannot be read through GraphQL (the schema snapshot has no Pages field; M1.2 re-probes) unless the user asserts `[[local.repo]] pages_site = true`; commits reachable only from a branch in `local.extra_projection_branches` → `unknown(extra_branch)`. (4) *Relationship:* the first positive evidence among — `viewerPermission` ADMIN, MAINTAIN, WRITE or TRIAGE (`permission`); repository owner = the user's login (`owner`); the owner is one of the user's organisations as reported by `viewer.organizations` / `viewerIsAMember` (`org_member`); the user owns a fork whose `parent` is this repository (`forked`); the repository appears in the user's issue or pull-request contributions (`opened_issue_or_pr`, only when M7 data exists). `READ` permission, presence in the repository list, and an organisation merely appearing in it are **not** evidence. No evidence → `unknown(relationship)`; a relationship is never `failed`, because absence cannot be proven. **Result per commit:** `ineligible(reason)` if any condition failed (fixed order `fork`, `email_not_linked`); else `uncertain(reasons)` — all unknown reasons — if any is unknown; else `eligible(basis)`. `ineligible` commits are excluded from projections and listed with their reason; `uncertain` commits are projected but flagged, and the projection is marked `uncertain` (info `eligibility_uncertain`). The relationship evidence is stored per repository (§7) and shown by `repos` and in the day drawer. Commits are deduplicated by SHA within a repo; `source_ref` = first ref reaching it via `git log --source`. |
| D5 | **Day assignment.** *Local* commits: author timestamp with its own UTC offset (`%aI`); the calendar date is the date in that offset (GitHub's documented rule), not UTC and not the viewer's zone; rewrites change the committer date, not the author date. Within a day, "last commit" = greatest author instant (UTC-normalised), ties by SHA. *Actual* days: the `date` GitHub returns, never recomputed. **Verified by experiment 5 (2026-12-06):** a commit's calendar square follows the date in the commit's *own* UTC offset, not UTC — a `2026-12-26T00:30:00+05:00` commit (= 25 Dec 19:30 UTC) appeared on 26 December, and a `2026-12-27T20:00:00−08:00` commit (= 28 Dec 04:00 UTC) appeared on 27 December. Reconciliation (M3.4) still cross-checks real data. |
| D6 | **Identity filter (local layer only).** A local commit is the user's only if its author e-mail (case-insensitive) is in `local.emails`. Others go to the `ignored.email` bucket, listed with counts per repo and never silently dropped. The actual layer needs no e-mail list. |
| D7 | **Merge commits (local layer).** Parsed (parent count > 1) and stored with `is_merge`. `local.count_merge_commits` defaults to **`true`** (user decision, 2026-12-06: a merge commit that GitHub displays is a contribution, so the local layer counts it too; `--no-merges` or `count_merge_commits = false` opts out). GitHub's treatment of merge commits is **verified by experiment 2 (2026-12-07)**: a `--no-ff` merge placed on a day that already held one commit raised that day from 1 to 2, and the side-branch commit did the same on its own day, so a merge is credited once, like any other commit. Reconciliation (M3.4) still cross-checks it on real data. No double-count risk: a merge commit on the remote default branch is `on_remote_default_branch` and therefore compared against the API count, never added to it. Squash merges rewrite history into one new commit dated at the merge: the projection models regular and rebase merges (commits keep author dates) and documents that squash merges break "pending commits count after merge". |
| D8 | **Local discovery.** Sources, in order: explicit `[[local.repo]]` paths; clones under `local.roots` found by a walk (depth `local.max_depth`, default 4; `ignore`-style pruning; symlinks not followed; nested repos not descended into; worktrees de-duplicated). The walk is **one-time and cached** (`contribmap discover`; D17); later runs re-check only cached paths unless `--rediscover`. The GitHub repository list (viewer's repositories and repositories seen in contributions) is used to **match** clones by normalised remote URL, to ignore irrelevant repos, and to report **repos known to GitHub but not cloned** (`not_cloned`). *The remote list does not say where clones live*, so the walk of the roots still happens once. Exclusions are config-only (`[[local.repo]] exclude=true`, `exclude_globs`); fork status, ownership and the user's relationship to a repository come from the matched GitHub repository (D4) and are *unknown* for an unmatched clone. |
| D9 | **Projection rules (the only place actual and local combine).** For a day `d`: `actual(d)` = GitHub's count (or none if the calendar does not cover `d`). **Per matched repository `r` and day `d`:** `api(r,d)` = `commitCount` from the API breakdown, available only when the breakdown is `Complete` for the window containing `d`; `local_on_default(r,d)`, `unpushed(r,d)`, `pending(r,d)` = local counts after the eligibility rules of D4 (`ineligible` commits excluded); and the scan state of `r` for `d` (D25a). **Raw numbers and derived arithmetic are stored side by side; a derived value never replaces its inputs.** `comparable(r,d)` holds only when the breakdown is `Complete` for `d`'s window, `r` is matched to a GitHub repository, `r`'s scan is `Complete` for `d`, and identity is known (`local.emails` non-empty). When comparable, `unreflected(r,d) = max(0, local_on_default(r,d) − api(r,d))` — a local commit that, by reachability alone, GitHub might be expected to show but has not (eligibility is not guaranteed — D4); otherwise it is `unknown` and the blockers are listed (`breakdown_incomplete`, `scan_incomplete`, `unmatched`, `identity_unknown`). The day figure is `unreflected(d) = Σ_r unreflected(r,d)` over comparable repositories, flagged `partial` (a lower bound) when any repository with local activity that day is not comparable. Netting is per repository, never over the day's totals, so one repository's surplus cannot hide another's shortfall; API commits in repositories that are not cloned are excluded from the comparison and reported as `not_cloned`. For display and `non_itemised`: `api_commits(d)` = Σ over all repositories in the breakdown, `unknown` unless the breakdown is `Complete`; `unpushed(d)`, `pending(d)` and `local_on_default(d)` = Σ_r. **If `d` > today:** `unreflected(d)` is projected (experiment 1, 2026-12-06: a future-dated commit renders as soon as it is pushed *provided its year already has a contribution tab*; a year that has not started has no tab at all, so 2027 contributions stay invisible until 1 January. The API agrees: the M1.2 verification run, 2026-12-07, found that a `to` 30 days ahead is accepted and the future days are returned with a count of 0, so a future day is `0` rather than absent and the projection has something to sit on top of. That window crossed into 2027, and the 2027 days came back too, so an all-zero 2027 calendar from the API is **not** evidence that the year is unavailable — it is the expected answer until 1 January, and it is exactly why `unreflected_future` exists). This term exists precisely to preview such a year.) **If `d` ≤ today:** `unreflected` is *not* projected; a comparable repository with a positive raw delta is reported as a mismatch (`mismatch_past`) because GitHub has had time to count it. `projected(d) = actual(d, or 0) + unpushed(d) + pending(d) [+ unreflected(d) if d > today]`, each term included only if enabled in `projection.include` (`unpushed`, `pending`, `unreflected_future`; default all three). A projection carries two flags: `uncertain` (it contains an `uncertain` commit, D4, or a level near a tie, D11) and `incomplete` (local data for `d` is incomplete — D25a — or `unreflected(d)` is partial: the true value may be higher, so the projection is a lower bound). If the actual layer is unavailable (`source = "local"`, or `source = "both"` with `allow_local_fallback` and no usable token or network): `projected(d) = local_on_default + unpushed + pending`, flagged `commits_only` (it excludes issues, pull requests, reviews and every other contribution type). A day whose `projected == actual` uses GitHub's level; any other day uses the projection model (D11). **API completeness,** per fetch window: the breakdown audit keeps the raw aggregates (`totalCommitContributions`, `totalRepositoriesWithContributedCommits`, `restrictedContributionsCount`), the enumerated totals and the limits hit, and the state is assigned in this fixed order — `Unknown` (aggregates not retrieved); `Truncated` (any limit hit — `maxRepositories` that could not be narrowed, page guard, page cap — **even if the totals happen to match**); `Complete` (enumerated commits and repositories equal the aggregates); `VisibilityLimited` (they differ and restricted contributions exist: `restrictedContributionsCount` > 0 or `hasAnyRestrictedContributions`); `Mismatch` (they differ, unexplained). Whether the aggregates are equal on real data, and what the restricted count includes, are confirmed at M1.2. Unless `Complete`, `api(r,d)`, `api_commits`, `non_itemised`, `unreflected` and `mismatch_past` are `unknown` for the window, no calculation assumes a missing repository contributed zero, and `breakdown_incomplete` is raised with the state and reason. A projection is an **estimate**, never a guarantee (D4). |
| D10 | **Grid.** Actual days are laid out from the calendar weeks GitHub returns (dates and order as returned). Days the calendar does not cover (future days, `source = "local"`) use the fallback `YearGrid`: Sunday-first rows, column 0 = the week containing 1 January, cells before 1 January blank. **Corrected at M1.3 (2026-12-07):** the width is not bounded by 53. A year needs `ceil((weekday index of 1 January + days in the year) / 7)` columns, which is 53 for 2026 and 2027 but **54 for 2028** — a leap year starting on a Saturday, where column 0 holds only 1 January. The terminal renderer must cope with 54 columns (108 cells at two characters each). The plan's text starts on the **first Sunday of the year** (2027-01-03), so it begins in **column 1** (column 0 holds only 2027-01-01 and 2027-01-02); earlier ad-hoc charts drew it as column 0 — **tell the user at M0.2**. A test (M1.3) asserts the API grid equals the fallback grid on a recorded real calendar; a mismatch is recorded in `docs/decisions.md` and the API structure wins. |
| D11 | **Levels.** *Actual:* GitHub's `contributionLevel` (`NONE`, `FIRST_QUARTILE` … `FOURTH_QUARTILE`) and `color`, shown as returned. *Projected:* a `LevelModel`. The schema's enum descriptions say the levels are **quartiles of days** ("Lowest 25% of days of contributions"), so the default model is `ActiveDayQuartiles` with parameters `window` (calendar-year range vs trailing 365 days), `outlier_trim` (none / 1.5·IQR) and `ties` (how days equal to a cut-off are assigned). `contribmap calibrate` measures how well a candidate model reproduces the levels GitHub **already displayed** on past days; it does not validate, or reverse-engineer, GitHub's algorithm. Procedure: (1) the chronological split is fixed **before any selection** — the earliest 70 % of the past active days (by date) are *training*, the rest *holdout* (holdout is unavailable below 40 active days); (2) model family **and** parameters are selected on training days only; (3) that selection is scored on the holdout days → **holdout fit %** (cut-offs are computed from counts alone, never from GitHub's level labels, so using the whole window's counts is not leakage); (4) separately the selection is repeated on all past active days — this is the model used for projections, and its **historical fit %** is an in-sample diagnostic. The holdout fit describes the selection *procedure*, not the final model. Each fit is reported with its number of active days (`n_train`, `n_holdout`, `n_historical`), and the model name and all figures are shown beside every projection. A high fit is **not proof of future reliability**: a future year whose population differs from the past (the plan's 135 tied maximum days) is settled only by experiment 4, and GitHub's actual levels stay authoritative. **Level population:** the `LevelContext` holds exactly one entry per calendar date of the model window; its value is the day's `projected_count` (D9), which equals the actual count when no local-only term applies; a future date that the calendar lists as 0 and that has no projection stays one entry at 0 — never a second entry, never both a zero and a projected value; zero days never affect active-day models. `calibrate` builds its population from actual counts only. `QuartersOfMax` (`level = ceil(4·n / max_eff)`, tables in Appendix A.3) stays selectable as a *low-confidence* legacy model. When the chart has many days tied at the same count (as the commit-art plan does) tie handling is **verified by experiment 4 (2026-12-07)**: 135 days tied at 12 commits all received one level, and 30 days tied at 7 likewise, so ties resolve consistently and a degenerate population renders as solid glyphs. The *position* of the cut-offs for intermediate counts is still measured empirically by `calibrate`, and projections near ties are marked `uncertain` only where the rule has not been observed. **Warnings:** `projection_unreliable` is raised when the historical fit is below `projection.min_fit` (default 0.9, user-tunable) **or** a holdout fit exists and is below it — both must pass when both exist — and when fewer than 20 active days exist (`insufficient_data`); `projection_extrapolated` is raised when the projected population is unlike the calibration population: any projected count above the highest count among the calibration's active days, more days tied at the projected maximum than the largest tie group in the calibration days, or fewer than 40 calibration active days (the 135-day plan triggers it until experiment 4 settles tie handling). |
| D12 | **Colours.** Actual cells use the colour string GitHub returned. Projected, plan and diff cells use the configurable `[palette]` (dark defaults L0 `#151b23`, L1 `#033a16`, L2 `#196c2e`, L3 `#2ea043`, L4 `#56d364` — **unverified**; M1 may replace them with the observed colours from the calendar). Projected cells are always visually distinct from actual cells (hatch pattern in the GUI, marker glyph in the terminal). Text-day marking never relies on colour alone. |
| D13 | **Target vs level.** `target_contributions` is a number the user picks: the daily contribution count they want on each text day. GitHub's level is a separate, relative quantity. Every report shows **both** and never claims that reaching the target guarantees a level. Two statuses per text day: `target_status` (count vs target) and `level_status` (actual or projected level vs `FOURTH_QUARTILE`). Warning ids (D13a): `text_missing` (critical: a past or current text day with actual < target), `text_level_lost` (critical: a past text day whose actual level is not `FOURTH_QUARTILE`), `text_short_projected` (warning), `text_level_at_risk` (warning: projected level below top), `above_target` (warning: any day above the target — it can change the cut-offs), `stray` (info: activity on a non-plan day), `contrast` (warning: non-text day at level ≥ `contrast_warn_level`, default 3, actual if known else projected), `plan_background_mismatch` (info), `future_unreflected` (info), `mismatch_past` (warning: local on-default > API commits on a past day, only when the breakdown is `Complete`), `not_cloned` (info), `ignored_email` (info), `stale_data` (warning), `actual_unavailable` (warning), `projection_unreliable` (warning, D11), `projection_extrapolated` (warning, D11), `breakdown_incomplete` (warning: the API's per-repository commit breakdown is `Truncated`, `VisibilityLimited`, `Mismatch` or `Unknown` for some window, so repository-level figures and the non-itemised remainder are unknown there; the state and reason are shown), `scan_incomplete` (warning: a matched repository's local scan failed, timed out or is only partial — for example a shallow clone — or the discovery walk could not read a directory, so local and projected figures for the affected dates are lower bounds, D25a), `eligibility_uncertain` (info: projected commits whose eligibility cannot be established — no relationship evidence, unverifiable `gh-pages` condition, unmatched repository — D4), `token_scope` (warning: a classic token lacks `repo` or `read:user`, or GitHub refused a field with a permission error, so private repositories or contributions may be missing; info when a classic token carries broader scopes than needed, or when repositories seen in contributions belong to an owner a fine-grained token does not cover). `contribmap check` exits 3 on any critical; `--strict` also on warnings. **Degraded inputs:** every warning and status records which layers it `depends_on` (`actual`, `local`, `projection`); one that depends on stale actual data carries `stale: true`, one that depends on an incomplete scan (D25a) carries `local_incomplete: true`, one that depends on an incomplete API breakdown carries `breakdown_incomplete: true`. Such a result is never treated as a reliable failure or pass: `check` reports it as `unknown (stale | scan_incomplete | breakdown_incomplete)` (D23); `check --require-fresh` also bypasses the TTL. |
| D14 | **Query definitions.** *Text day*: a day in the plan with role `text`. *Latest text day with contributions* = the chronologically last text day (any date) whose actual count (or, absent that, projected count) is ≥ 1. *Next text day needing contributions* = the first text day on or after today whose count is below target. *Last commit on a day* = local layer, per D5; days or repos without a local clone show the API's day-level commit counts only and say so. *Repo-wise distribution* is **commit-only** by construction (the API and the local scan both attribute commits) and is labelled "commit contributions" everywhere. The agent states these interpretations to the user at M0.2 (A4). |
| D15 | **JSON contract.** Every machine-readable output carries `"schema_version": 1`, `generated_at`/`actual_fetched_at`, and a **provenance class for every numeric field**. Classes: `github` (returned by GitHub, as returned), `local` (found in a clone), `projection` (computed by D9/D11), `derived` (a statistic computed from other fields; it names its inputs and is as weak as its weakest input — any projected input makes it projection-based), `config` (a user setting such as the target) and `meta` (versions, counts of warnings or repositories, ages, durations). The classification is explicit and enforceable: numbers inside a layer container (`actual`, `api`, `local`, `projected`) take that container's class; every other number is either a `Stat { value, provenance, from }` wrapper (all summary statistics) or listed in the `FIELD_PROVENANCE` registry (JSON path pattern → class, in `contribmap-core`). A recursive contract test serialises every report and API payload and fails on a numeric path with no class and on a registry entry that matches nothing (M3.6, M5.3). CLI text labels projected numbers as *projected*; the GUI renders a provenance badge wherever a projected or derived number appears (M6). Maps use `BTreeMap`; lists are sorted (commits by author instant then SHA; repos by display name then path); output is byte-for-byte deterministic for equal inputs. Breaking a JSON shape after v1.0.0 requires a `schema_version` bump. |
| D16 | **Config.** TOML. Lookup order: `--config <file>`, `./contribmap.toml` (git-ignored), then the OS config dir. Precedence: flag > environment (`CONTRIBMAP_*`) > file > default. Top level: `source` (`"both"` default, `"github"`, `"local"`), `year`, `plan`, `target_contributions`, `contrast_warn_level`, `redact`. `[github]`: `login` (verified against the token's viewer), `token_source` (`"env"` or `"gh"`), `allow_local_fallback` (default `false`), `api_cache_ttl_minutes` (current year, default 30), `past_year_ttl_hours` (default 24), `request_timeout_secs` (default 20). `[local]`: `emails`, `roots`, `max_depth`, `[[local.repo]]` (`path`, `exclude`, `pages_site`), `exclude_globs`, `count_merge_commits`, `extra_projection_branches`, `git_timeout_secs`, `jobs`. `[projection]`: `model`, `include`, `min_fit`. `[palette]`, `[server]` (`port`, `open`). Unknown keys are an error with the key name. In `source = "both"` without a usable token, or when GitHub is unreachable and no usable cache exists, the tool **fails with exit 4** and instructions; it never falls back to local-only on its own. The fallback is opt-in (`[github] allow_local_fallback = true` or `--allow-local-fallback`); when used, every output carries an `actual_unavailable` banner (terminal header line, JSON `actual_available: false`, GUI banner) and `commits_only` labelling. |
| D17 | **Caches.** (a) *API response cache:* key = (viewer node id, `from`, `to`, query-set version, credential fingerprint, token kind and observed scopes) — the credential fingerprint is a truncated SHA-256 over a per-install random salt and the token, so two different tokens of one user never share entries and the token itself is never stored; stores the raw response, `fetched_at`, request count; TTL per D16; `--refresh` and `POST /api/refresh` bypass it; on network or rate-limit failure the last response is served **marked `stale` with its age** and a warning, never silently; on authentication failure nothing stale is served for another viewer. Files live in the OS cache dir with user-only permissions and may contain private repository names; `contribmap cache clear` removes them. (b) *Local scan cache:* parsed, unfiltered commit records per repo, keyed by repo path + a validation fingerprint of everything the stored records depend on (scanned refs and their symbolic targets, shallow state, grafts, the default branch that was decided, classification inputs, git and parser versions — M2.7; **amended in M8.2**: HEAD, the root commits, the replacement refs and the remote URLs were removed because none of them is an input to what is gathered — see `performance.md`); filters, plan and models are applied after the cache. (c) *Discovery cache:* path map (normalised remote URL → local paths). `--no-cache` bypasses (a) and (b); a cache that fails to parse is discarded, never fatal. |
| D18 | **Server security.** Binds `127.0.0.1` only. Per-run random token (≥128 bits, OS RNG) printed in the start-up URL as a **URL fragment**: `http://127.0.0.1:<port>/#t=<token>`. Fragments are not sent in HTTP requests, so the token never appears in a request line, server log or `Referer`; the SPA reads `location.hash`, keeps the token in memory, and clears the fragment with `history.replaceState`. Every `/api` request needs `Authorization: Bearer <token>` (constant-time compare). Static assets need no token. Reject requests whose `Host` is not `127.0.0.1:<port>` or `localhost:<port>` (DNS-rebinding defence); reject non-GET requests whose `Origin` is present and not the server's own. No CORS headers. `Cache-Control: no-store` on API; `Content-Security-Policy: default-src 'self'` and `X-Content-Type-Options: nosniff` on assets. API is read-only except `POST /api/rescan` (local scan; writes only the cache) and `POST /api/refresh` (re-fetches GitHub data; writes only the cache). |
| D19 | **GUI scope.** A local web app served by `contribmap serve` (browser tab), not a hosted site and not (in the MVP) a Tauri/desktop shell or a TUI. Default view = the plan year only. The server computes all levels, projections and warnings; the SPA renders. Tauri, ratatui TUI, and a commit re-dating helper are in Appendix C. |
| D20 | **UI embedding and build order.** `web/dist/` is git-ignored except `web/dist/.gitkeep`, so `cargo build` compiles on a fresh clone (the embedded UI is then a placeholder page). Release builds require `npm --prefix web ci && npm --prefix web run build` first. `contribmap-cli` default features = `["gui"]`; `--no-default-features` builds a CLI without the server. |
| D21 | **GitHub access (core).** GraphQL only, to `https://api.github.com/graphql` (override only in test builds). Token from env `CONTRIBMAP_GITHUB_TOKEN` or `gh auth token` (A7). **Scopes:** the docs say contributions in private and internal repositories are included only with the `read:user` scope, and `restrictedContributionsCount` is non-zero only if the user shares private contribution counts. **Decided (A7, confirmed 2026-12-07): a read-only fine-grained personal access token, with no classic fallback — the owner declined it. If `github verify` (M1.2) shows the fine-grained token cannot do the job, the gap is recorded and the tool reports what it cannot see rather than reaching for a token with write access.** The user wants private repositories visible. *Fine-grained setup (the user creates it):* resource owner = the user's account; repository access = all repositories; read-only repository permissions only (Metadata: read, which is always granted, and Contents: read) and no write permissions; an expiry; used for this tool only. *Documented limits (GitHub's PAT documentation):* a fine-grained token has a single resource owner, so repositories owned by an organisation need another token or the classic fallback; it cannot be used on repositories where the user is only an outside or repository collaborator; an organisation's token may need owner approval and reads only public resources until approved. *Unverified:* whether the calendar and per-repository contribution fields (`contributionsCollection`, `commitContributionsByRepository`, the viewer's `repositories`) work with a fine-grained token and return private repositories; M1.2 probes exactly this and ends with a `token sufficient: yes | partial | no` verdict. *Classic fallback (declined by the owner, 2026-12-07 — recorded here so the reasoning survives):* scopes `read:user` + `repo`. The calendar *total* depends on the profile's private-contribution setting (A11), not on `repo`; `repo` is what lets the tool name and attribute private repositories. A classic `repo` token can *write* to private repositories, so for **either** token type the tool (a) sends only GraphQL **queries** — the client rejects any operation that is not a query before sending (tested); (b) never stores or logs the token; (c) infers the token kind from its prefix (`github_pat_` fine-grained, `ghp_` classic, otherwise unknown) for messages only, and for classic tokens reports the scopes from `X-OAuth-Scopes` when GitHub sends it, raising `token_scope` when `repo` or `read:user` is missing and an info note when scopes are broader than needed; (d) advises a dedicated token with an expiry, authorised for any organisation that enforces SAML SSO (otherwise those repositories are missing). Queries use only the fields in §7. Requests time out (D16), retry with backoff on 5xx and secondary rate limits (max 3), honour `Retry-After`/reset times, and surface `Unauthorized`, `MissingScope` (forbidden), `RateLimited`, `Network`, `SchemaMismatch` and `PartialData` as distinct errors. **Measured by the M1.2 verification run (2026-12-07, `docs/github_verification.md`):** a fine-grained token with all repositories and `Contents: read` reaches the calendar, the breakdown, the repository list and every relationship field, and sends **no `X-OAuth-Scopes` header**. The largest accepted `from`–`to` span is **366 days** (365 and 366 accepted; 400 and 2 years rejected with *"must not exceed 1 year"*). A `to` 30 days in the future is accepted and **the future days are returned, each with a count of 0**. `maxRepositories` **100** is accepted (only 12 were available, so truncation was not observed). `occurredAt` is a timestamp and `commitCount` a number; `contributionLevel` values seen were `FIRST_QUARTILE`, `SECOND_QUARTILE`, `FOURTH_QUARTILE`, `NONE`. Windows are therefore **≤ 366 days** and `maxRepositories` **≤ 100**; the minimal scope set was not isolated, so the token's shape stays as recorded in A7. |
| D22 | **Versioning.** SemVer. One version in `[workspace.package].version`, inherited by all crates. Starts at `0.0.0`; bumped only in the last implementation sub-milestone of a tag-point milestone (commit `chore(release): bump version to X.Y.Z`), so a tag, `Cargo.toml`, `contribmap --version` and the `CHANGELOG.md` heading agree. Development builds between tags report the last released version. Pre-1.0: a minor bump may break config keys, flags or JSON; a patch bump never does. From 1.0.0: SemVer applies to CLI flags/exit codes, config keys, API routes and `schema_version`. Tag table in §5. |
| D23 | **Exit codes.** `0` success; `1` runtime error; `2` usage/config error; `3` `check` found critical warnings (or warnings with `--strict`); `4` GitHub authentication, scope or network failure when `source` requires the actual layer — and `check` when a decision depends on degraded input — stale actual data, an incomplete local scan or an incomplete API breakdown (D13, D25a). Precedence for `check`: **3** if any critical is *definite* (independent of degraded input), else **4** if any decision is unknown, else **0** (with `--strict`, definite warnings count like criticals). Errors go to stderr, reports to stdout; `--json` output is stdout-only and never mixed with human text. |
| D24 | **Redaction.** `--redact` (CLI) and `redact = true` (config) apply one `Redactor` at serialisation to every outgoing string class: repository names, paths and URLs (local, remote and API), remote URLs, the GitHub login and repository owners, branch/ref/tag names, author names and e-mail addresses, commit subjects, and error messages (errors are built from redacted components or pass through the redactor) — in terminal output, `--json`, exports, `--verbose` logs and every API route and GUI payload. Replacement = stable short salted hashes (per-install salt), so redacted outputs can still be compared with each other. Verification is by a leak test (M3.6, M4.5, M5.3, M8.3) over a fixture full of distinctive identifiers, run against stdout, stderr and every serialised payload, including URL-encoded and path-separator variants. |
| D25 | **Concurrency and limits.** Local: `jobs` default = min(CPU cores, 8) repos in parallel; a repo that times out or errors is reported in `scan_errors` and skipped, never fatal. GitHub: windows are fetched sequentially (at most 2 requests in flight), within the verified span and rate limit; remaining quota is shown by `contribmap github verify` and in `--verbose` output. Scan and fetch progress goes to stderr. **(a) Scan completeness:** every scanned repository ends with a `ScanCompleteness` — `Complete`; `Partial { complete_from, reason }` for a shallow clone (the shallow file, not `--is-shallow-repository` since M8.2 — git decides shallowness by that file too; `complete_from` = the latest committer date among the shallow-boundary commits, so dates before it are incomplete); or `Failed(reason)` for a timeout, an unreadable repository or a git error (the whole range is incomplete). A discovery walk that could not read a directory records a `walk_error` and makes the local layer partial overall, because an unread directory may hold a clone. A date is *locally complete* only when every included repository is `Complete` for it and there are no walk errors. For any other date every local-derived number (`local`, `unpushed`, `pending`, `unreflected`, `projected`) is a **lower bound** (`incomplete`), the `scan_incomplete` warning is raised, and statuses that rely on the *absence* of local activity (`above_target`, `contrast`, `stray`, future `text_short_projected`) are `unknown`. `Failed` and `Partial` scans are never cached (D17b). |
| D26 | **Source modes.** `both` (default; requires GitHub — without a usable token or reachable API and no usable cache it fails with exit 4, and it falls back to local-only **only** with `allow_local_fallback` / `--allow-local-fallback`, in which case every output carries an `actual_unavailable` banner and `commits_only` labelling), `github` (no local scan, no clones needed — repo-wise detail comes from the API), `local` (no network at all; commits only, labelled `commits_only`). Every report states the mode and which layers contributed. |
| D27 | **Privacy statement (to be reproduced in README, `--help` and the GUI "About").** With the GitHub layer enabled the tool sends the user's token and GraphQL queries (account identity, date ranges, repository and contribution fields) to `api.github.com` and nothing else, nowhere else. Retrieved data is processed on this machine and cached locally (D17), including private repository names the token can see; the cache can be cleared with `contribmap cache clear`. The tool collects no analytics and makes no other external requests. With `source = "local"` it makes no network requests at all. The token is never stored or logged by the tool. |
| D28 | **Discrepancies and cautions to tell the user at M0.2:** (a) D10 grid column offset; (b) the unverified GitHub behaviours that remain (span limit, token scopes, palette hex codes); the future-date, merge-commit, tie and time-zone results were measured at M1.1 and are facts; (c) D13/D14 interpretations; (d) squash-merge limitation (D7); (e) the token plan: read-only fine-grained only (limits: one resource owner, no collaborator repositories, organisation approval), the classic `read:user` + `repo` fallback declined by the owner (2026-12-07), and the mitigations in D21 that stay in place regardless; (f) the remote list does not locate clones, so one cached walk of the roots remains (D8); (g) commit-only attribution: issues, pull requests, reviews and private activity appear only as the "not itemised" remainder of a day unless optional M7 is built. |

## Recorded toolchain

| Item | Value | Recorded |
|---|---|---|
| Rust toolchain | `1.99.1` (pinned in `rust-toolchain.toml`, installed with `rustfmt` and `clippy`) | 2026-12-06 |
| Minimum tested git | `2.55.0.windows.3` | 2026-12-06 |

The toolchain is pinned to an exact release rather than the `stable` channel so
that a local `rustup update` cannot change what `cargo fmt --check` and
`cargo clippy -D warnings` accept. CI installs the same version from
`rust-toolchain.toml` (M0.3).

## Recorded decisions

### 2026-12-06 — Local builds use the GNU toolchain, not MSVC

**Decision.** The gate on the development machine runs under
`1.99.1-x86_64-pc-windows-gnu`; `rust-toolchain.toml` still pins the
version-only channel `1.99.1`, so CI resolves the MSVC build of the same release
on `windows-latest`.

**Reason.** The machine has no MSVC C++ linker: `link.exe` is absent, there is
no Windows SDK and no Visual Studio Build Tools installation (the
`Microsoft Visual Studio\2022` directory is empty). `rustc` therefore fails at
the first build-script link. MSYS2 is installed, and the GNU toolchain ships its
own mingw runtime, so it builds without any further system package.

**Consequences.** `cargo build` in a plain shell selects the MSVC build of
`1.99.1`, because a version-only channel resolves to the host triple. Resolved
by a **rustup directory override** rather than by changing the committed file:

```sh
rustup override set 1.99.1-x86_64-pc-windows-gnu   # in this repository
```

Plain `cargo` now works here, other projects are unaffected, nothing
host-specific enters git, and the override is reversed with
`rustup override unset` if MSVC is ever installed.

**Evidence for the choice.** The whole planned dependency stack — `ureq` 3 with
`rustls` and `aws-lc-rs`, `axum` 0.8, `tokio` 1.54, `rust-embed` 8 — was built
and linked under this toolchain before deciding, so the choice rests on a
measurement rather than on the target's reputation. CI builds MSVC on
`windows-latest` from M0.3, so both toolchains are exercised.

## Recorded inputs (M0.2)

Answers given on 2026-12-06. Personal values (e-mail addresses, local paths, the
GitHub login) live only in the git-ignored `contribmap.toml` and are deliberately
not repeated in this file.

| Ask | Answer |
|---|---|
| A0 | No deadline. No milestone is compressed, and M7 stays optional on its own merits. |
| A1 | Name stays `contribmap`. Licence: dual **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in `[workspace.package]`). A GitHub remote exists and is already configured as `origin`, so CI, compare links and the release workflow are live rather than inert. |
| A2 | One author address only; recorded in the local config. |
| A3 | Root `D:/Web Dev Projects` (46 clones at depth ≤ 4), plus one explicit repository outside it, recorded as `[[local.repo]]` in the local config. One-time walk consented. |
| A4 | The plan is `plans/commit_dates_2027.txt` alone: 135 text days, no background days. The two CSV files were visualisation experiments and are not used. Target 12, treated as a runtime setting (`--target`, GUI selector), applied uniformly to every text day. |
| A5 | Windows 11 (10.0.26200), Git Bash in VS Code, git 2.55.0, Node 22.23.4 / npm 10.9.9, `gh` not installed — so `token_source = "env"`. |

Further decisions taken with the answers:

- **`count_merge_commits` defaults to `true`** (D7, updated in the plan on the
  same date). Experiment 2 has not been run, so an over-count can only be caught
  by reconciliation.
- **Experiment 4 uses four uniform variants** — `7x30`, `12x30`, `12x135`,
  `7x135` — dated from the day list, run in ascending order on the real account
  with a public throwaway repository, deleting and verifying between runs.
- **Cautions D28 (a)–(g) were stated in plain words** before this milestone: the
  grid column offset, the unverified GitHub behaviours, the target-versus-level
  distinction, the squash-merge limitation, the token plan, the one-time
  discovery walk, and commit-only attribution. No objection was recorded.


### 2026-12-06 — Generator gained `--variant` and `--dates`

**Decision.** `make_experiment_repos` takes `--variant <7x30|12x30|7x135|12x135>`
and `--dates <file>` in addition to the planned `--experiment`, `--out`,
`--start` and `--email`.

**Reason.** Experiment 4 now runs four uniform populations dated from the first
N dates of the user's day list, replacing the plan's original variants A and B.
The generator needs the day list and the variant to build them, and `--start`
stays for experiments 1, 2, 3 and 5.

### 2026-12-06 — `experiment_generator` tests the library, not the example binary

**Decision.** `crates/contribmap-testkit/tests/experiment_generator.rs` calls
`experiment::generate` directly instead of spawning the `make_experiment_repos`
example.

**Reason.** Spawning the example from inside `cargo test` starts a second
`cargo`, which competes for the build lock held by the running test harness.
The library function is the same code path the example calls; the example adds
only argument parsing.

### 2026-12-06 — The plan file itself is not tracked

**Decision.** `implementation.md` and `commit_dates_2027.txt` are git-ignored by
the owner's choice, so tracker updates and the plan's own history stay out of
the repository. `.gitignore` also excludes the real `contribmap.toml` and
`plans/`.

**Reason.** Owner preference, stated before M0.1. §5 assumes `implementation.md`
is committed; it is not, so an `M<n>.CL` commit contains only `CHANGELOG.md`.


## Recorded inputs (M1.1)

Answers given on 2026-12-07, before the credential code was written.

| Ask | Answer |
|---|---|
| A6 | All five experiments were performed by the owner on their own accounts. They are recorded verbatim under *Recorded experiments* below, which opens with a status table. |
| A7 | Source: **`CONTRIBMAP_GITHUB_TOKEN`**. Plan: **a read-only fine-grained personal access token, and only that** — the classic `read:user` + `repo` fallback is declined. |
| A11 | The login is recorded in the git-ignored local config and is not repeated here. **Private contributions are enabled** on the profile. |

**A7 changes D21.** The decision had kept a classic token in reserve. Applied to
the plan on the same date: D21, the A7 row, D28(e), the §9 token table, the risk
table and M1.2's 🛑 step now say "fine-grained only", and the classic option is
kept as reasoning rather than as a plan. **Consequence:** if `github verify`
(M1.2) cannot reach the calendar or private repositories with a fine-grained
token, there is no second token to try. The gap is recorded, and every output
that depends on it is labelled instead of quietly short.

**A11 matters for reading a total.** With private contributions enabled, a day's
calendar total can exceed the sum of the per-repository commits the token can
see. That difference is the "not itemised" remainder, not a bug and not a
missing repository.


## Recorded experiments

Results are recorded verbatim with the observation date as they arrive; M1.1 has
applied them to the code. Every entry below was performed by the owner on a real
GitHub account. None is an agent inference, and none was reconstructed after the
fact.

| Experiment | Question | Outcome | Observed |
|---|---|---|---|
| 1 | Does a future-dated commit appear on the graph? | Yes, but only inside a year that already has a contribution tab | 2026-12-06 |
| 2 | Are merge commits counted? | Yes, once, exactly like any other commit | 2026-12-07 |
| 3 | Does a squash merge change anything? | Not run — the owner does not squash | — |
| 4 | How do ties resolve in levels? | Consistently, at 7 and 12 per day and over 30 and 135 days | 2026-12-07 |
| 5 | Which date does a commit's square follow? | The date in the commit's own UTC offset, never UTC | 2026-12-06 |


### Experiment 5 — calendar date versus commit time zone (2026-12-06)

Three commits pushed to a public throwaway repository on the owner's account,
dated 25–27 December 2026, with offsets chosen so that the local date and the UTC
date disagree for two of them.

| Commit | UTC instant | Square it appeared on |
|---|---|---|
| `2026-12-25T23:30:00+05:00` | 25 Dec 18:30Z | **25 Dec** |
| `2026-12-26T00:30:00+05:00` | 25 Dec 19:30Z | **26 Dec** |
| `2026-12-27T20:00:00−08:00` | 28 Dec 04:00Z | **27 Dec** |

**Result.** One contribution on each of 25, 26 and 27 December. The square
follows the date in the commit's own UTC offset; UTC is not used.

**Applied.** D5 updated: the offset rule is no longer labelled unverified.

### Experiment 1 — future-dated commit (2026-12-06, partial)

The same three commits are dated 25–27 December 2026, still in the future, and
they rendered immediately on refresh. The first attempt dated them in 2027 and
produced no squares at all: a year that has not started has no contribution tab.

**Result.** A future date renders as soon as it is pushed, but only inside a year
that already has a tab. 2027 contributions stay invisible until 1 January 2027.

**Applied.** D9 updated. Consequence: experiment 4 cannot be measured before
1 January 2027 unless it is dated in a year that has a tab *and* no other
activity — which on the owner's account no year satisfies.

### Experiment 4 — ties and levels (2026-12-07)

Run on the throwaway account, all commits authored with its verified address and
pushed to public repositories.

| Variant | Shape | Result |
|---|---|---|
| `7x30` | 210 commits, 7 on each of 30 days (3 Jan – 29 Mar 2026) | **all 30 squares one colour** |
| `12x135` | 1,620 commits, 12 on each of 135 days | **all squares one colour**; the rendered grid reproduced the plan's glyphs cell for cell |
| `1x230` | 230 commits, one on each non-text day, added alongside `12x135` | glyphs remained legible against the full background year; the exact level of the background days was not recorded |

**Result.** Ties resolve consistently, at both 7 and 12 commits per day and at
both 30 and 135 days. The 135-day art will render as solid glyphs rather than a
patchwork, and a busy background year does not dim them.

**Applied.** The `ActiveDayQuartiles` tie rule is no longer an open risk for the
plan's degenerate population (D11). `contrast_warn_level` stays at 3 pending the
background's measured shade.

### Deleting a repository clears its contributions (2026-12-07)

The `7x30` repository was deleted and its 210 contributions disappeared from the
graph before the next variant was pushed.

**Result.** Deletion does clear contributions, so the delete-and-verify cycle in
`docs/experiments.md` is a usable reset between variants.

### Experiment 2 — merge commits (2026-12-07)

A `--no-ff` merge dated 2026-12-31 was pushed to a public repository alongside a
side-branch commit dated 2026-12-28. Both days already held one contribution
from the background repository, so the count was readable without an empty day.

| Day | Before | After |
|---|---|---|
| 2026-12-28 — side-branch commit | 1 | **2** |
| 2026-12-31 — merge commit | 1 | **2** |

**Result.** A merge commit is credited once, exactly like any other commit. The
28th is the control: it proves the push landed and a branch commit is counted,
so the 31st rising to 2 isolates the merge itself.

**Applied.** `count_merge_commits` stays `true`, now on evidence rather than on
instruction. D7's *unverified* label is removed.

### Experiment 3 — squash merge (not run, not applicable)

The owner does not squash. The limitation stays documented in D7; nothing is
measured.

### 2026-12-07 — Network-surface allow and deny lists (M0.3)

**Permitted outbound client:** `ureq`, with its `rustls` stack. Exactly one
family is allowed; a second one fails the build.

**Permitted hosts:** `api.github.com` for GitHub, plus `127.0.0.1` and
`localhost` for the embedded server. Nothing else may appear as a URL literal in
non-test code.

**Permitted local-server stack:** `axum`, `hyper`, `tower`, `tower-http`. These
are an HTTP *server* and are not counted as an outbound client family.

**Denied:** `reqwest`, `hyper-tls`, `native-tls`, `isahc`, `curl`, `surf`,
`attohttpc`, `minreq`, `awc`, `hreq`.

**Enforcement:** `scripts/network-surface.sh`, called by the `network-surface`
job and runnable by hand. It checks the crate tree, the default feature set
(`test-support` must be off) and the host literals, and it runs
`--self-test` first so a passing run cannot be a scanner that never matches
anything. A deliberate exemption is written on the line itself as
`// network-surface: allow <reason>`, which keeps it visible in review.

From M1.2 the tree contains exactly **one** outbound client family, `ureq`, and
the check asserts that count rather than reporting zero.

### 2026-12-07 — Token handling (M1.1)

**Shape.** `contribmap_core::github::auth` owns the whole credential path.
`resolve(source, env, gh)` reads `CONTRIBMAP_GITHUB_TOKEN` first and falls back to
`gh auth token` only when `token_source = "gh"`; an exported token therefore wins
even for a `gh` configuration, so one token can be tried without editing the
file. The result is a `Token { secret, kind, origin }`.

**`Secret` is deliberately awkward.** No `Display`, no `Clone`, a `Debug` that
prints `Secret(<redacted>)`, and a `Drop` that zeroises the bytes. Exactly one
copy exists inside the tool, and the only way to reach it is `expose()`, which
has two call sites: the `Authorization` header at M1.2 and the tests.

**Zeroisation uses the `zeroize` crate.** `unsafe_code` is forbidden workspace
wide, so a hand-written wipe is impossible. The dependency is small, widely
audited, and confined to this one type. Copies the operating system makes — the
environment block, a child's pipe — are outside the tool's reach and are not
claimed to be wiped.

**Redaction matches prefixed tokens only** (`github_pat_`, `ghp_`, `gho_`,
`ghu_`, `ghs_`, `ghr_`). A bare 40-character hexadecimal string is *not*
redacted, because a git object id looks exactly the same and redacting those
would corrupt ordinary messages. Redaction is applied to text that comes from
outside the process: `gh`'s stderr today, server responses at M1.2.

**`gh` is a trait, not a call.** `Gh` has one method; `ProcessGh` spawns a child
with an argument array (never a shell string), stdin closed, both pipes drained
on their own threads, and a 10-second limit (`GH_TIMEOUT`) after which the child
is killed. The trait is what lets the tests run a stub script instead of
requiring `gh` to be installed, and what makes the timeout testable in
milliseconds.

**Errors.** `GithubError::NoToken` means no token was found where the
configuration said to look, and its message carries the instructions for
creating one. `GithubError::GhFailed` means `gh` was consulted and did not
deliver — it could not be run, exited non-zero, timed out, or printed nothing —
and its detail is redacted before it is stored. The rest of the D21 taxonomy
(`Unauthorized`, `MissingScope`, `RateLimited`, `Network`, `SchemaMismatch`,
`PartialData`) arrives with the client at M1.2, which is the first milestone that
can observe it.

**Testing without a real `gh`.** `contribmap_testkit::gh::GhStub` writes a
payload file and a two-line script that prints it, and reports how to run it:
`/bin/sh <script>` on Unix, `cmd /C <script>` on Windows. The payload is a file
rather than text quoted into the script so that no test string has to survive
shell quoting on two platforms. `contribmap-core` gained `contribmap-testkit` as
a dev-dependency for this; the edge is one-way and absent from the shipped
binary.

### 2026-12-07 — The GraphQL client and `github verify` (M1.2)

**Transport.** `ureq` 3.6 with rustls and aws-lc-rs — the single outbound client
family the network-surface check now asserts. One agent per client, global
timeout from `[github] request_timeout_secs` (20 s by default, D16).

**Statuses are read, not thrown.** The agent is built with
`http_status_as_error(false)`, because the body of a 403 is how GitHub says
*why* it refused, and `Error::StatusCode` would discard it.

**Query-only, enforced before the network.** `ensure_query` looks at the first
word of a document after any `#` comments; anything that is not `query` is
refused with `GithubError::NotAQuery`. The test sends a mutation, a
subscription and a bare `{ ... }` shorthand to a counting fake server and
asserts that zero requests arrived. Shorthand is refused too: an explicit
`query` is the only form that cannot be confused with anything else.

**Error mapping** (D21, one variant per thing the user must do):

| What happened | Variant |
|---|---|
| 401 | `Unauthorized` |
| 403 with `Retry-After` or `x-ratelimit-remaining: 0` | `RateLimited` (retried) |
| 403 otherwise | `MissingScope` |
| 429 | `RateLimited` (retried) |
| 5xx | retried, then `Network` |
| GraphQL error of type `RATE_LIMITED` / `FORBIDDEN` | `RateLimited` / `MissingScope` |
| GraphQL errors *with* data | `PartialData` |
| GraphQL errors *without* data | `GraphQl` |
| a field the query asked for is absent or mistyped | `SchemaMismatch` |

`GraphQl` is the one variant beyond D21's six. The plan's `PartialData`
describes the case where data arrived *and* errors did; folding a total failure
into it would lose the distinction between "some of this is missing" and "none
of this was answered".

**Retries.** Three attempts in total, 200 ms doubling, `Retry-After` honoured
when GitHub sends one and capped at 30 s — a limit that resets in an hour is a
report, not a wait. `401` and `403` are never retried: they are answers.

**The fake server.** `contribmap_testkit::fake_github` is a hand-written
`std::net::TcpListener` loop: one request per connection, `Connection: close`,
`Content-Length`, and a queue or a substring-routed set of replies. It counts
requests and keeps the request bodies, which is how the mutation test proves
nothing left the process. It is not built on axum because a test server that can
be read in one sitting is worth more than one configured through middleware.

**`verify` measures, it does not conclude.** The identity query is mandatory and
its error stops the run; every other probe records its own failure and the
battery continues, so one refused field does not cost the whole report. The
report names no repository — the fixture in the tests contains
`octocat/secret-thing` and the test asserts it never appears — and private
activity is printed only as counts, because the question is what the token can
see, not what it saw. `github verify` exits 4 when the calendar itself is
unreadable, since nothing else in the tool can work without it.

**The endpoint override stays test-only.** `Client::at` is crate-private; the
public path is `Client::new`, which reads `CONTRIBMAP_TEST_GRAPHQL_URL` only
when the crate is built with `test-support`. CI runs
`cargo test -p contribmap-cli --features test-support` so the fake-server path is
exercised on all three operating systems.

**Still unverified.** The span limit, the token scopes actually needed, the
palette hex codes and `gh-pages` eligibility were measured only against the fake
server, which proves the code path and says nothing about GitHub. They stay
labelled *unverified* until the owner runs `contribmap github verify` and the
report is pasted into `docs/github_verification.md`. That run is the remaining
🛑 of M1.2 and the content of the `docs: record GitHub API verification results`
commit.

### 2026-12-07 — Recorded verification run (M1.2)

The owner created a read-only fine-grained token (all repositories,
`Contents: read`, with an expiry) and ran `contribmap github verify` against the
live API. The report is reproduced in `docs/github_verification.md`. The login is
redacted there and not repeated here.

| Question | Measured |
|---|---|
| Does a fine-grained token reach the calendar? | **yes**, for every span probed |
| Does it send `X-OAuth-Scopes`? | no header at all, which is what a fine-grained token is expected to do |
| Largest accepted `from`–`to` span | **366 days**; 365 and 366 accepted, 400 and 2 years rejected with *"must not exceed 1 year"* |
| A `to` in the future | accepted, and **the future days come back with a count of 0** |
| `maxRepositories` | 100 accepted; only 12 were available, so truncation was never reached |
| `contributionLevel` values | `FIRST_QUARTILE`, `SECOND_QUARTILE`, `FOURTH_QUARTILE`, `NONE` (`THIRD_QUARTILE` did not occur, so it is unconfirmed rather than absent) |
| `occurredAt` / `commitCount` | a timestamp and a number, as documented |
| Relationship fields (D4) | `viewerPermission`, `isFork`, `parent`, `defaultBranchRef`, `viewer.organizations`, `viewerIsAMember`, issue and pull-request connections: all readable |
| A Pages field on `Repository` | **absent**, so `gh-pages` eligibility stays `uncertain` |
| Overall verdict | `token sufficient: yes` |

**Applied.** D21 now carries the measured limits (windows ≤ 366 days,
`maxRepositories` ≤ 100) instead of the conservative placeholders. D9 gained the
API half of the future-day rule: a future day is returned as `0`, not as a
missing day, so the projection has something to sit on. §0 rule 11's list of
unverified behaviours is down to the palette hex codes and `gh-pages`
eligibility.

**One finding is not a conclusion.** The breakdown returned 12 repositories, none
of them private, while the repository list showed 7 private ones, and the
breakdown still summed exactly to `totalCommitContributions`, with
`restrictedContributionsCount` non-zero. Either those private repositories had no
commits in the window, or their contributions are not itemised for a fine-grained
token; the totals cannot separate the two readings. M1.4 now carries a 🛑
question about it, because the answer decides whether a window may ever be called
`Complete`.

**A year boundary is not a wall.** The future window ran from 2026-11-07 to
2027-01-06, and the six 2027 days came back like any other, with a count of 0.
So `contributionsCollection` will happily return a full 2027 calendar of zeros
today: an all-zero year is the expected answer, not a missing one, and the tool
must not read it as "no data". That is precisely what D9's projected
`unreflected` term is for.

**What the probe days did not settle.** The three `--probe-day` values were the
experiment-5 dates, but experiment 5 ran on the throwaway account, so all three
came back with a count of 0 and no `occurredAt` values. They confirm that future
days are returned as zero; they say nothing about `occurredAt`, and D5 still
rests on experiment 5 alone.

**Still unverified.** The palette hex codes (measured at M1.3 from the calendar
itself) and `gh-pages` eligibility (D4).

### 2026-12-07 — The year grid, and D10's column bound (M1.3)

**D10 was wrong about the width, and the test found it.** D10 said a year needs
"≤ 53 columns". The rule it states — column 0 is the week containing 1 January —
gives `ceil((weekday index of 1 January + days in the year) / 7)`, which is 53 for
2026 and 2027 but **54 for 2028**: a leap year that starts on a Saturday, where
column 0 holds only 1 January and the remaining 365 days need 53 more columns.
The plan was corrected rather than the test, because the arithmetic is not
arguable: `every_day_round_trips_through_its_cell` walks all three years and would
have caught a grid that dropped a column.

**Consequence for the terminal.** 54 columns at two characters each is 108
characters, so the M4 renderer cannot assume 80. D10 now says so.

**The date decides the row, and a disagreement is an error.** `weekday` is
queried and validated against the parsed date's own weekday; if they differ the
fetch fails with `SchemaMismatch { field: "weekday" }`. The alternative — quietly
trusting the date — would hide a changed API convention behind a grid that is
subtly wrong. The verification run did not probe `weekday`, so this is the first
place the assumption is tested; a real response that disagrees will say so loudly
at M1.6 rather than drawing a transposed year.

**`to` is midnight, and midnight includes its day.** The M1.2 run asked for a `to`
30 days ahead at midnight and got that day's square among the 30, so a year is
requested as 1 January to 31 December at midnight. No 23:59:59 arithmetic, which
would also have pushed a leap year's span to 365 days 23:59:59 — under the 366-day
limit, but only just.

**A split year loses the week structure on purpose.** `ActualCalendar.weeks` is
the structure GitHub returned, kept because D10 lays actual days out from it. When
a range is longer than one window the windows' partial weeks cannot be spliced
without inventing a shape GitHub never sent, so `weeks` is empty and `days` — which
is complete either way — plus the fallback `YearGrid` decide the layout. A calendar
year always fits in one window, so this only affects a future multi-year fetch;
`fetch_with_span` is the seam that lets the split path be tested today.

**Still unverified.** The palette hex codes (D12) stay unverified: the calendar
returns GitHub's own colour per day, so the palette for *projected* cells can only
be compared against a real calendar, which arrives at M1.6.

### 2026-12-07 — The owner commits to private repositories (M1.4's 🛑 answered)

**Answer.** Yes, the owner does commit to private repositories.

**What follows.** The M1.2 verification run saw 12 repositories in the breakdown
and **none of them private**, against 7 private repositories in the repository
list. Since private work does happen, the breakdown is not omitting private
repositories because there is nothing to omit: this fine-grained token does not
itemise them. Therefore:

- a window whose `restrictedContributionsCount` is non-zero is
  **`VisibilityLimited`**, never `Complete`, however tidy its arithmetic looks;
- `non_itemised(d) = actual(d) − api_commits(d)` absorbs private activity on
  private-active days, and a positive remainder there is the expected answer, not
  a defect to be clamped;
- the `classic read:user + repo` fallback that might have itemised them was
  declined at A7, so this is the permanent shape of the data, not a temporary
  gap. It is labelled, not hidden.

**One inference left open.** The same run saw the breakdown sum *exactly* to
`totalCommitContributions` (385 over 12 repositories) while the restricted count
was non-zero. If `totalCommitContributions` included private commits, the
enumerated sum would have fallen short of it; it did not, so
`totalCommitContributions` most likely counts only what the token can see, with
the private part carried separately by `restrictedContributionsCount` and by the
calendar's own total. That reading is consistent but not proven. M1.4 settles it
on a real day: if `actual(d) > api_commits(d)` on a day with private work, the
calendar total includes them and the aggregate does not. The answer is recorded
here when it is known.

**Why it is recorded before the code.** The completeness rule decides whether a
day's `not_itemised` figure is shown as a number or as `unknown`, and that choice
is visible in every report. It was worth one question to the owner rather than a
default.

### 2026-12-07 — Correcting the completeness rule (M1.4, before the code)

**The earlier record on this date was wrong**, and the arithmetic says so. It
said a window with restricted contributions is never `Complete`. But the
verification run found `totalCommitContributions` equal to the enumerated sum
*exactly* (385 = 385) while `restrictedContributionsCount` was non-zero and no
private repository was itemised. If the aggregate had included the private
commits, the enumerated sum would have fallen short of it. It did not, so the
aggregate **excludes** restricted contributions rather than under-counting them.

**The rule that follows** is D9's fixed order, unchanged:

1. `Unknown` — the aggregates were not retrieved;
2. `Truncated` — any limit was hit, even if the totals happen to match;
3. `Complete` — enumerated commits and repositories equal the aggregates;
4. `VisibilityLimited` — they differ and restricted contributions exist;
5. `Mismatch` — they differ, unexplained.

A window whose numbers match is therefore `Complete` **even though the owner
commits privately**, because the aggregate it is being compared against does not
count private work either.

**Why this matters more than it sounds.** Calling such a window
`VisibilityLimited` would make `non_itemised` unknown for every window of a year
in which the owner does any private work — which is the whole year. The owner
would lose the one figure that explains the gap between the calendar total and
the enumerated commits. `Complete` keeps it, and the private activity becomes
what the remainder is made of.

**What the owner's answer changes** is the interpretation, not the state: a
positive `non_itemised` on a private-active day is expected, not a defect, and it
is never clamped. `VisibilityLimited` keeps its D9 meaning — the numbers differ
*and* restricted contributions exist — which is what a token that cannot see the
repositories in its own aggregate would produce.

**Still to be confirmed on real data (M1.6).** That `totalCommitContributions`
excludes restricted contributions is an inference from one window's arithmetic,
not a documented fact. M1.6 fetches a real year and compares a day with private
work against its enumerated commits; if `actual(d) > api_commits(d)` there, the
reading holds and is recorded here.

### 2026-12-07 — The breakdown's limits and the day of a contribution (M1.4)

**Two caps, one mechanism.** GitHub caps `maxRepositories` at 100 and caps a
repository's `contributions` connection at one page. The plan's task said
"pagination as verified at M1.2", but M1.2 only ever asked for
`contributions(first: 1) { totalCount }` — the paging path was never exercised.
Rather than invent cursor paging on a *nested* connection (which requires
re-fetching the whole collection to reach the same repository again), a window
that hits **either** cap is bisected and fetched again, down to a single day. One
mechanism covers both, it is bounded, and nothing is dropped: a window that
cannot be narrowed is kept and marked `Truncated` with the limit named in its
audit.

**Only leaves are recorded.** A window that was split contributes no
`BreakdownWindow` of its own; its halves are the record. A parent whose children
are `Complete` must not be reported as `Truncated`, and a parent's own audit would
describe a fetch nobody is meant to use.

**The day comes from `occurredAt` in its own offset** (D5). The M1.2 `--probe-day`
run could not settle this — it ran against the account that has no activity on
those dates — so the rule rests on experiment 5 and is cross-checked at M3.4.
`occurredAt` is parsed as `DateTime<FixedOffset>` and `.date_naive()` is taken, so
`2026-12-27T20:00:00-08:00` is the 27th even though UTC has already reached the
28th. There is a test for exactly that pair.

**`None` is not zero, everywhere.** `commits_on`, `non_itemised` and `repos_on`
return `None` unless the covering window is `Complete`. A repository the list
missed is unknown, never a repository with no commits, and a negative remainder
(the two layers disagreeing) is `None` rather than a clamped zero.

**`Viewer` gained `organizations`** (§7). `None` means "not readable with this
token" — unknown evidence for D4, never "belongs to none". `Client::viewer` leaves
it `None` because the list needs its own pagination; `repos::organizations`
fetches it, and returns `Ok(None)` rather than an error when GitHub refuses.

**Two small departures from §7's structs**, both additive:
`BreakdownAudit.has_restricted` (D9's rule needs `hasAnyRestrictedContributions`,
which the §7 sketch omits) and `CommitBreakdown.notes` (where truncation, guards
and a negative remainder are recorded instead of being swallowed).

**Merging is a fact, not a repair.** `RepoList::merge_contributions` adds
repositories the breakdown saw and the list did not, with their unknown fields
left `None`. It does not touch `complete`: that describes the API's own list, and
a merge cannot make a partial list whole (D8).

### 2026-12-07 — The API cache (M1.5)

**Layout.** `<cache>/api/salt` holds 32 random bytes; `<cache>/api/<namespace>/`
holds one JSON file per request, named by a digest of the query document, its
variables, the query-set version, the token kind and the scopes. The namespace is
the first 16 hex characters of `SHA-256(salt ‖ token)`.

**The salt is what makes the namespace safe.** Without it, a truncated hash of a
token is a guessable fingerprint — a token has a known prefix and a small
alphabet. With 32 random bytes mixed in, the namespace says nothing about the
token to anyone who has only the directory, and the token itself is never written
anywhere. A test walks every file in the cache and fails if the token, or any
`github_pat_`-shaped string, appears.

**A rejection is never served from the cache.** Only `Network` and `RateLimited`
fall back to the last response, marked stale. A `401` or a refused permission is
an answer about the credential, and serving yesterday's data from a token that has
just been rejected would hide the one thing the user needs to know.

**An entry is checked before it is trusted.** Schema, query-set version, token
kind and scopes must all match; a file that does not parse is deleted rather than
repaired, and the next run fetches. Bumping `QUERY_SET` in a module is how a
changed document invalidates its own entries.

**Windows permissions are documented, not measured.** On Unix the files are
`0600` and `cache::user_only` verifies it. On Windows the file inherits the
profile directory's ACL, which is already user-only; `user_only` returns `true`
on that basis and `docs/threat_model.md` (M8.3) must say so rather than imply a
check that does not happen.

**`CONTRIBMAP_CACHE_DIR` overrides the cache root.** D16 does not list it. It is
there because the tests must not touch the real cache, and because a user with an
unusual filesystem or a roaming profile may want to place it deliberately. It is
not a secret and cannot weaken the credential isolation above.

### 2026-12-07 — The `calendar` command (M1.6)

**The identity query is always live.** The login and the scopes are what the cache
keys on, so the tool cannot look anything up before it knows who it is talking to.
The consequence is one request per run even with a warm cache — the calendar and
the breakdown are the expensive parts, and they are cached. A test asserts exactly
that: two runs against the fake server cost three requests, not four.

**A stale answer is a warning, not a failure.** The header says `fetched 3 min
ago`; a stale run adds `stale` to the header, prints a `warning:` line on stderr,
and still exits 0, because the data is real and labelled. Authentication, scope
and network failures exit 4 with the next step in the message.

**The JSON export is the contract, not a debug dump.** `schema_version: 1`,
`provenance: "github"`, and every figure the terminal shows — including
`age_seconds` and `stale` — so a script can tell fresh from stale without parsing
prose. `--redact` replaces the login and every repository name with the first
eight hex characters of their SHA-256, which stays stable across runs.

**`--day` fetches a one-day breakdown.** That window cannot be narrowed, so a day
with more than 100 contributing repositories would be `Truncated`; it is reported
as such rather than guessed at. `not itemised` prints `unknown` with the reason
whenever the window is not `Complete`.

**Two corrections to the plan.** M1.6's acceptance line named
`cargo test -p contribmap-cli calendar`, which compiles to nothing without the
`test-support` feature — §6.3 calls a zero-test run a failed acceptance, so the
line now names the feature. And comfy-table 8 renamed `load_preset` to
`load_style`; the command uses the new name.

### 2026-12-07 — An offline run must be able to say whose data it is (M1.7)

**The manual test found a hole before it found a confirmation.** With the network
off after a successful fetch, the command could not show the stale marker the
plan's M1.7 checklist asks for: the identity query went straight to the network,
so the run died at exit 4 before the cached calendar was ever considered.

**Fixed by keying the identity query through the cache too.** It is stored like
any other response, with the stale fallback. The catch was the scopes: they arrive
in an `X-OAuth-Scopes` header, and a header is gone once the response is written
to disk — but they are part of the calendar's cache key. So every entry now
records the scopes observed when it was fetched (`Entry.observed`, exposed as
`Cached.scopes`), and a cached identity query answers with the scopes that were
true when it was made.

**The consequence is better than the checklist asked for.** A warm run now makes
**zero** requests, and an offline run prints the whole year with `stale` in the
header, a `warning:` line on stderr, and exit 0. Both are tested in
`crates/contribmap-cli/tests/calendar.rs`; the offline test reaches the stale path
with a zero cache lifetime rather than by waiting.

**The header reads once, not twice.** It used to say `fetched 2 h ago · 2 h ago
stale`; it now says `stale, fetched 2 h ago`.

### 2026-12-07 — The private-contribution inference, confirmed (M1.7)

The owner named **2026-12-01** as a day with private work, and the tool was run
against it:

| Figure | Value |
|---|---|
| Calendar count for the day | **31** |
| Repositories in the breakdown | one, public |
| Commits enumerated there | **29** |
| Breakdown state | `complete` |
| `not itemised` | **2** |

**This settles the question left open at M1.2 and reopened at M1.4.** A window
whose numbers agree is `Complete` — the aggregate equals the enumerated 29 — and
yet the calendar counts 31. The two private commits are therefore in the calendar
total and in *neither* the aggregate nor the breakdown. That is exactly the
reading the arithmetic suggested, now measured rather than inferred:

- `totalContributions` counts private contributions (the profile shares them, A11);
- `totalCommitContributions` does not, which is why the enumerated sum matched it
  exactly while `restrictedContributionsCount` was non-zero;
- the breakdown does not itemise private repositories, so the M1.2 observation
  (12 repositories, none private) was a property of the token, not of that window;
- `Complete` remains the right state for such a window, and `non_itemised` is
  where the private part shows up — 2 here, not 0, and not an error.

**The year was confirmed in the same run.** 679 contributions for 2026 matches the
profile's own total, 84 active days, and the twelve month rows sum to both. The
busiest day (2026-11-21, 57, `FOURTH_QUARTILE`) was the owner's own reading of
their graph.

**Nothing about the completeness rule changes.** The correction made earlier
today — equal totals mean `Complete`, even with restricted contributions — is
what produced this day's `not itemised: 2` instead of an `unknown`. Had the rule
stayed as first written, the owner would have lost that figure.

### 2026-12-10 — The local layer's first three milestones (M2.1–M2.3)

**`RepoId.key` is optional.** §7 lists a `RepoKey` on `RepoId`, but a clone can
have no GitHub identity at all — no remote, another host, a deleted repository —
and those clones still have to be scanned and reported. `key: Option<RepoKey>`
keeps that distinction instead of inventing an empty key.

**`%S` abbreviates.** `git log --source` prints `main`, not `refs/heads/main`, and
`origin/main`, not `refs/remotes/origin/main`. The parser records what git said
and the classifier resolves it (M2.4), which has the ref list anyway. A commit
reachable from both a local branch and a remote-tracking ref is reported as the
local one — which is another reason classification must use reachability rather
than the label.

**One file per fixture commit.** `TestRepo` writes `activity-<n>.log` instead of
appending to one file: two branches that both modify the same file cannot be
merged, and a fixture that cannot merge cannot test a merge.

**`gh` and `git` share one spawn.** `process::run` owns the pipes, the deadline
and the kill; `ProcessGh` and `GitRunner` differ only in what they configure and
how they read a non-zero exit. The `gh` tests were the regression check for the
refactor and all fifteen still pass.

**The discovery cache records a remote even when it is not GitHub's.** A clone
pointing at GitLab has no key, and a cache that stored `None` could never notice
that its remote changed. The raw `(name, url)` is stored and compared; the key is
derived on read.

**M2.3 is one commit, not two.** The plan asked for discovery and matching as
separate commits, but they live in one module and share its types; splitting them
produced an empty commit, which is worse than an honest combined one.

### 2027-01-03 — The scan cache and the local layer's closeout (M2.7–M2.CL)

**Only the expensive half is cached.** A scan is `git log` plus the `rev-list`
sets, then a cheap pass that turns them into records. The cache stores the first
part; the second is recomputed every run. That is what makes the plan's rule —
"changing e-mail filters, plan or model does not invalidate" — true by
construction rather than by remembering to exclude them from the key.

**The fingerprint is a digest of every input, labelled.** Refs, head, shallow
state *and a digest of the shallow file* (so `git fetch --unshallow` is noticed
even though no ref moves), root commits (so a different repository created at the
same path never hits), remotes, the resolved default ref, the extra projection
branches, the matched GitHub default branch, replacement refs, grafts, and the
versions of git and of the parser. Every part is labelled and the list is sorted
before hashing, so adding an input later changes every fingerprint instead of
silently colliding with the old shape.

**A failed or partial scan is never stored.** A broken run must not become a
later hit: the completeness is decided before the store, and only `Complete`
writes.

**`GitRunner` counts its calls.** The plan asked for a cache-hit test "asserted
via a runner call counter", and a counter is cheaper to trust than a timing
assertion: the test proves a second scan of an unchanged repository asks git less
than the first, and that loading an entry asks it nothing at all.

**`v0.2.0` is dated 2027-01-03** because every commit in M2 carries that date at
the owner's request. The heading matches the commits it describes rather than the
wall clock.

### 2027-01-03 — What "non-test code" means to the network check

The network-surface check started failing on 25 URL literals, all of them either
in a `#[cfg(test)]` module or in a doc comment. The check was right and the new
code was wrong: it had only ever been taught that `tests/` is test code, and every
module until M1 happened to have no URL in its tests.

**Two exclusions, each sound rather than convenient:**

- **A file is scanned only up to its `#[cfg(test)] mod`.** A test module is
  compiled out of the shipped binary, so a URL in one cannot reach a socket. The
  rule deliberately fires on a *module* and not on any `#[cfg(test)]` item: a
  test helper in the middle of a file must not hide the code after it.
- **Comment-only lines are skipped.** `/// Accepts https://github.com/o/r` is
  documentation, and a comment cannot open a connection.

**The self-test now proves both, and proves the limit of the second.** Its fixture
carries a plain violation, a violation inside a test module, one inside a comment,
and one *after* a `#[cfg(test)]` helper; it requires exactly two violations, the
plain one and the one after the helper. A scanner that cannot fail is worse than no
scanner, and a scanner that can be silenced by adding a helper is worse still.

### 2027-01-03 — The plan, the level models and the day views (M3.1–M3.3)

**The plan's target is never the file's.** A CSV row carries a `commits` column and
a text row carries a `level`; both are ignored. The target is `target_contributions`
from the configuration (D13), because it is a setting the user changes per run, not
a property of the chart. A plan with no text days is refused: there is nothing to
draw.

**There is no "GitHub reported" model.** D11 lists `GitHubReported` as a model
alongside the two projections, but an actual day's level never passes through a
model at all — it is `LevelValue::Github`, copied verbatim. A model whose only job
is to return its input would be a layer of indirection with a name.

**A level is ambiguous when another admissible rule disagrees.** Experiment 4
settled that ties resolve *consistently*, not which side they fall on, so a
projected level is marked `uncertain` when the other tie rule or the other
percentile method would have drawn a different one — computed from the four
variants rather than assumed.

**Calibration's threshold is in days, not in a share.** D11 says the holdout is
unavailable below 40 active days; an early version of the code compared the size of
the *holdout* against half of that, which quietly moved the threshold to about 67
active days. Corrected before the commit: `days.len() >= 40`.

**A day's count is built from an explicit set of terms.** `source = "github"` is
the actual count and nothing else; `source = "local"` is the local commits and no
actual figure; `source = "both"` is the actual count plus the included local-only
terms. Written as three named cases rather than as booleans threaded through the
arithmetic, because the first version let `source = "github"` add unpushed commits
and a test caught it.

**`unreflected` is summed per repository and never netted.** One repository's
surplus cannot hide another's shortfall, which is the whole point of keeping the
per-repository comparison beside the derived total (D9).

### 2027-01-10 — Reconciliation, statuses and the report contract (M3.4–M3.CL)

**The three totals are never netted.** GitHub's calendar count, the commits the API
attributes to repositories, and the part no repository explains are three different
quantities, and reconciliation reports all three side by side. A difference is always
shown beside the two raw values it came from, because a delta on its own cannot be
checked.

**A comparison that cannot be made is `unknown`, not equal.** Every per-repository day
carries `comparable` and the blockers that stopped it — a partial scan, an incomplete
breakdown, a visibility limit — so "we could not tell" stays a distinct answer from
"they agree". Raw values are kept even when they may not be compared.

**The day-boundary evidence is reported, not acted on.** A commit written at
23:30+05:00 belongs to one date in its own offset and another in UTC, and the calendar
can only agree with one. Rather than pick a convention, reconciliation counts how often
the API matched each reading and reports which one the evidence favours, so a later
decision can act on it with the numbers in hand.

**A degraded answer is `unknown`, never a pass.** Every warning records the layers it
`depends_on` and whether those layers were degraded (`stale`, `local_incomplete`,
`breakdown_incomplete`). The analysis exposes `is_reliable`, so `check` can report
`unknown (stale | scan_incomplete | breakdown_incomplete)` instead of a pass or a
failure (D23).

**`text_level_lost` is raised only on a day that met its target.** D13 words it as any
past text day whose level is not the top one, which would raise a second critical on a
day that already raised `text_missing`. The implementation reports one: the shortfall is
already critical, and a second critical for the same day adds noise rather than
information. Recorded here because it narrows D13's wording.

**A warning carries the day it is about.** `Warning` gained an optional `date`, filled
in one place at the end of each day's pass in `text_warnings` rather than at every
construction site, so a day's warning list is read from the analysis instead of being
re-derived by a renderer.

**The report's layers stay nested, and unknown is absent.** A day's `actual`, `local`
and `projected` figures live in containers of their own, so a projection cannot be read
as something GitHub said, and a figure that could not be known is absent rather than
zero. Every summary statistic is a `Stat` carrying its class and, when computed, the
classes it came from; a derived value with a projected input is itself a projection.

**Provenance is enforced rather than documented.** Numbers that are neither a `Stat`
nor inside a layer container are classified by the `FIELD_PROVENANCE` registry, and a
contract test walks each serialised document and fails both on a number with no class
and on a registry entry that matches nothing. A new field cannot be added without
deciding where it came from.

**Redaction replaces a term with a stable pseudonym, not with a blank.** Each
registered term becomes a salted hash of itself, in its plain, percent-encoded and
path-separator forms, so a redacted report can still be compared with another. Terms
shorter than three characters are not registered: replacing them would shred the
output without protecting anything.

**The goldens are compared byte for byte.** The fixture's timestamp is passed in rather
than read from the clock, so a second run over the same input produces the same bytes,
and any drift in the report's shape fails a test instead of being caught in a review.

**The M2 and M3 commits carry January 2027 dates.** At the owner's request the fifteen
commits of 11–13 December were re-stamped to 3 and 10 January 2027, keeping each commit's
time of day, and `v0.2.0` and `v0.3.0` were recreated on the new history. The changelog
headings and the headings earlier in this file follow the commits they describe rather
than the wall clock.

### 2027-01-18 — The web scaffold (M6.1)

**Node 22, recorded in `web/.nvmrc`.** The front end is Vite 8, React 19,
TypeScript 6 in strict mode, Tailwind 4 and Vitest 5, with ESLint 10 and Prettier
for the gate. `npm ci` in CI reads the same `.nvmrc`, so the machine and the
runner cannot disagree about the toolchain.

**Tailwind 4 has no config file.** The theme lives in `src/index.css` as CSS
variables behind `[data-theme]`, which is also what the light/dark toggle
changes: one attribute, and every component follows. That is fewer moving parts
than a `tailwind.config.js` and it makes the toggle a data attribute rather than
a class the components have to know about.

**The contract test ties the key lists to the types at compile time.** A test can
compare a JSON document against a list of expected keys, but nothing stops that
list and the TypeScript interface from drifting apart. Two `const` assertions do:

```ts
type YearKey = (typeof YEAR_KEYS)[number]
const YEAR_LIST_IS_COMPLETE: Exclude<keyof YearReport, YearKey> extends never ? true : never = true
const YEAR_LIST_IS_KNOWN: Exclude<YearKey, keyof YearReport> extends never ? true : never = true
```

The first fails to compile when the interface gains a field the list lacks; the
second when the list gains a field the interface lacks. Together they mean the
goldens are checked against the type, not against a second copy of it. Renames,
removals and additions all fail — the last of which a subset check would miss.

**The goldens are read from disk, not imported.** Vitest rewrites
`import.meta.url` to its own `/@fs/` form, which is not a path the filesystem
knows, so the test resolves `../crates/contribmap-core/tests/golden` from the
working directory instead. `npm test` runs with `web/` as that directory, in CI
as well.

**The dev proxy rewrites `Origin` rather than the server relaxing it.** The
server refuses a write whose `Origin` is not its own (D18), which is correct and
would block the page at `localhost:5173`. The proxy attaches the target as the
origin because it speaks to the server as the server; weakening the check in the
server to make development convenient would weaken it in production too.

**`postbuild` recreates `dist/.gitkeep`.** `vite build` empties `dist/`, which
would delete the one tracked file there and leave `git status` dirty after every
build. The script rewrites it, so a fresh clone still builds the Rust side with
an empty `web/dist` (D20).

### 2027-01-20 — The grid of a year that has not started (M6.8)

**Found by checking the live report rather than the fixture.** `grid_report`
took the first day of GitHub's first week as the column origin, which is the
Sunday before 1 January whenever the year has already begun. A year that has
*not* begun has no days before it, so the calendar starts on 1 January whatever
weekday that is — a Friday in 2027 — and taking that date as the origin moved
every row.

The symptom was invisible in the fixture and in the goldens, because both use a
calendar that starts on a Sunday. On real data:

```
grid {"columns":53,"first_column_date":"2027-01-01","from_api":true}
2027-01-03 {"column":0,"row":2}     # should be column 1, row 0
```

Rows are weekdays (D10), so a column origin that is not a Sunday breaks the only
property the rows have. The origin is now `first - weekday(first)`, and the
column count is `max(weeks.len(), what the year needs)` — a calendar that begins
mid-week is one week short at the far end (2028 needs 54 columns).

For a year that has started this changes nothing, which is why the goldens did
not move. For the case the tool exists for — previewing the plan before its year
begins — it moves the whole inscription from two rows down and one column left
to where GitHub will draw it on 1 January.

**Not fixed, and not a bug: `latest_text_day_with_contributions` is `null` for
a future year.** The implementation filters on `date <= today`, so a plan year
that has not started has no "latest day with contributions" even when its days
are projected to be full. D14's wording says "any date". The page shows "none
yet", which is true of GitHub's calendar; the wording in D14 is the part that is
loose.

### 2027-01-20 — The page that worked in every test and failed on real data

The owner ran the three commands the manual checklist gives and got **"No token
in this URL"**, then a blank page. Both were real, and neither could be seen by
any test in the repository, because every test either stopped before the browser
or fed it a fixture.

**One: the fragment was single-use.** The token handshake (D18) reads the
fragment, clears it, and keeps the token in a prop. That is right for the address
bar and wrong for the document: a reload found an empty fragment, and a tab that
was already on the origin never reloads when only the fragment changes, so
opening the printed URL again reached no code that reads it. `--open` after a
previous run is exactly that case — Windows hands out the same ephemeral port,
so the second URL is a fragment-only navigation. Both reproduced in Chromium
against the real binary before anything was changed.

The token is now kept in `sessionStorage` for the tab, and a `hashchange` that
carries one is adopted and reloaded into. Nothing D18 protects is weakened: the
fragment is still cleared, the token is still in no request line, no log and no
`Referer`, and it is gone when the tab closes. What changed is only that it
outlives the document that read it. A tab that had a token from a previous run
now reports `Session expired` rather than `No token`, which is the more accurate
of the two.

**Two: `api` and `local` are optional and were typed as required.**
`RepoContribution`'s two layer counts are `Option<Stat<u32>>` with
`skip_serializing_if`, so a repository that only the API covers arrives with no
`local` key at all. `Distribution` rendered both unconditionally, so
`StatValue` read `.value` of `undefined` and React unmounted the tree — a blank
page, with three 200s in the network log.

This is the same class of drift as M6.6's `commit_contributions`, and the
contract test meant to catch it could not: it asserts against a golden, and a
golden always has every optional field present. The test now checks the
*required* subset and validates the two optional ones only when they appear, and
`Distribution` omits a layer rather than printing `0` for it — "not covered" and
"covered, and empty" are different claims.

The general lesson, worth carrying into the next panel: **a fixture proves the
shape it was built with.** The only test that would have caught either defect is
one fed the real payload, which is what the manual checklist exists for.

### 2027-01-21 — Cells are painted from the level, not from GitHub's colour string (D12 amended)

The owner reported two things about the graph in `actual` and `projected`: every
square was white by default, and days with real contributions came out dark
green. They are one defect seen twice.

GitHub's calendar API returns its **light** ramp whatever theme the page is in —
`#ebedf0` for a day with nothing, `#216e39` for the top level. D12 said to paint
actual cells with that string verbatim, which is right on a light page and wrong
on a dark one in both directions: an empty day came out near-white on `#0d1117`,
and a twelve-contribution day came out in the darkest green on the ramp, reading
as quieter than a day with two.

Cells are now painted from the **level** GitHub returned, through the ramp for
the current theme. The level is the part of the answer that carries meaning; the
string is one theme's rendering of it. In light mode nothing changes to look at,
because the light ramp's top level *is* `#216e39` — which is exactly why the
defect survived a suite that ran in Playwright's default light scheme.

Two ramps, one of them written twice. The dark ramp is the configured
`[palette]`, which is the palette the tool was designed against and what the
terminal has always used. The light ramp is a constant in `lib/palette.ts` and a
block of custom properties in `index.css`, because the graph needs real hex
values to decide which ink a cell's ring should be and a stylesheet cannot be
read at build time. `lib/palette.test.ts` parses `index.css` and fails if the two
disagree, so the duplication is pinned rather than trusted.

**The terminal never had this bug**, which is the useful part of the finding: it
paints every cell from the palette by level and has since M4. The GUI was the
outlier, and D12's clause about actual cells described something only the GUI
did. The clause is amended rather than left to contradict the code.

The raw string is still shown in the day drawer, labelled as what GitHub
returned, because it is evidence — it is just no longer what the cell is painted
with, and the swatch beside it now uses the same ramp as the graph so the two
cannot disagree.

### 2027-01-22 — M7 is taken, not skipped (A10)

M7 was written as an optional milestone, and A10 is the decision whether to
build it. The owner chose to continue.

**What it buys.** Today a text day's count splits in two: the commits GitHub
itemises, and a `non_itemised` remainder that lumps together everything else
GitHub counts — issues, pull requests, reviews, repository creation. M7 asks the
API for each of those types per day, so the remainder becomes a list of what it
is made of, and shrinks to what GitHub genuinely will not tell us.

**What was accepted with it.** More requests per refresh, because each type is
its own connection and each needs paging. GitHub's own limits on how many issues
and pull requests it will list, which means a type can come back truncated.
Attribution is best-effort by construction, and some categories GitHub counts may
not be individually retrievable at all — forks and discussions are the obvious
candidates, and they are only attempted if the schema probe in M7.2 finds
retrievable fields. Anything not retrievable is written down as *not
individually retrievable* in `docs/github_verification.md`; it is never guessed
and never silently dropped.

**What does not change.** The calendar total. M7 adds breakdowns; it does not
recount the year. Every type carries its own `Completeness` (D9), so a partial
type is shown as partial rather than as a total that looks whole.

**The invariant that matters most.** The remainder is never labelled as a
particular type without data behind it, and it is `unknown` — not zero — when
`non_itemised` is unknown. A remainder quietly attributed to "probably reviews"
would be exactly the kind of unverified claim §0 rule 1 exists to prevent.

Skipping would have cost nothing but the detail; it would have left the
remainder a number and moved straight to M8. That was a real option and is
recorded here so the choice is visible rather than implied by the code.

### 2027-01-23 — A floor is printed as a floor, and `--redact` covers the titles

Two decisions came out of M7.3, and the second one was a bug.

**The floor.** `counts_on` refuses to answer unless every type in the window is
complete, which is right for arithmetic and useless for display: a day whose
reviews came back truncated would show nothing at all. So the day detail uses a
second reader, `partial_counts_on`, which counts what was enumerated whatever the
completeness — and every row carries its own `completeness` beside the count, in
the CLI line, in the drawer's table, and in `day --json`. The rule is that a
number from `partial_counts_on` is a **floor** and must never be printed without
the state that says so. The remainder is different: `unattributed` still goes
through `counts_on`, so it is absent — not zero — whenever a type is incomplete
or the itemisation over-claims. "Nothing left over" and "cannot say" are
different claims, and only one of them is ever true at a time.

**The leak.** Adding titles and urls to `DayDetail` meant looking at how `day
--json` was written, and it was not redacted at all: it printed the document
straight from `to_json`, while every other `--json` path in the tool passes
through `Run::redacted_json`. The itemisation made this worse — issue titles and
urls are exactly what `--redact` exists to hide — but it did not create it. A
`day --json --redact` run had been printing clone subjects, repository names and
refs all along, and no test noticed because the redaction tests check the year
report. The fix is one call, and the regression test asserts that a redacted run
contains neither the title nor `owner/name` nor the issue path, and that it does
contain a pseudonym. `Run::show` already covered the text output; only the JSON
path was missed.

**What the itemisation costs.** Every refresh now issues one more GraphQL query,
and the type detail is fetched best-effort: if it fails, the run keeps its
calendar and breakdown and reports no breakdown rather than failing outright.
That is deliberate — the itemisation is a refinement of the remainder, not a
precondition for the count — but it does mean a broken query fails *softly*, so
the CLI has an end-to-end test against a fake server that asserts the rendered
table, not just the parser.

**Where "all types" went.** The plan asked for an "all contribution types"
column in `status` and `text-days`. `text-days` has per-day rows and got the
column. `status` does not — its table is a summary of text days — so the total is
a row of its own in a small table of types, with the same completeness rule. The
plan's word was "column"; the shape is a row because the command has nothing to
put a column on, and that is recorded here rather than quietly reinterpreted.

### 2027-01-23 — The security review (M8.3)

The review produced four artefacts: property tests for the three parsers that
read input the tool does not control, a token sweep over every command, a
release-build proof that the API host cannot be moved, and this audit record.
The threat model grew from the server to the whole tool; `docs/threat_model.md`
is the document.

**The audit, run on 2027-01-23:**

```
cargo audit                      251 dependencies, 1641 advisories
npm --prefix web audit           0 vulnerabilities
```

`cargo audit` reports **no vulnerabilities**. It reports one warning, which is a
decision rather than a task:

| Crate | Version | Finding | Decision |
|---|---|---|---|
| `chrono` | 0.4.45 | RUSTSEC-2026-0543: unmaintained | **Accepted, recorded.** No fixed upgrade exists and there is no vulnerability — the advisory is maintenance status, not a defect. The tool uses `chrono` for `NaiveDate`, `DateTime<FixedOffset>` and RFC 3339 parsing, all of which are stable and tested by this project's own goldens. Migrating to `jiff` or `time` is a mechanical change across every date in the report, so it belongs after 1.0 and not in a hardening milestone. `cargo audit` will keep printing this line; that is the point of recording it here. |

`serde` 1.0.229 was **yanked** upstream during this milestone. Nothing was wrong
with the build, but a yanked release is one the maintainers withdrew, so the lock
file was moved to 1.0.230 and the warning went away. This is the kind of finding
that only a regular audit catches: the build was green, and would have stayed
green.

**Why property tests and not a fuzzer.** The three parsers are total functions
over bytes and JSON, and the property that matters is "every input produces an
answer" — which `proptest` checks in-process, on every run, with no corpus to
maintain. A coverage-guided fuzzer would explore deeper, but it needs a nightly
toolchain, a corpus directory and a CI job of its own; the generated inputs here
are aimed at the real field vocabulary (`arbitrary_json` draws keys from the
names the queries actually use), so the parser is reached at every level rather
than failing on the first lookup. If a defect survives this, the next step is a
fuzzer — recorded here so the choice is visible rather than assumed.

**What the sweep changed.** Two claims had no test before: that `source =
"local"` makes no request at all, and that no command prints the token. Writing
them found that the first is true for eleven commands and *false by design* for
four — `calendar`, `repos`, `reconcile` and `calibrate` ask GitHub because
GitHub is their subject, and refusing would make them lie. The test names both
lists, so the distinction is now a specification rather than an accident.

**The release-build proof.** `a_release_build_cannot_be_pointed_at_another_host`
compiles only when `test-support` is *off*, sets `CONTRIBMAP_TEST_GRAPHQL_URL`
and asserts the URL did not move. The `cfg` is the argument: the test cannot
exist in a build where the variable works.


