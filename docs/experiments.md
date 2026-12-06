# GitHub behaviour experiments

GitHub does not document five behaviours this tool depends on. Rather than
guess, each is measured once on a real account and the result is recorded
verbatim, with its observation date, in `docs/decisions.md` (at M1.1).

Nothing here changes the tool's read-only guarantee: the generator writes into a
scratch directory you name, and you do the pushing.

## Before the first run

- **Use a throwaway account.** Contributions attach to the *account*, not the
  repository, so a "throwaway repo" on your real account still writes to your
  real graph. Experiment 4 in particular fills a whole contribution year.
- **The repository must be public.** Private contributions are off by default on
  a new account, so a private repository renders no squares at all and the
  experiment returns "no level" when the real answer is "not visible".
- **The commit e-mail must be linked to that account and verified.** Otherwise
  GitHub ignores every commit, silently.
- **Keep the scratch directory outside the folders `contribmap` scans.** Put it
  somewhere like `D:\contribmap-experiments\`. A clone inside a scan root is
  discovered and scanned, and its synthetic commits would enter your real local
  activity.
- **Use a branch that is the default branch.** All generated commits are on
  `main`.

## Running one experiment

```sh
cargo run -p contribmap-testkit --example make_experiment_repos -- \
    --experiment <1..5> --out D:/contribmap-experiments/<name> \
    --email <address linked to the account> [--start <YYYY-MM-DD>] \
    [--variant <7x30|12x30|7x135|12x135> --dates commit_dates_2027.txt]
```

The generator prints the repository path, the commit count and the exact push
commands, then lists the days to inspect. Create an empty public repository on
the account, then:

```sh
git -C D:/contribmap-experiments/<name> remote add origin <url>
git -C D:/contribmap-experiments/<name> push -u origin main
```

Refresh the profile page. Some results appear within minutes; experiment 1 asks
whether a square appears *before* its day arrives, so re-check after a day as
well.

## Experiment 1 — future-dated commit

One commit dated `--start` at 12:00 `+05:00`, on `main`.

**Record:** does that day show a contribution before the date arrives? Does it
still show on the following days? Is the commit listed in the repository?

**Why:** the whole plan is dated in the future. If GitHub hid such commits until
the day arrived, the projection would be the only way to see the artwork.

## Experiment 2 — merge commit

A base commit dated 2000-01-01 (before any account existed, so it does not
appear), a commit on a `side` branch dated `--start` minus three days, then a
`git merge --no-ff` dated `--start`.

**Record:** does `--start` show a contribution from the merge commit alone? Does
the earlier day show the side-branch commit?

**Why:** `count_merge_commits` defaults to `true` (D7), on the assumption that
anything GitHub displays is a contribution. If GitHub does *not* count the merge
commit, projections would over-count by one per merge.

## Experiment 3 — squash merge

The same shape, merged with `--squash` instead, so `main` gains one commit dated
`--start` and the branch commit never lands.

**Record:** which day the contribution lands on, and how many.

**Why:** documents the limitation that squash merges break "pending commits
count after a merge".

## Experiment 4 — ties and levels

Four uniform populations, each day carrying exactly the same number of commits,
dated from the first N dates of `commit_dates_2027.txt`. Run them in this order,
and delete the repository between runs:

| Order | Variant | Commits | Purpose |
|---|---|---|---|
| 1 | `7x30` | 210 | cheap, and deleting it proves whether a deleted repository clears the graph |
| 2 | `12x30` | 360 | decisive on ties at the maximum |
| 3 | `12x135` | 1,620 | the exact shape of the 2027 art |
| 4 | `7x135` | 945 | confirms the 30-day result scales |

```sh
cargo run -p contribmap-testkit --example make_experiment_repos -- \
    --experiment 4 --variant 12x30 --dates commit_dates_2027.txt \
    --out D:/contribmap-experiments/exp4-12x30 --email <address>
```

**Record:** for each variant, the level (colour or tooltip) GitHub shows for
every distinct day. All days have the same count, so a single level for all of
them means ties resolve consistently; differing levels mean the cut-off
comparison is not uniform, and the level model's `ties` parameter must match.

**Deleting the repository between runs is itself unverified.** GitHub recomputes
contributions asynchronously, and deleted-repository contributions are a known
grey area. After each deletion, confirm the squares are gone before pushing the
next variant. If they have not cleared within 24 hours, stop and record that
finding instead of stacking variants — two populations in one year answer
nothing.

**Note on variant `12x135`:** on a real account it is not a rehearsal, it *is*
the artwork. That is why it comes after the smaller variants.

**Background comparison (`1x230`).** One commit on each of the 230 days of 2026
that are not text days (365 − 135), generated into a **separate repository** so
that it can be deleted on its own. Pushed alongside `12x135` it fills the whole
year: 1,620 contributions on the glyphs, 230 everywhere else. This is the visual
test of the `contrast` warning — whether a busy background changes the level of
the text days. Watch which level the background takes: 230 days tied at one
commit may land mid-tone rather than at the faintest shade, which is the same
tie behaviour as above showing up in a second place.

## Experiment 5 — calendar date versus commit time zone

Three commits on three otherwise empty days:

| Commit | UTC instant | Square if GitHub uses the local date | Square if GitHub uses UTC |
|---|---|---|---|
| `D1 23:30 +05:00` | `D1 18:30Z` | `D1` | `D1` (control, not discriminating) |
| `D2 00:30 +05:00` | `D2−1 19:30Z` | `D2` | `D2−1` |
| `D3 20:00 −08:00` | `D3+1 04:00Z` | `D3` | `D3+1` |

**Record:** which square each commit lands on, and the time zone set in the
account's profile. Once `contribmap github verify --probe-day` exists (M1.2),
also record the raw `occurredAt` the API returns for each commit, next to the
square it landed on.

**Why:** the local layer assigns a commit to the date in its own UTC offset
(D5). If GitHub does the same, reconciliation agrees; if GitHub uses UTC, every
late-evening commit appears one day early and the tool must say so.

## Recording the results

Copy each result into `docs/decisions.md` under *Recorded decisions*, with the
observation date, in the shape:

```
### Experiment <n> — <name> (<YYYY-MM-DD>)

Result: <what was observed>
Applied: <what changed in the code or docs as a result, or "nothing">
```

An experiment that was not run is recorded as `not run` — never left blank and
never inferred from another result.
