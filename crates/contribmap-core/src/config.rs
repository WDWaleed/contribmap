//! Configuration: the TOML schema of D16, layered loading and validation.
//!
//! Precedence is fixed: command-line flag beats environment (`CONTRIBMAP_*`),
//! which beats the file, which beats the built-in default. Unknown keys are an
//! error rather than a shrug, because a typo in `target_contributions` would
//! otherwise silently leave the default in place. The GitHub token is
//! deliberately **not** a key here; a file that contains one is refused.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Which layers a run uses (D26).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// GitHub and local clones.
    #[default]
    Both,
    /// GitHub only; no clones are needed.
    Github,
    /// Local clones only; no network at all.
    Local,
}

impl Source {
    /// The value as it appears in the configuration file.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Both => "both",
            Source::Github => "github",
            Source::Local => "local",
        }
    }

    /// Parses the file spelling, for the environment and the command line.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "both" => Some(Source::Both),
            "github" => Some(Source::Github),
            "local" => Some(Source::Local),
            _ => None,
        }
    }
}

/// Where the GitHub token comes from. It is never read from a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TokenSource {
    /// `CONTRIBMAP_GITHUB_TOKEN`.
    #[default]
    Env,
    /// `gh auth token`.
    Gh,
}

/// The level model used for projections (D11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    /// Quartiles of the year's active days. The default.
    #[default]
    ActiveDayQuartiles,
    /// Fractions of the target. Legacy, low confidence.
    QuartersOfMax,
}

impl Model {
    /// The value as it appears in the configuration file.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Model::ActiveDayQuartiles => "active_day_quartiles",
            Model::QuartersOfMax => "quarters_of_max",
        }
    }

    /// Parses the file spelling.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "active_day_quartiles" => Some(Model::ActiveDayQuartiles),
            "quarters_of_max" => Some(Model::QuartersOfMax),
            _ => None,
        }
    }
}

/// A local-only term a projection may include (D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Include {
    /// Commits on the local default branch that are not on the remote yet.
    Unpushed,
    /// Commits reachable only from other branches.
    Pending,
    /// Future-dated commits GitHub has not counted.
    UnreflectedFuture,
}

impl Include {
    /// Parses the file spelling.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unpushed" => Some(Include::Unpushed),
            "pending" => Some(Include::Pending),
            "unreflected_future" => Some(Include::UnreflectedFuture),
            _ => None,
        }
    }
}

/// `[github]`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct GithubConfig {
    /// The login the token must belong to.
    pub login: Option<String>,
    /// Where the token is read from.
    pub token_source: TokenSource,
    /// Fall back to local commits only when GitHub is unavailable.
    pub allow_local_fallback: bool,
    /// Cache lifetime for the current year.
    pub api_cache_ttl_minutes: u64,
    /// Cache lifetime for a year that is already over.
    pub past_year_ttl_hours: u64,
    /// Per-request timeout.
    pub request_timeout_secs: u64,
}

impl Default for GithubConfig {
    fn default() -> Self {
        GithubConfig {
            login: None,
            token_source: TokenSource::Env,
            allow_local_fallback: false,
            api_cache_ttl_minutes: 30,
            past_year_ttl_hours: 24,
            request_timeout_secs: 20,
        }
    }
}

/// One `[[local.repo]]` entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RepoEntry {
    /// Path to the clone.
    pub path: PathBuf,
    /// Leave this clone out of the scan.
    #[serde(default)]
    pub exclude: bool,
    /// The owner's assertion that this repository has a project site, which is
    /// the only way `gh-pages` commits can be treated as eligible (D4).
    #[serde(default)]
    pub pages_site: bool,
}

/// `[local]`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct LocalConfig {
    /// Author addresses linked to the account (D6).
    pub emails: Vec<String>,
    /// Folders walked once to find clones (D8).
    pub roots: Vec<PathBuf>,
    /// Walk depth.
    pub max_depth: usize,
    /// Explicit clones, inside or outside the roots.
    pub repo: Vec<RepoEntry>,
    /// Glob patterns pruned during the walk.
    pub exclude_globs: Vec<String>,
    /// Count merge commits; verified by experiment 2 (D7).
    pub count_merge_commits: bool,
    /// Branches whose commits are classified rather than counted twice.
    pub extra_projection_branches: Vec<String>,
    /// Per-`git` invocation timeout.
    pub git_timeout_secs: u64,
    /// Repositories scanned in parallel.
    pub jobs: Option<usize>,
}

impl Default for LocalConfig {
    fn default() -> Self {
        LocalConfig {
            emails: Vec::new(),
            roots: Vec::new(),
            max_depth: 4,
            repo: Vec::new(),
            exclude_globs: Vec::new(),
            count_merge_commits: true,
            extra_projection_branches: Vec::new(),
            git_timeout_secs: 60,
            jobs: None,
        }
    }
}

/// `[projection]`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProjectionConfig {
    /// The level model.
    pub model: Model,
    /// Which local-only terms to include.
    pub include: Vec<Include>,
    /// Below this fit a projection is labelled unreliable.
    pub min_fit: f64,
}

impl Default for ProjectionConfig {
    fn default() -> Self {
        ProjectionConfig {
            model: Model::ActiveDayQuartiles,
            include: vec![
                Include::Unpushed,
                Include::Pending,
                Include::UnreflectedFuture,
            ],
            min_fit: 0.9,
        }
    }
}

/// `[palette]`. Used for projected, plan and diff cells only; actual cells keep
/// the colour GitHub returned (D12). The dark defaults are unverified.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Palette {
    /// No contributions.
    pub l0: String,
    /// First quartile.
    pub l1: String,
    /// Second quartile.
    pub l2: String,
    /// Third quartile.
    pub l3: String,
    /// Fourth quartile.
    pub l4: String,
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            l0: "#151b23".to_owned(),
            l1: "#033a16".to_owned(),
            l2: "#196c2e".to_owned(),
            l3: "#2ea043".to_owned(),
            l4: "#56d364".to_owned(),
        }
    }
}

/// `[server]`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ServerConfig {
    /// Port to bind; 0 picks a free one.
    pub port: u16,
    /// Open a browser on start.
    pub open: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            port: 0,
            open: true,
        }
    }
}

/// The whole file.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Which layers to use.
    pub source: Source,
    /// The plan year.
    pub year: Option<i32>,
    /// Path to the plan file.
    pub plan: Option<PathBuf>,
    /// Contributions wanted on each text day. A count, never a GitHub level.
    pub target_contributions: u32,
    /// Warn when a non-text day reaches this level.
    pub contrast_warn_level: u8,
    /// Hash identifying strings in every output.
    pub redact: bool,
    /// GitHub layer settings.
    pub github: GithubConfig,
    /// Local layer settings.
    pub local: LocalConfig,
    /// Projection settings.
    pub projection: ProjectionConfig,
    /// Colours for non-actual cells.
    pub palette: Palette,
    /// Local server settings.
    pub server: ServerConfig,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            source: Source::Both,
            year: None,
            plan: None,
            target_contributions: 12,
            contrast_warn_level: 3,
            redact: false,
            github: GithubConfig::default(),
            local: LocalConfig::default(),
            projection: ProjectionConfig::default(),
            palette: Palette::default(),
            server: ServerConfig::default(),
        }
    }
}

impl Config {
    /// Resolves the plan year, defaulting to the year of `today`.
    #[must_use]
    pub fn resolved_year(&self, today: chrono::NaiveDate) -> i32 {
        self.year.unwrap_or_else(|| chrono::Datelike::year(&today))
    }
}

/// Command-line values that outrank the file and the environment.
#[derive(Debug, Clone, Default)]
pub struct Overrides {
    /// `--config`.
    pub config: Option<PathBuf>,
    /// `--year`.
    pub year: Option<i32>,
    /// `--source`.
    pub source: Option<Source>,
    /// `--target`.
    pub target: Option<u32>,
    /// `--include`.
    pub include: Option<Vec<Include>>,
    /// `--merges` / `--no-merges`.
    pub merges: Option<bool>,
    /// `--model`.
    pub model: Option<Model>,
    /// `--redact`.
    pub redact: Option<bool>,
    /// `--jobs`.
    pub jobs: Option<usize>,
    /// `--allow-local-fallback`.
    pub allow_local_fallback: Option<bool>,
}

/// The effective configuration plus where it came from.
#[derive(Debug, Clone)]
pub struct Loaded {
    /// The merged settings.
    pub config: Config,
    /// The file that was read, if any.
    pub path: Option<PathBuf>,
    /// Things worth telling the user, such as an ignored section.
    pub notes: Vec<String>,
}

/// Everything that can stop a run before it starts.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file exists but could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The file is not valid TOML, or holds an unknown key.
    #[error("{path}: {source}")]
    Parse {
        /// The file.
        path: PathBuf,
        /// The parser's message, which names an unknown key.
        ///
        /// Boxed: the parser error is large, and it travels inside
        /// `Result<_, ConfigError>` through every loader.
        source: Box<toml::de::Error>,
    },
    /// A token was written into the file.
    #[error(
        "{path} contains a `{key}` key, but the token is never a configuration value. \
         Set CONTRIBMAP_GITHUB_TOKEN, or use `token_source = \"gh\"` to read `gh auth token`. \
         A token in a file is one `git add` away from being published."
    )]
    TokenInFile {
        /// The file.
        path: PathBuf,
        /// The offending key.
        key: String,
    },
    /// An environment variable could not be used.
    #[error("{name} is not valid: {reason}")]
    Env {
        /// The variable.
        name: String,
        /// What was wrong with it.
        reason: String,
    },
    /// The settings are individually valid but do not make sense together.
    #[error("{0}")]
    Usage(String),
}

/// Loads the configuration: file, then environment, then overrides.
///
/// `env` is injected so that tests never touch the real environment.
pub fn load(
    overrides: &Overrides,
    env: impl Fn(&str) -> Option<String>,
) -> Result<Loaded, ConfigError> {
    let path = resolve_path(overrides.config.as_deref());

    let mut config = Config::default();
    if let Some(path) = &path {
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.clone(),
            source,
        })?;
        let value: toml::Value = toml::from_str(&text).map_err(|source| ConfigError::Parse {
            path: path.clone(),
            source: Box::new(source),
        })?;
        if let Some(key) = find_token_key(&value) {
            return Err(ConfigError::TokenInFile {
                path: path.clone(),
                key,
            });
        }
        config = value.try_into().map_err(|source| ConfigError::Parse {
            path: path.clone(),
            source: Box::new(source),
        })?;
    }

    apply_env(&mut config, &env)?;
    apply_overrides(&mut config, overrides);
    expand_paths(&mut config);
    rebase_paths(&mut config, path.as_deref());
    let mut notes = validate(&config)?;
    if path.is_none() {
        // Silence here reads as a token problem, because the defaults do not
        // carry `token_source = "gh"` and the first thing to fail is the token.
        let mut looked = vec!["./contribmap.toml".to_string()];
        if let Some(default) = default_path() {
            looked.push(default.display().to_string());
        }
        notes.insert(
            0,
            format!(
                "no configuration file found; looked for {}, so built-in defaults are in use",
                looked.join(" and ")
            ),
        );
    }

    Ok(Loaded {
        config,
        path,
        notes,
    })
}

/// `--config`, then `./contribmap.toml`, then the OS configuration directory.
fn resolve_path(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return Some(path.to_path_buf());
    }
    let local = PathBuf::from("contribmap.toml");
    if local.is_file() {
        return Some(local);
    }
    default_path().filter(|path| path.is_file())
}

/// Where a shared configuration lives when one is not beside the working
/// directory.
fn default_path() -> Option<PathBuf> {
    directories::ProjectDirs::from("", "", "contribmap")
        .map(|dirs| dirs.config_dir().join("contribmap.toml"))
}

/// Refuses a token wherever it was written.
fn find_token_key(value: &toml::Value) -> Option<String> {
    let table = value.as_table()?;
    if table.contains_key("token") {
        return Some("token".to_owned());
    }
    if let Some(github) = table.get("github").and_then(toml::Value::as_table) {
        if github.contains_key("token") {
            return Some("github.token".to_owned());
        }
    }
    None
}

fn apply_env(
    config: &mut Config,
    env: &impl Fn(&str) -> Option<String>,
) -> Result<(), ConfigError> {
    if let Some(value) = env("CONTRIBMAP_SOURCE") {
        config.source = Source::parse(&value).ok_or_else(|| ConfigError::Env {
            name: "CONTRIBMAP_SOURCE".to_owned(),
            reason: format!("{value:?} is not one of both, github, local"),
        })?;
    }
    if let Some(value) = env("CONTRIBMAP_YEAR") {
        config.year = Some(value.parse().map_err(|_| ConfigError::Env {
            name: "CONTRIBMAP_YEAR".to_owned(),
            reason: format!("{value:?} is not a year"),
        })?);
    }
    if let Some(value) = env("CONTRIBMAP_PLAN") {
        config.plan = Some(PathBuf::from(value));
    }
    if let Some(value) = env("CONTRIBMAP_TARGET") {
        config.target_contributions = value.parse().map_err(|_| ConfigError::Env {
            name: "CONTRIBMAP_TARGET".to_owned(),
            reason: format!("{value:?} is not a whole number"),
        })?;
    }
    if let Some(value) = env("CONTRIBMAP_REDACT") {
        config.redact = match value.as_str() {
            "1" | "true" | "yes" => true,
            "0" | "false" | "no" => false,
            other => {
                return Err(ConfigError::Env {
                    name: "CONTRIBMAP_REDACT".to_owned(),
                    reason: format!("{other:?} is not a boolean"),
                })
            }
        };
    }
    Ok(())
}

fn apply_overrides(config: &mut Config, overrides: &Overrides) {
    if let Some(year) = overrides.year {
        config.year = Some(year);
    }
    if let Some(source) = overrides.source {
        config.source = source;
    }
    if let Some(target) = overrides.target {
        config.target_contributions = target;
    }
    if let Some(include) = &overrides.include {
        config.projection.include = include.clone();
    }
    if let Some(merges) = overrides.merges {
        config.local.count_merge_commits = merges;
    }
    if let Some(model) = overrides.model {
        config.projection.model = model;
    }
    if let Some(redact) = overrides.redact {
        config.redact = redact;
    }
    if let Some(jobs) = overrides.jobs {
        config.local.jobs = Some(jobs);
    }
    if let Some(fallback) = overrides.allow_local_fallback {
        config.github.allow_local_fallback = fallback;
    }
}

/// Expands a leading `~` in every path the user wrote.
fn expand_paths(config: &mut Config) {
    if let Some(plan) = &config.plan {
        config.plan = Some(expand_home(plan));
    }
    config.local.roots = config.local.roots.iter().map(|p| expand_home(p)).collect();
    for repo in &mut config.local.repo {
        repo.path = expand_home(&repo.path);
    }
}

/// Resolves relative paths in the file against the file's own directory.
///
/// A configuration is a document about a place: `plan = "plans/x.txt"` means the
/// `plans` directory beside the file, not beside whatever directory the command
/// happened to run from. Without this a shared configuration only works from the
/// project it was written in.
fn rebase_paths(config: &mut Config, config_path: Option<&Path>) {
    let Some(base) = config_path
        .and_then(Path::parent)
        .filter(|base| !base.as_os_str().is_empty())
    else {
        return;
    };

    let rebase = |path: &Path| {
        if path.is_relative() {
            base.join(path)
        } else {
            path.to_path_buf()
        }
    };

    if let Some(plan) = &config.plan {
        config.plan = Some(rebase(plan));
    }
    config.local.roots = config.local.roots.iter().map(|root| rebase(root)).collect();
    for repo in &mut config.local.repo {
        repo.path = rebase(&repo.path);
    }
}

fn expand_home(path: &Path) -> PathBuf {
    let Ok(rest) = path.strip_prefix("~") else {
        return path.to_path_buf();
    };
    match directories::BaseDirs::new() {
        Some(dirs) => dirs.home_dir().join(rest),
        None => path.to_path_buf(),
    }
}

/// Cross-field rules that a schema alone cannot express.
fn validate(config: &Config) -> Result<Vec<String>, ConfigError> {
    let mut notes = Vec::new();

    if config.target_contributions == 0 {
        return Err(ConfigError::Usage(
            "target_contributions must be at least 1".to_owned(),
        ));
    }
    if config.contrast_warn_level > 4 {
        return Err(ConfigError::Usage(
            "contrast_warn_level must be between 0 and 4".to_owned(),
        ));
    }

    match config.source {
        Source::Local => {
            let usable = !config.local.roots.is_empty()
                || config.local.repo.iter().any(|repo| !repo.exclude);
            if !usable {
                return Err(ConfigError::Usage(
                    "source = \"local\" needs somewhere to look: set [local] roots, or add \
                     [[local.repo]] entries. Use source = \"github\" to skip the local layer \
                     entirely."
                        .to_owned(),
                ));
            }
        }
        Source::Github => {
            let has_local = !config.local.roots.is_empty()
                || !config.local.repo.is_empty()
                || !config.local.emails.is_empty();
            if has_local {
                notes.push(
                    "source = \"github\": the [local] section is ignored, no clones are scanned"
                        .to_owned(),
                );
            }
        }
        Source::Both => {}
    }

    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_example_parses_and_is_complete() {
        let text = include_str!("../../../contribmap.example.toml");
        let value: toml::Value = toml::from_str(text).expect("the example is valid TOML");
        let config: Config = value.try_into().expect("the example matches the schema");

        assert_eq!(config.source, Source::Both);
        assert_eq!(config.year, Some(2027));
        assert_eq!(config.target_contributions, 12);
        assert!(config.local.count_merge_commits);
        assert_eq!(config.projection.include.len(), 3);
    }

    #[test]
    fn a_token_key_is_found_at_either_level() {
        let top: toml::Value = toml::from_str("token = \"x\"").expect("valid");
        assert_eq!(find_token_key(&top), Some("token".to_owned()));

        let nested: toml::Value = toml::from_str("[github]\ntoken = \"x\"").expect("valid");
        assert_eq!(find_token_key(&nested), Some("github.token".to_owned()));

        let clean: toml::Value = toml::from_str("[github]\nlogin = \"x\"").expect("valid");
        assert_eq!(find_token_key(&clean), None);
    }

    #[test]
    fn a_leading_tilde_is_expanded() {
        let expanded = expand_home(Path::new("~/code"));
        assert!(!expanded.to_string_lossy().starts_with('~'));
        assert!(expanded.ends_with("code"));
    }
    #[test]
    fn a_relative_path_is_resolved_beside_the_config_not_the_cwd() {
        // A configuration is a document about a place. `plan = "plan.txt"` must
        // mean the file beside the configuration, or a shared configuration
        // works only from the directory it was written in.
        let dir = tempfile::TempDir::new().expect("a directory");
        let config_path = dir.path().join("contribmap.toml");
        std::fs::write(
            &config_path,
            "source = \"local\"\nplan = \"plan.txt\"\n\n[local]\nroots = [\"repos\"]\n",
        )
        .expect("a config");

        let loaded = load(
            &Overrides {
                config: Some(config_path.clone()),
                ..Overrides::default()
            },
            |_| None,
        )
        .expect("a load");

        assert_eq!(
            loaded.config.plan.as_deref(),
            Some(dir.path().join("plan.txt").as_path()),
            "the plan resolves beside the config"
        );
        assert_eq!(
            loaded.config.local.roots,
            vec![dir.path().join("repos")],
            "and so do the roots"
        );
    }

    #[test]
    fn an_absolute_path_is_left_alone() {
        let dir = tempfile::TempDir::new().expect("a directory");
        let config_path = dir.path().join("contribmap.toml");
        let elsewhere = dir.path().join("elsewhere.txt");
        std::fs::write(
            &config_path,
            format!(
                "source = \"github\"\nplan = \"{}\"\n",
                elsewhere.display().to_string().replace('\\', "/")
            ),
        )
        .expect("a config");

        let loaded = load(
            &Overrides {
                config: Some(config_path),
                ..Overrides::default()
            },
            |_| None,
        )
        .expect("a load");

        assert_eq!(loaded.config.plan.as_deref(), Some(elsewhere.as_path()));
    }
}
