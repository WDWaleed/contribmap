# Refreshing and caching

This page explains the difference between a refresh and a rescan, what each one
writes, when a refresh is refused, and how to inspect or clear the caches.

**On this page**

- [Refresh and rescan](#refresh-and-rescan)
- [The commands](#the-commands)
- [When a refresh is refused](#when-a-refresh-is-refused)
- [Lifetimes](#lifetimes)
- [Inspecting and clearing](#inspecting-and-clearing)

## Refresh and rescan

The report has two inputs that can change without the code changing: GitHub's
figures and your clones. Each has its own way to be brought up to date, and each
touches only its own half:

| Action | Refreshes | Writes | Command line | API |
|---|---|---|---|---|
| **Refresh** | GitHub's figures | the API cache | `--refresh` | `POST /api/refresh` |
| **Rescan** | the local scan | the scan cache | `contribmap scan` | `POST /api/rescan` |
| **Rediscover** | the discovery walk | the discovery cache | `contribmap discover --rediscover` | — |

A refresh never touches the local scan, and a rescan never touches GitHub's
figures, so neither can quietly change the other half. A failed refresh leaves
the previous figures in place, marked stale.

`contribmap scan --fetch` goes one step further on the local side: it runs
`git fetch --all --prune` in every clone first, which contacts the remotes, and
then scans.

## The commands

```sh
contribmap status --refresh
```

Refetches GitHub's figures even inside the cache lifetime. With `source =
"local"` there is no GitHub layer to refresh, so the flag is a no-op.

```sh
contribmap status --no-cache
```

Ignores the API and scan caches for this one run — neither read nor written.

```sh
contribmap scan
```

Scans the clones again and writes the scan cache.

```sh
contribmap discover --rediscover
```

Ignores the cached walk and reads the disk again.

## When a refresh is refused

The local API refuses a request that the server's configuration cannot serve:

- `POST /api/refresh` on a server started with `--source local` is refused with
  `400 no_github_layer` — there is no GitHub layer to refresh.
- `POST /api/rescan` on a server started with `--source github` is refused with
  `400 no_local_layer` — there are no clones to scan.

On the command line the same mismatch is a configuration error or a no-op
rather than an HTTP status: `contribmap repos` refuses with `--source local`
(`repos compares clones with GitHub; run it with --source both or github`), and
`contribmap calibrate` refuses without the GitHub calendar (`calibration needs
GitHub's calendar; run with --source both or github`).

## Lifetimes

| Setting | Default | Applies to |
|---|---|---|
| `github.api_cache_ttl_minutes` | 30 | API responses for the current year |
| `github.past_year_ttl_hours` | 24 | API responses for a year that is already over |

Inside the lifetime a run answers from the cache and does not call GitHub. A
year that is already over changes rarely, hence the longer lifetime. The scan
cache has no time-based lifetime: an entry is used while its fingerprint still
matches — the refs, the shallow state, grafts, the default branch, the
classification inputs, the git and parser versions — and re-scanned when
anything it depends on has moved.

When GitHub cannot be reached, the last response is served marked `stale` with
its age and a `stale_data` warning; `--require-fresh` on `check` refuses a
cached answer and treats a failed refetch as exit 4. The details are in
[Caches and staleness](../concepts/caches-and-staleness.md).

## Inspecting and clearing

```sh
contribmap cache info
```

Prints the cache root and, for each cache, its file count and size.

```sh
contribmap cache clear
```

Removes all three caches; `--api`, `--scan` or `--discovery` removes one. Every
entry is rebuilt on demand, so clearing loses nothing.

## See also

- [Caches and staleness](../concepts/caches-and-staleness.md) — what each cache holds and why.
- [The local API](../reference/api.md) — `POST /api/refresh` and `POST /api/rescan`.
- [Configuration](../reference/configuration.md) — the TTL keys and `CONTRIBMAP_CACHE_DIR`.
- [Automation and check](automation.md) — `--require-fresh`.
