//! Provenance (D15).
//!
//! Every number in a report has to say where it came from, because the whole
//! point of the tool is that a projection is never mistaken for an actual figure.
//! [`Stat`] is the wrapper that carries that answer, and the registry is the
//! contract a test enforces: a numeric leaf that is neither a `Stat` nor inside a
//! provenance-carrying container is a bug.

use serde::{Deserialize, Serialize};

/// Where a value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// GitHub's own figure.
    Github,
    /// The local scan.
    Local,
    /// A model's estimate.
    Projection,
    /// Arithmetic over other values.
    Derived,
    /// The configuration.
    Config,
    /// The tool itself: versions, schema, timestamps.
    Meta,
}

impl Provenance {
    /// The class as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Provenance::Github => "github",
            Provenance::Local => "local",
            Provenance::Projection => "projection",
            Provenance::Derived => "derived",
            Provenance::Config => "config",
            Provenance::Meta => "meta",
        }
    }
}

/// A value with its provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stat<T> {
    /// The value.
    pub value: T,
    /// Where it came from.
    pub provenance: Provenance,
    /// The classes it was computed from, for a `derived` value.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub from: Vec<Provenance>,
}

impl<T> Stat<T> {
    /// A value from one source.
    #[must_use]
    pub fn new(value: T, provenance: Provenance) -> Self {
        Stat {
            value,
            provenance,
            from: Vec::new(),
        }
    }

    /// A value computed from others.
    ///
    /// A derived value is a projection when any of its inputs is one: the
    /// uncertainty of the inputs cannot be smaller than the uncertainty of the
    /// whole.
    #[must_use]
    pub fn derived(value: T, from: impl IntoIterator<Item = Provenance>) -> Self {
        let from: Vec<Provenance> = from.into_iter().collect();
        let provenance = if from.contains(&Provenance::Projection) {
            Provenance::Projection
        } else {
            Provenance::Derived
        };
        Stat {
            value,
            provenance,
            from,
        }
    }

    /// Whether the value is an estimate.
    #[must_use]
    pub fn is_projected(&self) -> bool {
        self.provenance == Provenance::Projection
    }
}

/// The containers whose numbers carry a provenance by position (D15).
pub const PROVENANCE_CONTAINERS: [&str; 4] = ["actual", "api", "local", "projected"];

/// The class a container implies for everything inside it.
#[must_use]
pub fn container_class(name: &str) -> Option<Provenance> {
    match name {
        "actual" | "api" => Some(Provenance::Github),
        "local" => Some(Provenance::Local),
        "projected" => Some(Provenance::Projection),
        _ => None,
    }
}

/// The numeric paths that are neither a [`Stat`] nor inside a container, with
/// the class each one carries (D15).
///
/// A pattern is a dotted path; `*` matches one segment and an array index is
/// written `[]`. Every entry has to match at least one path in a report — an
/// entry that matches nothing is a stale classification, and the contract test
/// fails on it just as it fails on an unclassified number.
pub const FIELD_PROVENANCE: &[(&str, Provenance)] = &[
    // The document itself.
    ("schema_version", Provenance::Meta),
    ("year", Provenance::Config),
    ("target", Provenance::Config),
    ("grid.columns", Provenance::Meta),
    // The model's fit statistics and day counts: arithmetic over GitHub's own
    // levels, and how much evidence stands behind it.
    ("model.n_train", Provenance::Meta),
    ("model.n_holdout", Provenance::Meta),
    ("model.n_historical", Provenance::Meta),
    ("model.historical_fit", Provenance::Derived),
    ("model.holdout_fit", Provenance::Derived),
    // A day's API figures sit beside the layer containers rather than inside
    // one: they are GitHub's, copied.
    ("days[].api_commits", Provenance::Github),
    ("days[].not_itemised", Provenance::Github),
    // The API's own audit of a fetch window.
    (
        "breakdown.windows[].audit.aggregate_commits",
        Provenance::Github,
    ),
    (
        "breakdown.windows[].audit.aggregate_repos",
        Provenance::Github,
    ),
    (
        "breakdown.windows[].audit.restricted_contributions",
        Provenance::Github,
    ),
    (
        "breakdown.windows[].audit.enumerated_commits",
        Provenance::Github,
    ),
    (
        "breakdown.windows[].audit.enumerated_repos",
        Provenance::Github,
    ),
    // Commits the local scan left out because their address is not linked.
    ("ignored.email[].count", Provenance::Local),
    // The API's per-repository commit counts on one day, and the day-level
    // figures the detail view carries outside a layer container.
    ("repos_api[].commit_count", Provenance::Github),
    ("api_commits", Provenance::Github),
    ("not_itemised", Provenance::Github),
];

/// What a contract check found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contract {
    /// Numeric paths with no class, as they appear in the JSON.
    pub unclassified: Vec<String>,
    /// Registry entries that matched no path in the document.
    pub dead_entries: Vec<&'static str>,
}

impl Contract {
    /// Whether the document satisfies D15.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.unclassified.is_empty() && self.dead_entries.is_empty()
    }

    /// One sentence per problem, for a test failure.
    #[must_use]
    pub fn problems(&self) -> Vec<String> {
        let mut problems: Vec<String> = self
            .unclassified
            .iter()
            .map(|path| format!("`{path}` is a number with no provenance class"))
            .collect();
        problems.extend(
            self.dead_entries
                .iter()
                .map(|pattern| format!("registry entry `{pattern}` matched no number")),
        );
        problems
    }
}

/// Checks a serialised report against the contract.
///
/// Returns the JSON paths of numeric leaves that carry no provenance: outside a
/// `Stat`, and not inside one of the containers above. An empty result is a
/// report that can be read without guessing.
#[must_use]
pub fn unclassified_numbers(value: &serde_json::Value) -> Vec<String> {
    let mut found = Vec::new();
    walk(value, "", None, &mut found);
    found
}

/// Checks a serialised report against the full contract (D15): every numeric
/// leaf is inside a container, is a [`Stat`], or matches exactly one registry
/// entry — and every registry entry is used.
#[must_use]
pub fn check_contract(value: &serde_json::Value) -> Contract {
    let mut unclassified = Vec::new();
    let mut paths = Vec::new();
    walk_paths(value, "", None, &mut unclassified, &mut paths);

    let dead_entries = FIELD_PROVENANCE
        .iter()
        .filter(|(pattern, _)| !paths.iter().any(|path| pattern_matches(pattern, path)))
        .map(|(pattern, _)| *pattern)
        .collect();

    Contract {
        unclassified,
        dead_entries,
    }
}

/// Whether a registry pattern matches a normalised path.
fn pattern_matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('.').collect();
    let path: Vec<&str> = path.split('.').collect();
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(&path)
            .all(|(expected, actual)| *expected == "*" || expected == actual)
}

/// Collects every numeric path, classified or not.
///
/// A path is collected in normalised form (`days[].count`) so the registry can
/// match it, and unclassified ones are also reported readably (`days[3].count`).
fn walk_paths(
    value: &serde_json::Value,
    path: &str,
    inherited: Option<Provenance>,
    unclassified: &mut Vec<String>,
    paths: &mut Vec<String>,
) {
    match value {
        serde_json::Value::Object(map) => {
            let own = map
                .get("provenance")
                .and_then(serde_json::Value::as_str)
                .and_then(class_of);
            let inherited = own.or(inherited);
            for (key, child) in map {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                walk_paths(
                    child,
                    &child_path,
                    container_class(key).or(inherited),
                    unclassified,
                    paths,
                );
            }
        }
        serde_json::Value::Array(items) => {
            for child in items {
                walk_paths(child, &format!("{path}[]"), inherited, unclassified, paths);
            }
        }
        serde_json::Value::Number(_) => {
            paths.push(path.to_string());
            if inherited.is_none()
                && !FIELD_PROVENANCE
                    .iter()
                    .any(|(pattern, _)| pattern_matches(pattern, path))
            {
                unclassified.push(path.to_string());
            }
        }
        _ => {}
    }
}

fn walk(
    value: &serde_json::Value,
    path: &str,
    inherited: Option<Provenance>,
    found: &mut Vec<String>,
) {
    match value {
        serde_json::Value::Object(map) => {
            // A `Stat` carries its own answer, and everything inside it is that
            // answer's value.
            let own = map
                .get("provenance")
                .and_then(serde_json::Value::as_str)
                .and_then(class_of);
            let inherited = own.or(inherited);

            for (key, child) in map {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                let child_inherited = container_class(key).or(inherited);
                walk(child, &child_path, child_inherited, found);
            }
        }
        serde_json::Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                walk(child, &format!("{path}[{index}]"), inherited, found);
            }
        }
        serde_json::Value::Number(_) if inherited.is_none() => {
            found.push(path.to_string());
        }
        _ => {}
    }
}

fn class_of(text: &str) -> Option<Provenance> {
    Some(match text {
        "github" => Provenance::Github,
        "local" => Provenance::Local,
        "projection" => Provenance::Projection,
        "derived" => Provenance::Derived,
        "config" => Provenance::Config,
        "meta" => Provenance::Meta,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use serde_json::json;

    #[test]
    fn a_stat_carries_its_class() {
        let stat = Stat::new(5_u32, Provenance::Github);
        let json = serde_json::to_value(&stat).expect("json");

        assert_eq!(json["value"], 5);
        assert_eq!(json["provenance"], "github");
        assert!(json.get("from").is_none(), "an empty `from` is omitted");
    }

    #[test]
    fn a_derived_value_with_a_projected_input_is_a_projection() {
        let stat = Stat::derived(9_u32, [Provenance::Github, Provenance::Projection]);

        assert_eq!(stat.provenance, Provenance::Projection);
        assert!(stat.is_projected());
        assert_eq!(stat.from.len(), 2);
    }

    #[test]
    fn a_derived_value_without_a_projected_input_is_derived() {
        let stat = Stat::derived(9_u32, [Provenance::Github, Provenance::Local]);

        assert_eq!(stat.provenance, Provenance::Derived);
    }

    #[test]
    fn a_number_outside_a_container_is_reported() {
        let value = json!({
            "schema_version": 1,
            "days": [{ "actual": { "count": 5 }, "projected": { "count": 7 } }]
        });

        let unclassified = unclassified_numbers(&value);

        assert_eq!(unclassified, vec!["schema_version".to_string()]);
    }

    #[test]
    fn a_stat_inside_a_plain_object_is_fine() {
        let value = json!({
            "summary": { "total": { "value": 679, "provenance": "github" } }
        });

        assert!(unclassified_numbers(&value).is_empty());
    }

    #[test]
    fn a_bare_number_inside_a_stat_is_fine() {
        let value = json!({ "total": { "value": 12, "provenance": "config" } });

        assert!(unclassified_numbers(&value).is_empty());
    }
}
