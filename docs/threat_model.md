# Threat model — the local server

`contribmap serve` is a server on your own machine that reads private data: your
contribution counts, repository names, commit subjects and, for private
repositories, the fact that they exist at all. It is only ever bound to
`127.0.0.1`, and the interesting question is not "can the internet reach it" —
it cannot — but "can something already running on this machine reach it, and
what does it get if it does".

This document is the answer, and the list of things it deliberately does not
answer. D18 is the rule; this is the reasoning behind it.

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
cargo test -p contribmap-server security
cargo test -p contribmap-server assets
```

The tests are the specification: if one is removed, the claim above stops being
true.
