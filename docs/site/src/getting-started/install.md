# Install

This page takes you from a checkout of the repository, or from a release
archive, to a working `contribmap` binary on your `PATH`.

**On this page**

- [Requirements](#requirements)
- [Build from source](#build-from-source)
- [Prebuilt release binaries](#prebuilt-release-binaries)
- [Put the binary on PATH and check it](#put-the-binary-on-path-and-check-it)
- [Shell completions and the man page](#shell-completions-and-the-man-page)

## Requirements

- **Rust.** The toolchain pinned in `rust-toolchain.toml` (channel `1.99.1`,
  with `rustfmt` and `clippy`); `rustup` installs it automatically the first
  time you run `cargo` in the repository.
- **`git` on `PATH`.** The local layer runs the `git` binary rather than
  linking a git library, so what it sees matches your own git.
- **Node.js 22 and npm** (`web/.nvmrc`) — only to build the web interface.

Nothing else is needed to build. A GitHub account is only needed at run time,
and only when the GitHub layer is enabled.

## Build from source

The web interface is embedded into the binary at build time. `web/dist/` is not
committed, so build the UI first; without it the binary still compiles but
carries a placeholder page that says how to build the UI instead of the
interface.

```sh
npm --prefix web ci
npm --prefix web run build
cargo build --release -p contribmap-cli
```

The binary is `target/release/contribmap` (`contribmap.exe` on Windows). To
install it into `~/.cargo/bin` — normally already on your `PATH` — use:

```sh
cargo install --path crates/contribmap-cli --locked
```

`cargo install` does not run the npm steps: build the UI first if you want the
real interface rather than the placeholder page.

## Prebuilt release binaries

Each tagged release attaches one archive per platform, built with the web
interface in place:

| Target | Platform | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64 | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux, ARM64 | `.tar.gz` |
| `x86_64-apple-darwin` | macOS, Intel | `.tar.gz` |
| `aarch64-apple-darwin` | macOS, Apple silicon | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows, x86-64 | `.zip` |

Archives are named `contribmap-<tag>-<target>` — for example
`contribmap-v1.0.0-x86_64-unknown-linux-gnu.tar.gz` — and each one holds the
binary plus `README.md`, `CHANGELOG.md`, `LICENSE-MIT` and `LICENSE-APACHE`. A
`SHA256SUMS` file lists the checksums of every archive in the release. Extract
the archive and put `contribmap` (or `contribmap.exe`) on your `PATH`.

## Put the binary on `PATH` and check it

`cargo install --path crates/contribmap-cli --locked` installs to
`~/.cargo/bin/contribmap`, which is normally already on `PATH`. Otherwise copy
the binary into any directory on `PATH` — `~/.local/bin` is a common choice on
Linux and macOS; on Windows, add the folder to your `PATH`.

```sh
contribmap --version
```

The command prints the version it was built from — `contribmap 1.0.0` for this
release — and exits 0. `contribmap --help` lists the subcommands.

## Shell completions and the man page

`contribmap completions <shell>` prints a completion script for `bash`, `zsh`,
`fish`, `powershell` or `elvish`. Redirect it to the file your shell reads:

```sh
contribmap completions bash
```

For example, the script goes to `~/.local/share/bash-completion/completions/contribmap`
for bash, to a file named `_contribmap` in a directory on `$fpath` for zsh, and
to `~/.config/fish/completions/contribmap.fish` for fish. In PowerShell, save
the output as `contribmap.ps1` and dot-source it from your profile; in elvish,
write the script to a file and `eval` it from your `rc.elv`.

`contribmap manpage` prints the manual page in roff format. The same page is
committed as `docs/contribmap.1`: copy it into a directory `man` searches, such
as `~/.local/share/man/man1/contribmap.1`, and run `man contribmap`. Both
outputs come from the same command definition as `--help`, and the generated
copies in `completions/` and `docs/contribmap.1` are kept in step with the
binary by a test — see [Man page and completions](../reference/man-and-completions.md)
for regenerating them.

## See also

- [Quick start](quick-start.md) — the first configuration and the first four commands.
- [CLI reference](../reference/cli.md) — every command, flag and value.
- [Man page and completions](../reference/man-and-completions.md) — installing and regenerating both.
- [Contributing](../contributing.md) — the Rust and web gates a change has to pass.
