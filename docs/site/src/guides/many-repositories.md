# Many repositories

This page explains how the local layer finds your clones, which clones are
scanned and which are left out, and what the report says about repositories
GitHub knows that you have not cloned.

**On this page**

- [How clones are found](#how-clones-are-found)
- [Choosing what is scanned](#choosing-what-is-scanned)
- [E-mail addresses and ignored commits](#e-mail-addresses-and-ignored-commits)
- [Repositories GitHub knows that you have not cloned](#repositories-github-knows-that-you-have-not-cloned)
- [The commands](#the-commands)
- [Scanning in parallel](#scanning-in-parallel)

## How clones are found

The local layer takes clones from two sources, in this order:

1. **Explicit paths** — every `[[local.repo]]` entry that is not excluded;
2. **The walk** — clones under `local.roots`, found once by walking each root
   to `max_depth` (default 4).

The walk is a one-time discovery: `contribmap discover` walks the roots and
caches where the clones are; later runs re-check only the cached paths until a
branch moves or you ask for a new walk with `contribmap discover --rediscover`.
The walk does not follow symlinks, does not descend into a clone it already
found, and de-duplicates worktrees. `exclude_globs` prunes paths during the walk
— the example configuration excludes `**/node_modules/**` and `**/target/**`.

`roots` must name somewhere to look: `source = "local"` with an empty `roots`
and no included `[[local.repo]]` is a usage error (exit 2).

## Choosing what is scanned

| Setting | Default | Effect |
|---|---|---|
| `local.roots` | `[]` | folders walked for clones |
| `local.max_depth` | `4` | how deep the walk goes below each root |
| `local.exclude_globs` | `[]` | paths pruned during the walk |
| `[[local.repo]] path` | — | a clone outside the roots |
| `[[local.repo]] exclude` | `false` | leave a clone the walk found out of the scan |
| `[[local.repo]] pages_site` | `false` | your assertion that the repository has a project site, so `gh-pages` commits can be eligible |
| `local.extra_projection_branches` | `[]` | branches whose commits are classified rather than counted twice — a classification aid only |

Exclusions are configuration-only: there is no command-line exclude. A clone is
matched to a GitHub repository by its normalised remote URL; fork status,
ownership and your relationship to the repository come from the matched GitHub
repository, and are `unknown` for an unmatched clone.

`extra_projection_branches` never establishes eligibility — it only tells the
scan that a branch's commits are already counted by GitHub, so they are not
projected a second time.

## E-mail addresses and ignored commits

`local.emails` is the list of author addresses that count as you. A local commit
is yours only if its author e-mail (case-insensitive) is in the list; commits
with any other address go to the `ignored.email` bucket, listed with counts per
repository and never silently dropped. `status` shows the total in its footer
(`ignored by e-mail N`) and the report carries the per-repository counts.

An empty `local.emails` does not exclude everything silently: eligibility then
reports `unknown(identity_unknown)` rather than assuming an identity. The actual
layer needs no e-mail list at all.

## Repositories GitHub knows that you have not cloned

GitHub's repository list — your repositories and the repositories seen in your
contributions — is used to match clones and to report the repositories that
contributed in the window and have **no clone**. Those are listed under
`not_cloned`: their commits still appear in GitHub's calendar, which is why
"GitHub counted 30, I see 28" is not automatically a mismatch. They are excluded
from the like-for-like comparison because there is nothing to scan.

`status` counts them in its footer (`not cloned N`) and raises the `not_cloned`
info warning; the report's `not_cloned` list names them.

## The commands

```sh
contribmap discover
```

Walks the configured roots and reports how many roots, clones and directories it
visited, how many bare repositories it skipped, how long it took, and whether
the cache was written.

```sh
contribmap discover --rediscover
```

Ignores the cached walk and reads the disk again.

```sh
contribmap scan
```

Reads the clones' refs and reports a table: repositories, commits, and the
commits by state (`on_remote_default_branch`, `unpushed`, `pending`), commits
ignored by e-mail and merge commits, repositories that could not be scanned, and
the duration.

```sh
contribmap scan --fetch
```

Runs `git fetch --all --prune` in every clone first — this contacts the remotes
— and says so on stderr. Then scans as usual.

`contribmap repos` (with the GitHub layer) lists every clone next to the GitHub
repository it matched, its default branch, its remote, its commits by state and
whether it is matched, unmatched or local-only — followed by the `not_cloned`
list. It needs the GitHub layer: with `--source local` it refuses with `repos`
compares clones with GitHub; run it with `--source both` or `--source github`.

## Scanning in parallel

`local.jobs` sets how many repositories are scanned at once; the default is
`min(CPU cores, 8)` and `--jobs <N>` overrides it for one run. A repository that
times out (`local.git_timeout_secs`, default 60) or fails to scan is reported in
`scan_errors` and skipped — never fatal, and its dates are marked incomplete so
the local figures are treated as lower bounds. See
[Completeness](../concepts/completeness.md).

## See also

- [Configuration](../reference/configuration.md) — every `[local]` key.
- [Caches and staleness](../concepts/caches-and-staleness.md) — the discovery and scan caches.
- [Completeness](../concepts/completeness.md) — what a failed or shallow scan changes.
- [The two layers](../concepts/the-two-layers.md) — what the scan covers.
- [Troubleshooting](troubleshooting.md) — when a clone is not found.
