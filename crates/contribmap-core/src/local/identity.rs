//! Saying "this clone is that GitHub repository" (M2.1).
//!
//! A remote URL is not a reliable identity: it can carry credentials, a port, a
//! trailing `.git`, the wrong case, or point at a host that is not GitHub at all.
//! [`normalise_remote`] turns the forms Git accepts into one
//! [`RepoKey`], and returns `None` for anything that cannot be a GitHub
//! repository — an Enterprise host, a bare path, a URL for another service.
//!
//! Nothing here echoes the input. A URL with a token in it must not reach an
//! error message, a log or a report.

use crate::model::RepoKey;

/// The host that counts. Anything else never matches.
const HOST: &str = "github.com";

/// Normalises a remote URL to a repository key.
///
/// Accepts `https://github.com/o/r`, `https://github.com/o/r.git`,
/// `https://user:secret@github.com/o/r`, `git@github.com:o/r.git`,
/// `ssh://git@github.com/o/r` and `ssh://git@github.com:22/o/r`.
///
/// Returns `None` for a host that is not `github.com`, for a path that is not
/// exactly `owner/name`, and for anything that does not parse.
#[must_use]
pub fn normalise_remote(url: &str) -> Option<RepoKey> {
    let url = url.trim();
    if url.is_empty() {
        return None;
    }

    let (host, path) = split_host_and_path(url)?;
    if !host.eq_ignore_ascii_case(HOST) {
        return None;
    }

    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let path = path.trim_end_matches('/');

    let (owner, name) = path.split_once('/')?;
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return None;
    }

    Some(RepoKey::new(owner, name))
}

/// The remote to trust, and the key it gives.
///
/// `origin` wins when it names a GitHub repository; `upstream` is consulted only
/// when `origin` does not. The name is returned so `repos` can say which remote
/// the match came from rather than leaving the user to guess.
#[must_use]
pub fn match_remote(remotes: &[(String, String)]) -> Option<(String, RepoKey)> {
    for wanted in ["origin", "upstream"] {
        if let Some((name, url)) = remotes
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(wanted))
        {
            if let Some(key) = normalise_remote(url) {
                return Some((name.clone(), key));
            }
        }
    }
    None
}

/// Splits a remote URL into its host and its path.
///
/// Three shapes are handled, in this order: a URL with a scheme, the `scp`-like
/// `user@host:path` form Git still prefers, and a bare `host/path`.
fn split_host_and_path(url: &str) -> Option<(String, String)> {
    if let Some((_, rest)) = url.split_once("://") {
        let rest = strip_credentials(rest);
        let (authority, path) = rest.split_once('/')?;
        let host = authority
            .split_once(':')
            .map_or(authority, |(host, _)| host);
        return Some((host.to_string(), path.to_string()));
    }

    // `git@github.com:owner/name.git` — no scheme, and the first colon separates
    // the host from the path. A leading slash means a local path, not a remote.
    if url.starts_with('/') || url.starts_with('.') {
        return None;
    }
    let rest = strip_credentials(url);
    let (authority, path) = rest.split_once(':')?;
    if authority.contains('/') {
        return None;
    }
    Some((authority.to_string(), path.to_string()))
}

/// Drops `user:password@` from the front of an authority.
fn strip_credentials(text: &str) -> &str {
    match text.split_once('@') {
        Some((_, rest)) => rest,
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(url: &str) -> Option<String> {
        normalise_remote(url).map(|key| key.0)
    }

    #[test]
    fn every_form_git_accepts_normalises_to_one_key() {
        for url in [
            "https://github.com/owner/repo",
            "https://github.com/owner/repo.git",
            "https://github.com/owner/repo/",
            "http://github.com/owner/repo",
            "git@github.com:owner/repo.git",
            "git@github.com:owner/repo",
            "ssh://git@github.com/owner/repo",
            "ssh://git@github.com:22/owner/repo.git",
            "git://github.com/owner/repo.git",
        ] {
            assert_eq!(key(url).as_deref(), Some("owner/repo"), "{url}");
        }
    }

    #[test]
    fn case_is_ignored_on_the_host_and_the_path() {
        assert_eq!(
            key("https://GitHub.com/Owner/Repo.git").as_deref(),
            Some("owner/repo")
        );
        assert_eq!(
            key("git@GITHUB.COM:Owner/Repo").as_deref(),
            Some("owner/repo")
        );
    }

    #[test]
    fn credentials_are_dropped_and_never_returned() {
        let url = "https://user:sup3rsecret@github.com/owner/repo.git";
        let normalised = normalise_remote(url).expect("a key");

        assert_eq!(normalised.0, "owner/repo");
        assert!(!format!("{normalised:?}").contains("sup3rsecret"));
        assert!(!normalised.0.contains("sup3rsecret"));
        assert!(!normalised.0.contains("user"));

        assert_eq!(
            key("ssh://git@github.com/owner/repo").as_deref(),
            Some("owner/repo"),
            "an ssh user is a credential too"
        );
    }

    #[test]
    fn a_host_that_is_not_github_never_matches() {
        assert_eq!(key("https://gitlab.com/owner/repo"), None);
        assert_eq!(key("git@bitbucket.org:owner/repo.git"), None);
        assert_eq!(
            key("https://github.example.com/owner/repo"),
            None,
            "an Enterprise host is not github.com"
        );
        assert_eq!(key("git@github.enterprise.internal:o/r"), None);
    }

    #[test]
    fn a_path_that_is_not_owner_and_name_never_matches() {
        assert_eq!(key("https://github.com/owner"), None);
        assert_eq!(key("https://github.com/owner/repo/tree/main"), None);
        assert_eq!(key("https://github.com/"), None);
        assert_eq!(key(""), None);
        assert_eq!(key("   "), None);
        assert_eq!(key("C:/Users/someone/repos/mine"), None);
        assert_eq!(key("/home/someone/repos/mine"), None);
        assert_eq!(key("../relative/repo"), None);
    }

    #[test]
    fn a_path_with_spaces_survives() {
        assert_eq!(
            key("https://github.com/my owner/my repo.git").as_deref(),
            Some("my owner/my repo")
        );
        assert_eq!(
            key("git@github.com:my owner/my repo.git").as_deref(),
            Some("my owner/my repo")
        );
    }

    #[test]
    fn origin_wins_and_upstream_is_the_fallback() {
        let remotes = vec![
            (
                "origin".to_string(),
                "git@github.com:owner/repo.git".to_string(),
            ),
            (
                "upstream".to_string(),
                "https://github.com/other/repo.git".to_string(),
            ),
        ];

        let (name, key) = match_remote(&remotes).expect("a match");
        assert_eq!(name, "origin");
        assert_eq!(key.0, "owner/repo");
    }

    #[test]
    fn upstream_is_used_when_origin_is_not_github() {
        let remotes = vec![
            (
                "origin".to_string(),
                "https://gitlab.com/me/repo.git".to_string(),
            ),
            (
                "upstream".to_string(),
                "https://github.com/owner/repo.git".to_string(),
            ),
        ];

        let (name, key) = match_remote(&remotes).expect("a match");
        assert_eq!(name, "upstream");
        assert_eq!(key.0, "owner/repo");
    }

    #[test]
    fn a_clone_with_no_github_remote_has_no_key() {
        let remotes = vec![(
            "origin".to_string(),
            "https://gitlab.com/me/repo.git".to_string(),
        )];

        assert!(match_remote(&remotes).is_none());
        assert!(match_remote(&[]).is_none());
    }
}
