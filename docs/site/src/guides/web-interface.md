# The web interface

`contribmap serve` starts a server on `127.0.0.1` and prints one line:

```
http://127.0.0.1:51701/#t=e47325b3881f77688de35eb7e66103f0a07b4d87193bf9827ccc2244a96e2f0e
```

Open it. The token after `#` is a URL fragment: the browser never sends it in a
request, the page reads it, keeps it for the tab and presents it as
`Authorization: Bearer <token>` on every API call. The server builds the
pipeline once at start-up, so a page load is instant and two panels cannot
disagree about the same number.

```
contribmap serve [--port <n>] [--open] [--config <file>] [--source <mode>] [--redact]
```

`--port 0` (the default) asks the operating system for a free port. `--open`
opens a browser; the configuration's `[server] open` does the same.

## What is on the page

### Header

A small grid mark beside the title, then the year, the target and the layers the
report was built from, with two badges and a theme switch:

- **Data age** — how long ago GitHub's figures were fetched, and whether they
  are marked `stale`.
- **Projected** — the level model in use. Every projected number carries a
  provenance badge: `projection` or `derived`, never the quiet default that a
  GitHub count gets.
- **Theme button** — the sun/moon icon button switches the dark and light
  theme. The first load follows `prefers-color-scheme`; a choice is remembered
  per tab.

### The graph

The graph is the page's main card: a header row with the year's title, the day
count and the current view, and the legend on the right. The year is drawn the
way GitHub draws it: seven rows, one column per week, with month labels. A cell
is filled from the level — GitHub's own for an actual day, the configured
`[palette]` for a projected, plan or diff day.

Marking never relies on colour alone:

- a **text day** is ringed;
- a day the plan has **lost or is about to lose** is ringed in its own stroke;
- a day with **future-dated commits** carries a corner dot;
- a **projected** day is hatched — never counted;
- the `T` toggle draws the text-day glyph in the cell, for readers who cannot
  see the ring.

The focused cell is ringed in the accent colour while the graph has focus, and
hovering a cell lifts it slightly.

Move with the **arrow keys**, **Home**/**End** for the ends of the year,
**Enter** or **Space** to open the day's drawer. The focused cell is announced
with its date, counts, level and, where relevant, the projection's arithmetic.

### Controls

The controls sit in one card with two groups. The **View** row changes only what
is drawn; it never asks the server for anything:

| Control | Values |
|---|---|
| **View** | `actual` — what GitHub shows; `projected` — the same plus the local-only terms; `plan` — what the plan intends; `diff` — where plan and data disagree |
| **Letters** | draw the text-day glyph in the cell |

The **Data** group below it holds the requests — the caption says so: changing
these asks the server, and it answers or refuses. The server holds one pipeline
built from one configuration, so it checks a request against what it loaded
rather than rebuilding behind a page load. A value that matches is accepted; a
value that differs is refused with `unsupported_override` and the message is
shown above the graph rather than swallowed:

| Control | Requests |
|---|---|
| **Target** | a different `target_contributions` |
| **Source** | `both`, `github` or `local` |
| **Includes** | which of `unpushed`, `pending`, `unreflected_future` the projection adds |
| **Merges** | whether merge commits count |
| **Model** | `active_day_quartiles` or `quarters_of_max` |
| **Year** | another plan year |

**Refresh** (`POST /api/refresh`) refetches GitHub's figures and writes only the
API cache. **Rescan** (`POST /api/rescan`) scans the clones again and writes
only the scan cache. Neither can quietly change the other half; a failed refresh
leaves the previous figures in place.

### The day drawer

Click a cell (or press Enter) for one day in full: a panel with the date, the
plan's word for the day and a close button at the top, then four sections, each
in its own card:

1. **GitHub (actual)** — the count, level and colour as returned, the
   per-repository commit split, the per-type itemisation (issues, pull requests,
   reviews, repositories created) with each type's completeness, and the part
   that no repository explains.
2. **Local clones** — the commits found, each with its state (on the default
   branch, unpushed, pending, future-dated), eligibility and reason, and a copy
   button for the full SHA.
3. **Projection** — the projected count, the model, and its historical and
   holdout fit with the number of active days each was measured on.
4. **Reconciliation** — the like-for-like comparison between the two layers,
   with the blockers listed when the two may not be compared at all.

### Panels

- **Summary** — the year's figures as stat cards, each with its provenance badge
  and a thin progress bar where a fraction exists, and the detail a table of
  numbers cannot express: whether the API breakdown covered the year, whether
  every clone was readable, the age of GitHub's data and what the model was
  fitted on.
- **Warnings** — critical first. Each has a severity, the report's own message,
  and, when it names a day, a button that moves the graph's cursor there.
- **Distribution** — commit contributions per repository on the text days.
  Commit-only by construction, and labelled so.
- **Notices** — the two lists a reader needs when a number looks wrong:
  commits ignored because their author address is not one of yours, and
  repositories GitHub knows that have no local clone.

### Footer and About

The footer shows the version, `schema_version`, the viewer's login and a
`redacted` marker when redaction is on. **About and privacy** expands the
privacy statement (D27).

## Redaction

`contribmap serve --redact` (or `redact = true`) applies the same redactor the
command line uses to every API payload: repository names, paths, the login,
branch names and commit subjects become stable salted pseudonyms. Two redacted
payloads can still be compared with each other.

## When the page is not the full picture

- **The placeholder page.** `web/dist` is not committed, so a binary built
  without `npm --prefix web run build` embeds a placeholder that says how to
  build the UI. Release builds always carry the real page.
- **A degraded start.** When GitHub could not be reached and
  `allow_local_fallback` is on, the server starts anyway; the report carries
  the `actual_unavailable` banner and `commits_only` labelling, and
  `/api/calendar` answers `502` rather than an empty calendar.
- **A reload.** The token is kept for the tab in `sessionStorage`, so a reload
  works and a closed tab forgets it.

## Keyboard summary

| Key | Where | Effect |
|---|---|---|
| ← ↑ → ↓ | graph | move by day or week |
| Home / End | graph | first / last day of the year |
| Enter / Space | graph | open the day's drawer |
| Esc | drawer | close it; focus returns to the cell it was opened from |
| Tab | anywhere | move through controls and panels |
