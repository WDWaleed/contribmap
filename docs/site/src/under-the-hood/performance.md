# Performance

This page records the measured performance of the tool — the numbers and how
to reproduce them — so that any figure quoted elsewhere comes from here.

Every figure in the project's documentation and in the `M8.2` changelog entry
comes from this file; nothing may claim a number that is not here.

**On this page**

- [The fixture](#the-fixture)
- [The numbers](#the-numbers)
- [What it was, and what the tuning bought](#what-it-was-and-what-the-tuning-bought)
- [Where the remaining time goes](#where-the-remaining-time-goes)
- [What the memory number is, and is not](#what-the-memory-number-is-and-is-not)

Reproduce with:

```text
cargo test --release -p contribmap-core --lib -- --ignored --nocapture bench
```

One test, several phases, printed as a table. One test rather than several so the
phases cannot run in parallel and distort each other: a benchmark that competes
with itself measures the machine's core count.

## The fixture

`contribmap_testkit::scale` writes **50 repositories × 200 commits = 10 000
commits** spread over 364 days, one `git fast-import` stream per repository, so
the generator's own cost never becomes the measurement. Building it takes about
16 s and is reported but not measured.

Machine: Windows 11 (10.0.26200), 8 logical cores, git 2.55.0 (A5). The
filesystem is a local SSD; `git.exe` is subject to the usual Windows process
cost, which is why a `git` call is the unit that matters below.

## The numbers

Release build, fixture cached on disk, `source = "local"`, no API involved
except in the last phase.

| phase | time | what it covered |
| --- | --- | --- |
| discovery walk | 0.009 s | 50 directories visited, 50 clone roots |
| read the clones | 1.59 s | 50 repositories described |
| cold local scan | 3.38 s | 10 000 commits from 50 repositories · 201 git calls |
| warm-cache scan | 1.30 s | 10 000 commits · 101 git calls |
| whole run (cached) | 4.67 s | 10 000 commits in the report |
| projection + analysis | 0.065 s | 365 days, 969 warnings |
| report + serialise | 0.009 s | 483.5 KB of JSON |
| API refresh (40 ms latency) | 0.138 s | 3 requests · 371 days · 40 repositories · 1 item |
| memory | 60.3 MB | highest resident set sampled |

Per repository, counting `git` processes: **4 for a cold scan, 2 for a cache
hit**, plus one `git --version` per scan rather than per repository.

## What it was, and what the tuning bought

The same fixture and machine, measured at the start of M8.2:

| phase | before | after |
| --- | --- | --- |
| discovery walk and reading the clones | 4.8 s | 1.60 s |
| cold local scan | 20.5 s / 1000 calls | 3.38 s / 201 calls |
| warm-cache scan | 33.9 s / 700 calls | 1.30 s / 101 calls |
| whole run (cached) | 47.1 s | 4.67 s |
| projection + analysis | 0.055 s | 0.065 s |
| report + serialise | 0.004 s | 0.009 s |
| API refresh | 0.134 s | 0.138 s |
| memory | 58.2 MB | 60.3 MB |

The warm scan costing **more** than the cold one (33.9 s against 20.5 s) is what
started this work. A cache that saves six of twenty `git` calls and no time is
not doing its job, and the reason was visible in the call count: eleven of the
twenty were the fingerprint, re-asking git for answers the scan had already
obtained, and the one call worth avoiding — `git log` — was one of them.

### 1. The default was one thread (the largest single effect)

`--jobs` is documented as repositories scanned *in parallel*, and D25 fixes the
default at `min(cores, 8)`. The code passed `jobs.unwrap_or(0).max(1)` to rayon,
whose `0` means "one per core", so `.max(1)` turned the default into **one
thread**: every scan before M8.2 was serial. `scan::threads` now implements D25
literally, and `the_default_parallelism_is_decision_25s` pins it.

### 2. The fingerprint stopped asking git anything

The cache key hashed fourteen `git` calls per repository. It now hashes what the
scan has already read — the refs, the shallow file, the grafts, the default
branch, the parser version and `git --version` — and makes **no** call of its own.
Four parts were removed because they were not inputs, not because they were
expensive:

- the root commits, which are a function of the refs: a commit names its parents
  and so fixes its own ancestry;
- the replacement refs, which are ordinary refs and already in the refs listing;
- `HEAD`'s object, which nothing reads — the log covers `--branches` and
  `--remotes`, and `HEAD` matters only through the default branch;
- the remote URL. `gather` reads ref *names*; which repository a clone belongs to
  is decided by matching, on every run, and is not cached. A changed URL with
  unchanged refs gathers the same commits, so a hit is the right answer. This one
  changes a test's meaning rather than only its speed:
  `extra_branches_are_an_input_and_the_remote_url_is_not`.

### 3. One question, one answer, shared

The default branch, whether a reference exists, and where `origin/HEAD` points
are answers about one namespace, so they are read together: `Refs::read` is one
`git for-each-ref` with `%(symref)`, replacing up to six `git rev-parse` probes.
`decide_default` is then a pure function over that snapshot, so the cache key and
the scan share one decision instead of computing it twice — which the old code
did, and which made a warm run cost more than a cold one.

Completeness no longer runs `rev-parse --is-shallow-repository`: the shallow file
is what git itself consults, so reading it once answers "is this shallow", "how
much of the history is here" and "has it been unshallowed" together. The shallow
and grafts paths come from one `rev-parse --git-path` call with two arguments.

### 4. Reading the clones in parallel

Two `git` processes per path, and the answers do not depend on each other, so
they are asked in parallel and folded in the order the walk found them. A disk
with two hundred clones used to spend nine seconds here before the scan it was
preparing had begun.

### 5. `git --version` once per scan

It was hashed per repository, which meant fifty processes to learn one fact that
cannot change during a run.

## Where the remaining time goes

A cache hit is now **two process spawns per repository** — `for-each-ref` and
`rev-parse --git-path` — and 1.30 s for a hundred of them means roughly 14 ms of
wall clock per spawn once eight threads are used. That is the floor for this
design: the tool spawns the user's `git` rather than linking a library (D3), and
on Windows a spawn costs what it costs.

Two consequences worth knowing:

- The scan is **spawn-bound, not data-bound**. Projection, analysis and
  serialisation together are 0.07 s of a 4.67 s run, and the JSON report for
  365 days is 0.009 s. Optimising them further would not be felt.
- A larger cache would not help much either. The gap between a cold scan
  (3.38 s) and a hit (1.30 s) is the `git log` and the two `rev-list` sets; the
  remaining 1.30 s is the price of asking git whether anything changed at all,
  and skipping that question would mean trusting a cache without checking it.

## What the memory number is, and is not

It is the process's resident set, sampled once at the end of each phase and
reported as the highest sample. It is not a peak, and it is not the allocator's
own count: the workspace forbids `unsafe`, so a counting allocator is not
available. It includes the fixture's pages and the runtime's. It is reported so
that a change which doubles the footprint is visible; it is not a promise about
any other machine.

The API phase is not a throughput measurement either: it uses a local server with
a fixed 40 ms delay per request and 40 repositories, which is below the window
limit, so it measures the request sequence the client makes — three requests for
a calendar, a breakdown and a type breakdown — rather than network speed.

## See also

- [Architecture](architecture.md) — the pipeline the numbers describe.
- [Caches and staleness](../concepts/caches-and-staleness.md) — the warm cache behind the warm scan.
- [Contributing](../contributing.md) — the gates and the benchmark command.
