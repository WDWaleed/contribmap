# Release checklist

The exact order a release follows. Steps 1–3 are committed; step 4 is the
owner's (a tag push cannot be undone by anyone else); steps 5–6 happen in
GitHub after the tag arrives.

## 1. Version bump

The version is one value, `[workspace.package].version` in `Cargo.toml`,
inherited by every crate (D22).

```sh
# edit Cargo.toml: version = "X.Y.Z"
cargo update --workspace
# edit web/package.json: "version": "X.Y.Z"
```

Then the gates, and `--version`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix web run lint && npm --prefix web test -- --run && npm --prefix web run build
cargo run -q -p contribmap-cli -- --version    # prints `contribmap X.Y.Z`
```

If the command line changed, regenerate the reference artifacts — the version
in the man page changes with every bump, so this is usually needed:

```sh
CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference
```

Commit: `chore(release): bump version to X.Y.Z`.

## 2. Changelog closeout

Add the milestone's notable entries under `## [Unreleased]`, then move **all**
`Unreleased` entries into `## [X.Y.Z] - <date>` and leave an empty
`## [Unreleased]` above it. Maintain the compare links at the bottom of
`CHANGELOG.md`:

- `[Unreleased]` compares from the new tag to `HEAD`;
- the new tag has its own link to the previous one.

Ask the owner for the release date (🛑 A9). The changelog follows the project
timeline, not the machine clock: the clock has read a date earlier than the
previous release before.

```sh
cargo test -p contribmap-cli --test release_consistency -- --ignored
```

Commit: `docs(changelog): update changelog for M<n> (vX.Y.Z)`. The diff must
contain only `CHANGELOG.md` (and the tracker checkbox, which is local-only).

## 3. Tag

Only after the closeout commit:

```sh
git tag -a vX.Y.Z -m "contribmap X.Y.Z"
```

The tag must equal the version in `Cargo.toml`; the release workflow refuses to
run otherwise. Check it before pushing:

```sh
GITHUB_REF_NAME=vX.Y.Z bash scripts/check-release-tag.sh
```

## 4. Push — commits first, then the tag

The owner pushes. Commits first, so the tag points at a commit that exists on
the remote:

```sh
git push origin main
git push origin vX.Y.Z
```

The tag push is what starts `.github/workflows/release.yml`.

## 5. Verify the draft release

The workflow's `guard` job checks the tag against `Cargo.toml`, the `build` job
produces one archive per platform (Linux x86_64 and aarch64, macOS x86_64 and
aarch64, Windows x86_64), and the `release` job creates a **draft** release with
`SHA256SUMS` and notes taken from the matching `CHANGELOG.md` section. A tag
with a `-` in it (`-rc.N`) is marked as a pre-release.

In the GitHub Releases page (or `gh release view vX.Y.Z`), check:

- [ ] the release is a **draft**;
- [ ] it is marked **pre-release** for a `-rc.N` tag, and not for a final one;
- [ ] five archives are attached, one per target, plus `SHA256SUMS`;
- [ ] the notes are the `CHANGELOG.md` section for this version;
- [ ] the archive for your platform runs: `contribmap --version` prints the
      version, and `contribmap --help` prints the page (the embedded UI is the
      real one, not the placeholder);
- [ ] `sha256sum -c SHA256SUMS` passes on the downloaded files.

## 6. Publish

```sh
gh release edit vX.Y.Z --draft=false
```

or the "Publish release" button on the draft.

## If the tag was wrong

A pushed tag is public. Do not move it with a force push and do not delete and
recreate it to hide the mistake: the release workflow already failed at the
guard, and the fix is a new patch version with its own tag. Rewriting a tag
after the release exists is a rewrite of a published reference.
