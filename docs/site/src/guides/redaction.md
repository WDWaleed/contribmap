# Redaction

This page explains what `--redact` hides, what it leaves readable, when to use
it, and what it cannot hide.

## What `--redact` does

`--redact` on the command line — or `redact = true` in the configuration, or
`CONTRIBMAP_REDACT=1` — runs one redactor over every string the tool is about to
print or serialise. Every occurrence of a registered term becomes a stable
pseudonym of the form `redacted-<short hash>`:

```sh
contribmap day 2027-01-03 --redact
```

```text
2027-01-03
role         text
actual       unknown (no GitHub data for this day)

local · redacted-4d3d5656
  12:00:00 13c3006 redacted-de9ffd39 redacted-3a1bb3e7  [unpushed uncertain(unmatched,default_branch,relationship)]

last commit  redacted-4d3d5656 13c3006 2027-01-03T12:00:00+00:00

projected    1 · level 1  (provenance projection; uncertain 1)
             commit-only: no GitHub layer in this run

reconciliation  unknown (1 repositories compared)
  redacted-4d3d5656 local 0 · api — · delta — · unknown
```

The pseudonyms are short salted hashes: the salt is created on first use and
kept beside the caches, so the same repository gets the same pseudonym in every
document and two redacted outputs can still be compared with each other. They
differ between machines — the hashes above come from one install's salt.

## What is hashed

| Class | Examples |
|---|---|
| repository names | `owner/name` in the API, the scan, the graph and every export |
| paths and URLs | clone paths, repository URLs, the remote URL |
| the GitHub login and owners | the viewer's login, repository owners |
| branch, ref and tag names | `main`, `refs/heads/…`, remote-tracking refs |
| author names and e-mail addresses | the commit author, the addresses in `local.emails` |
| commit subjects | the commit message's first line |
| error messages | errors are built from redacted components or pass through the redactor |

It applies everywhere the tool writes: the terminal output, `--json`, `export`,
`--verbose` logs, every API route and every payload the web interface receives.
In the web interface the footer shows a `redacted` marker when redaction is on.

## What stays readable

Counts, dates, levels, glyphs, plan roles, the target, the year, model names,
warning ids, schema versions and the shape of the year stay as they are — the
report is still a report. A redacted graph shows the same pattern of days as an
unredacted one.

## What it cannot hide

- **Counts and dates.** A redacted report still says how many contributions a
  day had and when. If the counts or the dates are the secret, redaction is not
  the tool for it.
- **The shape of the plan.** Glyphs and text days stay visible; the plan file is
  not redacted.
- **Short terms.** A term shorter than three characters is not replaced —
  redaction would shred the report without protecting anything.
- **What you already published.** A commit subject or a repository name that is
  public on GitHub is public; redaction only changes what `contribmap` prints.

## When to use it

- Screenshots and issues: every screenshot in this book was made with `--redact`
  from a fixture.
- Shared terminals, recordings and logs.
- Pasting `--json` output into a chat, a ticket or a document.
- Running `contribmap serve --redact` when the page will be looked at over a
  shoulder or shared as a picture.

## How it is checked

Redaction is verified by a leak test over a fixture full of distinctive
identifiers: every payload, stdout and stderr is scanned for any of those
identifiers in plain, percent-encoded and other-path-separator form, and the
test fails if one survives. A term is redacted because it was registered — it
was registered because the report is about to print it — and matching is
case-insensitive and covers the forms a term takes inside a URL or a path.

## See also

- [The web interface](web-interface.md) — the `redacted` marker and `serve --redact`.
- [Output formats](../reference/output-formats.md) — what `--redact` changes in JSON and CSV.
- [Threat model](../under-the-hood/threat-model.md) — what the tool protects against.
- [Configuration](../reference/configuration.md) — `redact`, `CONTRIBMAP_REDACT`.
