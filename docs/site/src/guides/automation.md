# Automation and check

This page explains how to use `contribmap check` as a gate — in a shell script,
a pre-push hook or CI — and what each exit code means.

**On this page**

- [What check answers](#what-check-answers)
- [The exit codes](#the-exit-codes)
- [Critical findings and warnings](#critical-findings-and-warnings)
- [Degraded input](#degraded-input)
- [Options](#options)
- [A pre-push hook](#a-pre-push-hook)
- [In CI](#in-ci)

## What check answers

`contribmap check` builds the same report every other command builds and reduces
it to one answer: is anything wrong that should stop a push? It prints the
findings it counted and exits with a code:

```sh
contribmap check
```

```text
ok — nothing critical
```

It is the only command that uses exit 3, and the only one that turns degraded
input into exit 4. Everything else exits 0 on success, 1 on a runtime error and
2 on a usage or configuration error.

## The exit codes

| Exit | Meaning |
|---|---|
| `0` | nothing critical |
| `1` | a runtime error |
| `2` | a usage or configuration error — a malformed plan, an unknown key, an empty `roots` |
| `3` | a definite critical finding — or any warning when `--strict` is given |
| `4` | GitHub authentication, scope or network failure; or `check` when a decision rests on degraded input |

**Precedence.** A definite critical finding always exits 3, even when a
degraded input is also present: a definite failure is reported as one. Exit 4
means the answer is *unknown* — neither a pass nor a failure — not that the
check failed.

## Critical findings and warnings

The severities are `critical`, `warning` and `info`. Without `--strict`, only
critical findings count; with `--strict`, warnings do too. `info` findings never
count.

| Id | Severity | Meaning |
|---|---|---|
| `budget_exceeded` | critical | a text day's *certain* count is already over its target — the next push would overflow it, and a push cannot be undone |
| `text_level_lost` | critical | a past text day met its target but its level is not the top level — the picture lost a pixel |
| `token_scope` | critical | GitHub refused a field for want of permission, or a classic token is missing a scope the tool needs |
| `text_level_at_risk` | warning | a future text day is projected below the top level |
| `contrast` | warning | an unplanned day reached `contrast_warn_level` |
| `background_mismatch` | warning | a background day's level differs from its planned level |
| `eligibility_uncertain` | warning | a day's projection contains a commit whose eligibility is uncertain |
| `plan_header_mismatch` | warning | the plan file's prose disagrees with the plan |
| `ignored_email` | warning | commits were ignored because their address is not in `local.emails` |
| `stale_data` | warning | GitHub's figures come from the cache after a failed refetch |
| `actual_unavailable` | warning | the GitHub layer is unavailable; projections are commit-only |
| `breakdown_incomplete`, `scan_incomplete` | warning | a layer could not be read in full |
| `projection_unreliable`, `insufficient_data` | warning | the level model cannot be trusted for this population |
| `mismatch_past` | warning | a past day where the clone holds more commits than GitHub counted |
| `above_target`, `stray`, `future_unreflected`, `not_cloned` | info | worth knowing; never counted |

`contribmap check --strict` against the local-only fixture prints:

```text
warning  eligibility_uncertain    2027-01-03 has 1 commits whose eligibility is uncertain
```

and exits 3.

## Degraded input

A finding whose answer rests on stale GitHub data, an incomplete local scan or an
incomplete API breakdown is **not** counted as a definite failure. `check`
prints it as `unknown (<reason>)` and exits 4:

```text
unknown  text_level_lost (scan_incomplete) 2027-01-03 reached level 1 rather than the top level
```

A GitHub layer that was required and was not available is printed the same way
(`unknown  actual_unavailable …`) and also exits 4. The three reasons are
`stale`, `scan_incomplete` and `breakdown_incomplete`; see
[Completeness](../concepts/completeness.md).

## Options

- **`--strict`** — fail on warnings as well as on critical findings. A warning
  that is definite exits 3; one that rests on degraded input still exits 4.
- **`--require-fresh`** — refuse a cached answer: refetch inside the cache
  lifetime, and treat a failed refetch as exit 4.
- **`--json`** — machine-readable mode. Findings are printed the same way; on a
  clean run nothing is printed at all instead of `ok — nothing critical`. The
  exit code is unchanged.
- **`--source`, `--year`, `--target`, `--model`, `--include`, `--no-merges`,
  `--today`** — the global options, as on every command. `--today <YYYY-MM-DD>`
  is what makes a check deterministic: it treats that date as today.

```sh
contribmap check --require-fresh
```

## A pre-push hook

```sh
#!/bin/sh
# .git/hooks/pre-push — refuse the push when a day would overflow
if ! contribmap check; then
  echo "contribmap check failed; not pushing" >&2
  exit 1
fi
```

Exit 3 is still reversible before the push: drop or amend the commits. After the
push it is not — a rewritten commit stays counted, and only deleting the
repository clears it.

## In CI

```yaml
- name: Check the contribution plan
  run: contribmap check --require-fresh
  env:
    CONTRIBMAP_GITHUB_TOKEN: ${{ secrets.CONTRIBMAP_GITHUB_TOKEN }}
```

A CI job needs the token in the environment and the configuration (or
`--config`) pointing at the plan. `--require-fresh` is what makes a scheduled
run meaningful: without it a cached answer inside the cache lifetime would be
checked instead of a new fetch.

## See also

- [Your first plan](../getting-started/first-plan.md) — what `check` does with a plan.
- [Completeness](../concepts/completeness.md) — the degraded-input states.
- [Using it from other projects](using-from-other-projects.md) — the same loop from another repository.
- [Troubleshooting](troubleshooting.md) — what to do with a 401, a 403 or an unexpected exit.
