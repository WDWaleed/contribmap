#!/usr/bin/env bash
# Mechanical enforcement of the network rules (§0 rule 11, D21, D27).
#
#   1. The binary links exactly one outbound HTTP client family, and none of the
#      denied ones.
#   2. The default feature set never enables `test-support`, the only way to
#      point the client at another host.
#   3. No URL literal in non-test code names a host other than api.github.com,
#      127.0.0.1 or localhost.
#
# "Non-test" means five things, each for a reason that holds:
#   * files under a `tests/` directory are integration tests;
#   * files under an `examples/` directory are Cargo examples: built only by
#     `--example`, never linked into a released binary (the e2e fixture builder
#     lives in one, and it must name github.com to re-point a clone's origin);
#   * a file is scanned only up to its `#[cfg(test)] mod`, because a test module
#     is compiled out of the shipped binary — and only up to a *module*, so a
#     `#[cfg(test)]` helper in the middle of a file does not hide what follows;
#   * a file that carries `#![cfg(test)]` is a test-only module — declared as
#     `#[cfg(test)] mod <name>;` in its parent, so compiled out of the shipped
#     binary just the same (`bench.rs`, `github/edge_cases.rs`);
#   * comment-only lines are skipped: a comment cannot open a socket.
#
# Every host on a line is checked, not just the first: an `Origin` check names
# both loopback spellings on one line, and treating that as one unparsable host
# reported a line that is entirely allowed.
#
# Run with `--self-test` to prove the third check actually rejects a violation;
# a scanner that cannot fail is worse than no scanner.
#
# A line may be exempted from check 3 with a trailing comment
# `// network-surface: allow <reason>`, which keeps the exemption visible in
# review rather than in a list nobody reads.

set -euo pipefail

# Crates that would add a second outbound HTTP stack, or replace the pinned one.
DENIED_CRATES='reqwest|hyper-tls|native-tls|isahc|curl|surf|attohttpc|minreq|awc|hreq'
# The only outbound client the project allows. The local server's axum/hyper
# stack is permitted separately and is not counted here.
CLIENT_FAMILIES='ureq'

ALLOWED_HOSTS='api\.github\.com|127\.0\.0\.1|localhost'

failures=0
fail() {
    echo "::error::$*" >&2
    failures=$((failures + 1))
}

note() {
    echo "  $*"
}

# --- check 3, as a function so the self-test can exercise it -----------------
scan_hosts() {
    local root=$1
    find "$root" -type f \( -name '*.rs' -o -name '*.toml' \) \
        -not -path '*/tests/*' -not -path '*/examples/*' -print0 2>/dev/null |
        while IFS= read -r -d '' file; do
            awk -v file="$file" '
                # The test module: everything from here on is compiled out.
                armed {
                    if ($0 ~ /^[[:space:]]*#\[/) { next }
                    if ($0 ~ /^[[:space:]]*mod[[:space:]]/) { exit }
                    armed = 0
                }
                /^[[:space:]]*#\[cfg\(test\)\][[:space:]]*$/ { armed = 1; next }
                # A file that carries `#![cfg(test)]` is a test-only module:
                # compiled out of the shipped binary the same way, so nothing
                # in it can make a request from a release build.
                /^[[:space:]]*#!\[cfg\(test\)\][[:space:]]*$/ { exit }
                # A comment cannot make a request.
                /^[[:space:]]*(\/\/|\/\*|\*)/ { next }
                { print file ":" FNR ":" $0 }
            ' "$file"
        done |
        grep -E 'https?://[A-Za-z0-9._-]+' |
        grep -v 'network-surface: allow' |
        while IFS= read -r line; do
            # Every host on the line, not only the first.
            offending=''
            for host in $(printf '%s' "$line" |
                grep -oE 'https?://[A-Za-z0-9._-]+' |
                sed -E 's#^https?://##'); do
                case "$host" in
                    api.github.com | 127.0.0.1 | localhost) ;;
                    *) offending="$host" ;;
                esac
            done
            if [ -n "$offending" ]; then
                echo "VIOLATION: $line"
            fi
        done
}

if [ "${1:-}" = "--self-test" ]; then
    # A relative path keeps this working on Windows, where an absolute scratch
    # path under the drive root is refused by some shells' delete guards.
    root=target/network-surface-selftest
    rm -rf "$root"
    mkdir -p "$root/tests" "$root/examples"
    printf 'const OK: &str = "https://api.github.com/graphql";\n' >"$root/allowed.rs"
    printf 'const BAD: &str = "https://example.com/steal";\n' >"$root/denied.rs"
    printf 'const BAD: &str = "https://example.com/steal";\n' >"$root/tests/test_code.rs"

    # A comment cannot make a request.
    printf '/// Accepts https://example.com/forms like this one.\n' >"$root/comment.rs"

    # A test module is compiled out of the shipped binary.
    printf '#[cfg(test)]\nmod tests {\n    const BAD: &str = "https://example.com/steal";\n}\n' \
        >"$root/test_module.rs"

    # But a `#[cfg(test)]` *helper* must not hide the code that follows it.
    printf '#[cfg(test)]\nfn helper() {}\nconst BAD: &str = "https://example.com/steal";\n' \
        >"$root/test_helper.rs"

    # A file that carries `#![cfg(test)]` is a test-only module (declared as
    # `#[cfg(test)] mod name;` in its parent), compiled out of the shipped
    # binary just like a `#[cfg(test)] mod` block. A doc comment may come
    # before the inner attribute.
    printf '//! A test-only module.\n\n#![cfg(test)]\n\nconst BAD: &str = "https://example.com/steal";\n' \
        >"$root/test_only_file.rs"

    # Two allowed hosts on one line is still allowed. The `Origin` check names
    # both loopback spellings on one line, and reading only the first match made
    # the pair look like one unknown host.
    printf 'fn ok(a: u16) -> bool { a == 1 && ("http://127.0.0.1:x" == "" || "http://localhost:x" == "") }\n' \
        >"$root/two_allowed.rs"

    # But one allowed and one denied on the same line is still a violation.
    printf 'const BAD: &str = "https://api.github.com/x https://example.com/steal";\n' \
        >"$root/mixed.rs"

    # An example is built by `--example` and never linked into a release.
    printf 'const GH: &str = "https://github.com/octocat/alpha";\n' >"$root/examples/fixture.rs"

    hits=$(scan_hosts "$root" || true)
    rm -rf "$root"

    if [ "$(printf '%s\n' "$hits" | grep -c VIOLATION || true)" != "3" ]; then
        echo "self-test FAILED: expected exactly three violations (a plain one, one after a test helper, and a mixed line)" >&2
        echo "$hits" >&2
        exit 1
    fi
    case "$hits" in
        *denied.rs*) ;;
        *)
            echo "self-test FAILED: the plain violation was not reported" >&2
            exit 1
            ;;
    esac
    case "$hits" in
        *test_helper.rs*) ;;
        *)
            echo "self-test FAILED: a test helper hid the code after it" >&2
            exit 1
            ;;
    esac
    case "$hits" in
        *mixed.rs*) ;;
        *)
            echo "self-test FAILED: a denied host on a line that also names an allowed one was not reported" >&2
            exit 1
            ;;
    esac
    case "$hits" in
        *comment.rs* | *test_module.rs* | *test_only_file.rs* | *tests/test_code.rs* | *two_allowed.rs* | *examples/fixture.rs*)
            echo "self-test FAILED: a comment, test code, a test-only file, an example or a pair of allowed hosts was reported" >&2
            exit 1
            ;;
    esac
    echo "self-test passed: foreign hosts are caught (including one hidden on a shared line), comments, test code, test-only files, examples and allowed pairs are not"
    exit 0
fi

echo "network surface"

# --- check 1 ----------------------------------------------------------------
crates=$(cargo tree -e normal -p contribmap-cli --prefix none --no-dedupe |
    awk 'NF { print $1 }' | sort -u)

denied=$(printf '%s\n' "$crates" | grep -E "^($DENIED_CRATES)$" || true)
if [ -n "$denied" ]; then
    fail "denied HTTP crate(s) linked into contribmap-cli: $(printf '%s' "$denied" | tr '\n' ' ')"
else
    note "no denied HTTP crates"
fi

families=$(printf '%s\n' "$crates" | grep -cE "^($CLIENT_FAMILIES)$" || true)
if [ "$families" -gt 1 ]; then
    fail "more than one outbound HTTP client family: $families"
elif [ "$families" -eq 0 ]; then
    note "no outbound client yet (ureq arrives at M1.2)"
else
    note "one outbound client family: ureq"
fi

# --- check 2 ----------------------------------------------------------------
features=$(cargo tree -e features -p contribmap-cli --prefix none 2>/dev/null || true)
if printf '%s' "$features" | grep -q 'test-support'; then
    fail "the default feature set of contribmap-cli enables test-support"
else
    note "test-support is off in the default feature set"
fi

# --- check 3 ----------------------------------------------------------------
violations=$(scan_hosts crates || true)
if [ -n "$violations" ]; then
    while IFS= read -r line; do fail "$line"; done <<<"$violations"
else
    note "no foreign host literals in non-test code"
fi

if [ "$failures" -ne 0 ]; then
    echo "network surface: $failures failure(s)" >&2
    exit 1
fi
echo "network surface: ok"
