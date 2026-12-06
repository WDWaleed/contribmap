//! Keeps `CHANGELOG.md` and the crate version in agreement at every tag point.
//!
//! Run explicitly at each `M<n>.CL` closeout:
//! `cargo test -p contribmap-cli --test release_consistency -- --ignored`

const CHANGELOG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../CHANGELOG.md");

#[test]
#[ignore = "run at tag-point closeouts, not on every test run"]
fn changelog_and_crate_version_agree() {
    let text = std::fs::read_to_string(CHANGELOG)
        .unwrap_or_else(|error| panic!("{CHANGELOG} must be readable: {error}"));

    let unreleased = text
        .lines()
        .position(|line| line.trim() == "## [Unreleased]")
        .expect("CHANGELOG.md must contain an `## [Unreleased]` heading");

    let released = text.lines().enumerate().find_map(|(index, line)| {
        let rest = line.trim().strip_prefix("## [")?;
        let end = rest.find(']')?;
        let version = &rest[..end];
        (version != "Unreleased").then(|| (index, version.to_owned()))
    });

    match released {
        Some((index, version)) => {
            assert_eq!(
                version,
                env!("CARGO_PKG_VERSION"),
                "the newest released heading in CHANGELOG.md must equal the crate version"
            );
            assert!(
                unreleased < index,
                "`## [Unreleased]` must appear above the newest release"
            );
        }
        None => assert_eq!(
            env!("CARGO_PKG_VERSION"),
            "0.0.0",
            "no released section exists yet, so the version must still be 0.0.0"
        ),
    }
}
