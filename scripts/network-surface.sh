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
    grep -rInE 'https?://[A-Za-z0-9._-]+' "$root" \
        --include='*.rs' --include='*.toml' 2>/dev/null |
        grep -v '/tests/' |
        grep -v 'network-surface: allow' |
        while IFS= read -r line; do
            host=$(printf '%s' "$line" | grep -oE 'https?://[A-Za-z0-9._-]+' | sed -E 's#^https?://##')
            case "$host" in
                api.github.com | 127.0.0.1 | localhost) ;;
                *) echo "VIOLATION: $line" ;;
            esac
        done
}

if [ "${1:-}" = "--self-test" ]; then
    # A relative path keeps this working on Windows, where an absolute scratch
    # path under the drive root is refused by some shells' delete guards.
    root=target/network-surface-selftest
    rm -rf "$root"
    mkdir -p "$root/tests"
    printf 'const OK: &str = "https://api.github.com/graphql";\n' >"$root/allowed.rs"
    printf 'const BAD: &str = "https://example.com/steal";\n' >"$root/denied.rs"
    printf 'const BAD: &str = "https://example.com/steal";\n' >"$root/tests/test_code.rs"

    hits=$(scan_hosts "$root" || true)
    rm -rf "$root"

    if [ "$(printf '%s\n' "$hits" | grep -c VIOLATION || true)" != "1" ]; then
        echo "self-test FAILED: expected exactly one violation (the denied host, not the allowed one and not test code)" >&2
        echo "$hits" >&2
        exit 1
    fi
    case "$hits" in
        *denied.rs*) ;;
        *)
            echo "self-test FAILED: the violation was not the file it should have been" >&2
            exit 1
            ;;
    esac
    echo "self-test passed: the scanner flags a foreign host, ignores the allowed host and ignores test code"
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
