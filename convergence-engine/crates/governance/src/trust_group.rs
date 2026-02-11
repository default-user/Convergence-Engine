//! Trust group definitions and membership checks.

use serde::{Deserialize, Serialize};

/// Trust level determines the authority a source has in the convergence engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TrustLevel {
    /// Restricted: limited use, personal data only from allowlist.
    Restricted,
    /// Reference only: may inform docs and examples but not modify specs.
    ReferenceOnly,
    /// Authoritative: may define core invariants and governance rules.
    Authoritative,
}

/// A trust group governs what sources are allowed and what they may do.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustGroup {
    pub id: String,
    pub description: String,
    pub trust_level: TrustLevel,
    pub repo_patterns: Vec<String>,
    pub repo_exclude_patterns: Vec<String>,
}

impl TrustGroup {
    pub fn new(id: impl Into<String>, desc: impl Into<String>, level: TrustLevel) -> Self {
        Self {
            id: id.into(),
            description: desc.into(),
            trust_level: level,
            repo_patterns: Vec::new(),
            repo_exclude_patterns: Vec::new(),
        }
    }

    pub fn add_repo_pattern(&mut self, pattern: impl Into<String>) {
        self.repo_patterns.push(pattern.into());
    }

    /// Check if a repo name matches this trust group.
    pub fn matches_repo(&self, repo_name: &str) -> bool {
        if self.repo_patterns.is_empty() {
            return false;
        }

        let included =
            self.repo_patterns
                .iter()
                .any(|p| if p == "*" { true } else { p == repo_name });

        let excluded = self.repo_exclude_patterns.iter().any(|p| {
            regex::Regex::new(p)
                .map(|re| re.is_match(repo_name))
                .unwrap_or(false)
        });

        included && !excluded
    }

    /// Whether this trust group may modify specs and invariants.
    pub fn may_modify(&self) -> bool {
        self.trust_level == TrustLevel::Authoritative
    }

    /// Whether this trust group may define new governance rules.
    pub fn may_define(&self) -> bool {
        self.trust_level == TrustLevel::Authoritative
    }
}
