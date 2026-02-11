//! Governance policy evaluation and conflict resolution.

use crate::trust_group::{TrustGroup, TrustLevel};
use thiserror::Error;

/// The result of a governance evaluation.
#[derive(Debug, Clone)]
pub enum GovernanceDecision {
    /// Source is allowed under the given trust group.
    Allow { trust_group_id: String },
    /// Source is denied... fail closed.
    Deny(String),
}

/// Errors in governance operations.
#[derive(Debug, Error)]
pub enum GovernanceError {
    #[error("STOP-WINS: user revocation signaled, all operations halted")]
    StopWins,

    #[error("fail-closed: {0}")]
    FailClosed(String),

    #[error("conflict requires human resolution: {0}")]
    ConflictRequiresHuman(String),
}

/// License policy for a trust group.
#[derive(Debug, Clone)]
pub struct LicensePolicy {
    pub allowed_licenses: Vec<String>,
    pub allow_missing: bool,
}

impl LicensePolicy {
    /// Default policy for TG0 (authoritative)... allows common permissive licenses.
    pub fn default_tg0() -> Self {
        Self {
            allowed_licenses: vec![
                "MIT".into(),
                "Apache-2.0".into(),
                "BSD-2-Clause".into(),
                "BSD-3-Clause".into(),
                "ISC".into(),
                "Unlicense".into(),
            ],
            allow_missing: true,
        }
    }

    /// Default policy for TG1 (reference)... stricter, no missing licenses.
    pub fn default_tg1() -> Self {
        Self {
            allowed_licenses: vec![
                "MIT".into(),
                "Apache-2.0".into(),
                "BSD-2-Clause".into(),
                "BSD-3-Clause".into(),
                "ISC".into(),
            ],
            allow_missing: false,
        }
    }

    pub fn is_allowed(&self, license: &str) -> bool {
        self.allowed_licenses
            .iter()
            .any(|l| l.eq_ignore_ascii_case(license))
    }

    pub fn allow_if_missing(&self) -> bool {
        self.allow_missing
    }
}

/// Evaluate whether a source repo is allowed by any trust group.
///
/// Fail-closed: if no trust group matches, the source is denied.
pub fn evaluate_source(repo_name: &str, groups: &[TrustGroup]) -> GovernanceDecision {
    for group in groups {
        if group.matches_repo(repo_name) {
            return GovernanceDecision::Allow {
                trust_group_id: group.id.clone(),
            };
        }
    }
    GovernanceDecision::Deny(format!(
        "no trust group matches repo '{repo_name}'... fail closed"
    ))
}

/// How to resolve a conflict between trust groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConflictResolution {
    /// Prefer the higher trust level.
    PreferHigher,
    /// Fail closed and require human intervention.
    FailClosed,
}

impl ConflictResolution {
    /// Resolve a conflict between two trust levels.
    pub fn resolve_cross_group(a: TrustLevel, b: TrustLevel) -> Self {
        if a != b {
            ConflictResolution::PreferHigher
        } else {
            ConflictResolution::FailClosed
        }
    }
}
