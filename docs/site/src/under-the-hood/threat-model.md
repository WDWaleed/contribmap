# Threat model

Two surfaces, two sets of questions.

The **command line** runs as you, reads your clones and your token, and prints a
report. Its threats are inputs it did not write: a repository that is not what it
claims, a plan file that is malformed, a service that answers with something
unexpected, and the token itself — which must not end up in a report, a log line,
an error message or a cache entry.

The **local server** is a server on your own machine that reads the same private
data: contribution counts, repository names, commit subjects and, for private
repositories, the fact that they exist at all. It is only ever bound to
`127.0.0.1`, and the interesting question is not "can the internet reach it" —
it cannot — but "can something already running on this machine reach it, and
what does it get if it does".

This document is the answer for both, and the list of things it deliberately does
not answer. D18 and D21 are the rules; this is the reasoning behind them.

Part 1 is the command line (M8.3). Part 2 is the server.

**On this page**

- [Part 1 — the command line](#part-1--the-command-line)
- [Part 2 — the local server](#part-2--the-local-server)
- [Verifying it](#verifying-it)
- [The dependency audit](#the-dependency-audit)

---

# Part 1 — the command line

## Inputs that are not trusted

Every input is treated as data, never as instructions, and every one of them has
a named failure rather than a panic or a guess.

### The git log

`git log -z` with a 0x1f field separator is parsed by
`local/git/parse_log.rs`. It is read from a subprocess, so its bytes are only as
trustworthy as `git` is.

- The **subject is the last field** and `splitn` is used, so a separator that
  found its way into a commit message lands inside the subject rather than
  shifting every field after it. A commit message is the one field an attacker
  (or an unlucky paste) controls completely.
- Text that is not UTF-8 is **replaced, not rejected**: a repository with one
  odd commit is still scannable.
- Anything else — the wrong number of fields, an unreadable timestamp — is a
  `ParseError` that names the commit. A malformed record stops the scan of that
  repository and says why; it never becomes a zero.
- Property tests (`any_*`, `the_count_is_the_number_of_records`,
  `arbitrary_bytes_are_an_answer_not_a_panic`) assert that arbitrary bytes
  produce an answer and that the count is the number of records: nothing dropped,
  nothing counted twice.

A **commit message is never rendered as markup**. The terminal gets it through
`comfy-table`, which measures and pads characters; the JSON report escapes it;
the web page puts it in a text node, never as HTML. A subject containing ANSI
escapes or `<script>` is therefore a strange-looking string, not an instruction.

### The plan file

`plan.rs` parses two hand-edited formats. Neither is trusted: a date outside the
plan year, a weekday that disagrees with its date, a duplicate date, an
impossible background level, a glyph that is not exactly one character, a row
with the wrong number of fields — each is a `PlanError` naming the file, the line
and the reason. Property tests assert that arbitrary text is an answer rather
than a panic, and that every accepted date is inside the plan year.

The plan cannot make the tool do anything but draw a chart. It carries no paths,
no commands and no sizes.

### The configuration file

TOML, parsed by `toml` with `deny_unknown_fields`: an unknown key is an error
naming the key, so a typo cannot silently disable a setting. Paths in it are used
as paths — they are opened, not executed — and a `roots` entry that does not
exist is a discovery error, not a crash.

### GitHub's answers

Every response is validated field by field, and a field that is missing or of the
wrong type is a `GithubError::SchemaMismatch` naming the field. A figure is never
coerced into a plausible one: an unknown `contributionLevel` is refused rather
than mapped to the nearest known level, because a wrong level is a wrong chart.

Property tests drive all three parsers (`calendar`, `repos::breakdown`,
`types::fetch`) with generated JSON trees whose keys are drawn from the real
field vocabulary, so the parser is reached at every level. The property is that
every document produces either data or a named error — never a panic, and never a
figure invented from a document that did not say it.

### The local server's responses

Covered in Part 2. In short: the page is same-origin, the API is token-gated and
the token never appears in a response.

## The token

The token is the only secret the tool holds, and every path that could carry it
is closed:

| Where it could leak | What happens instead |
|---|---|
| Standard output or error | Never printed. `crates/contribmap-cli/tests/secrets.rs` runs every command, with and without `--verbose`, and asserts the token and a distinctive substring of it appear in neither stream. |
| An error message | The refusal is reported by status and scope ("the token was refused", "the token needs `read:user`"), never by echoing the credential. Asserted against a `401`. |
| The API cache | The cache holds GitHub's responses, never the request. Asserted by walking every file under the cache directory after a run. |
| The configuration file | Never written. There is no command that writes a token. |
| An environment variable of a child process | Nothing is put in one. With `token_source = "gh"` the token arrives through a pipe from `gh auth token`, and every `git` child is spawned with `GIT_TERMINAL_PROMPT=0` and no token at all. |
| Process memory after use | Held in a `Secret` that zeroises on drop. |
| A command line argument | Never accepted as one: `--token` does not exist, so it cannot be read out of another process's arguments. |

## The network

One host is contacted: `api.github.com`, over HTTPS, with the token in an
`Authorization: Bearer` header.

- The endpoint is a **compile-time constant**. `Client::new` uses
  `CONTRIBMAP_TEST_GRAPHQL_URL` only when the crate is built with the
  `test-support` feature; in any other build the variable does not exist. A test
  that exists only in such a build sets the variable and asserts the URL did not
  change (`a_release_build_cannot_be_pointed_at_another_host`).
- `source = "local"` makes **no request at all**, even with a token in the
  environment and a reachable endpoint. Asserted per command in `secrets.rs`.
  The commands whose subject *is* the API — `calendar`, `repos`, `reconcile`,
  `calibrate` — ask by definition, and are listed as such in the test.
- No telemetry, no update check, no analytics. The full list of queries is in
  `api.md`.

## Subprocesses

`git` and, optionally, `gh`. Both are spawned with argument arrays — never
through a shell — so a path or a branch name containing `;`, `$()` or a quote is
an argument, not a command. Each spawn has a timeout (D16) and a killed process
is reported, not waited on.

## Denial of service against yourself

A repository can be enormous, a clone can be shallow, a `git` call can hang. The
timeout covers the last; the scan is parallel and bounded (`min(cores, 8)`
repositories at once) so one slow clone cannot occupy the whole run; and a
repository that fails is reported and skipped rather than failing the command.

## What this part does not protect against

- **A malicious `git` or `gh` on your `PATH`.** The tool runs the program it is
  told to run. If that program is not the one you think it is, it has your
  privileges and your token through the pipe.
- **A malicious repository exploiting `git` itself.** The tool reads through
  `git`; a vulnerability in `git`'s own parsers is `git`'s to fix. The tool's
  contribution is to pass no untrusted string as a command and to keep its own
  parsing total.
- **Your own configuration.** `roots` can point anywhere you can read; that is
  the point of the tool.
- **A compromised crates.io dependency.** Mitigated by `cargo audit` at each
  release and by a small dependency set (see `decisions.md`), not by sandboxing.

---

# Part 2 — the local server

## What it protects against

### DNS rebinding

A page at `evil.example` can resolve its own hostname to `127.0.0.1` after the
browser has loaded it, and then issue requests that arrive at this server. The
browser is doing exactly what it was told; the request is genuinely from
`127.0.0.1`.

The defence is the `Host` header, which the browser sets from the URL the page
used and cannot be forged by the page. The server accepts only
`127.0.0.1:<port>` and `localhost:<port>`, and answers 403 to anything else. A
rebinding attempt arrives with `Host: evil.example`, so it stops there.

`tests/security.rs` asserts this with a foreign `Host` and a correct token: the
token alone is not enough.

### A forged request from another local page

A page on another port can POST to `http://127.0.0.1:<port>/api/rescan`. The
`Host` is right, so the check above passes. Two things stop it:

- **`Origin`**, which a browser always sends on a cross-origin write and which a
  page cannot set to a value it does not own. Non-`GET` requests whose `Origin`
  is present and not this server are refused with 403.
- **The token**, which the other page does not have.

Reads (`GET`) from another origin are not refused outright — the token is the
barrier — and no CORS headers are ever set, so the response cannot be read even
if the request were made. `tests/security.rs` checks both halves: the write is
403, the read is 200 with no `Access-Control-*` header.

### The token leaking

The token is 32 bytes from the OS random source, printed once in the start-up
URL as a **fragment**:

```
http://127.0.0.1:51701/#t=e47325b3…
```

Fragments are not sent in HTTP requests. That is the whole point of using one:
the token never appears in a request line (so never in a server log), never in a
`Referer` header when the page links elsewhere, and never in the browser's
history as a path or query. The page reads `location.hash` into memory and
clears it with `history.replaceState`.

API requests carry it as `Authorization: Bearer`, compared in constant time
(`security::constant_time_eq`) so that a wrong guess reveals nothing about how
much of it was right. `tests/security.rs` walks every route and asserts the
token appears in no response body and no response header, and that a truncated
token is refused.

The token lives for one run. Restarting the server makes a new one.

### Path traversal

`rust-embed` serves from an in-memory map keyed by relative path, so
`../../etc/passwd` cannot resolve to anything. That is a property of the
implementation, not a guarantee to rely on silently, so the path is also checked
before lookup — on the raw form and on its percent-decoded form, because
`%2e%2e` is a `..` to any server that decodes after routing. Backslashes are
refused for the same reason on Windows. `tests/assets.rs` covers `/../`,
`%2e%2e`, `..%2f`, `..%5c` and a missing file with an extension.

### The API cache on disk

`cache` holds GitHub's responses: repository names, including private ones, and
commit counts per day. It lives in the OS cache directory
(`%LOCALAPPDATA%\contribmap\cache` on Windows) and is protected by the operating
system's per-user permissions — nothing else is done, and nothing else is
claimed. If another user can read your home directory, they can read the cache;
that is a property of the machine, not of this tool.

`--redact` affects output, not the cache. The cache is what makes the tool
usable offline, so it holds real names.

### The token reaching a child process

With `token_source = "gh"`, the tool runs `gh auth token` and reads the token
from its standard output. `gh` is a separate process, so the token passes
through a pipe: it is in that process's memory and briefly in the kernel's
buffer. Nothing is put in an environment variable, which would be visible to
every process the tool spawns and to anything that can read `/proc`.

The token is held in a `Secret` that zeroises on drop, and it is never written
to the configuration file, a log line or an error message.

## What it deliberately does not protect against

### Another process running as you

Anything running as your user can read the API cache, read the token out of the
process's memory, or simply run `contribmap` itself. The server is not a
security boundary against your own account, and pretending otherwise would be
worse than saying so.

### Another user on the same machine

The listener is loopback only, so another user's process cannot connect to it
unless they can reach your loopback — which they cannot, on any normal system.
The cache and the configuration file are protected by file permissions, which is
the operating system's job.

### A browser extension

An extension with host permissions can read the page, including the token, and
can issue requests. Extensions run with more privilege than pages by design;
there is no defence at this layer.

### What the page does with the data

The API hands the page every number it has. If the page is modified — by you, by
an extension, by a supply-chain compromise of the front end — it can send them
anywhere. `Content-Security-Policy: default-src 'self'` limits what the page can
load and where it can connect, which is why it is set on every asset response.

### Denial of service

`POST /api/rescan` takes as long as a scan takes. Concurrent calls are
serialised by the write lock, so a page in a loop can keep the server busy. It
is your own machine and your own page; there is no rate limit.

## The headers, and why each one

| Header | Value | Why |
|---|---|---|
| `Cache-Control` | `no-store` on `/api` | A cached answer is a stale answer wearing a fresh face. |
| `Cache-Control` | `no-cache` on `index.html` | The shell must be revalidated, or a rebuilt app is never seen. |
| `Cache-Control` | `public, max-age=31536000, immutable` on hashed assets | The name changes when the bytes change. |
| `Content-Security-Policy` | `default-src 'self'` | The page loads only what it shipped with. |
| `X-Content-Type-Options` | `nosniff` | A mislabelled asset is not reinterpreted as a script. |

No `Access-Control-Allow-*` header is ever set, which is what makes the absence
of CORS a policy rather than an oversight.

## Verifying it

```
cargo test -p contribmap-server security      # Part 2: the server
cargo test -p contribmap-server assets

cargo test -p contribmap-cli --features test-support --test secrets
cargo test -p contribmap-core --lib -- properties arbitrary
cargo test -p contribmap-core --lib -- github::edge_cases
```

The tests are the specification: if one is removed, the claim above stops being
true.

## The dependency audit

Run at each release, with the tool that exists for it:

```
cargo install cargo-audit --locked     # once
cargo audit
npm --prefix web audit
```

The results of the last run are recorded in `decisions.md` under *2027-01-23 —
The security review (M8.3)*. A finding that cannot be fixed by updating is
written down there with the reason, rather than left in a build log nobody reads.

## See also

- [Design principles](design-principles.md) — the promises in user terms.
- [The local API](../reference/api.md) — the routes the server exposes.
- [Redaction](../guides/redaction.md) — what `--redact` hides.
- [Caches and staleness](../concepts/caches-and-staleness.md) — what the caches hold.
