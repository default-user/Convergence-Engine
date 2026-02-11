//! Governance: trust groups, fail-closed enforcement, and stop-wins.
//!
//! This crate implements the authority model for the convergence engine.
//! All ingestion and synthesis decisions flow through trust group policies.
//!
//! # Invariants
//! - Fail-closed: absence of explicit permission means DENY.
//! - Stop-wins: user revocation preempts all operations immediately.
//! - Anti-hive: strict namespace isolation, no cross-boundary leakage.
//! - Sources not in a trust group are never ingested.
//! - Conflicts across groups without a resolver cause fail-closed halt.
//!
//! # Corpus Reference
//! - Mathison: ONE_PATH_LAW.md (commit 624dd9e)
//! - Mathison: ARCHITECTURE.md (commit 624dd9e)

pub mod policy;
pub mod trust_group;

pub use policy::{ConflictResolution, GovernanceDecision, GovernanceError, LicensePolicy};
pub use trust_group::{TrustGroup, TrustLevel};

/// Check whether stop-wins has been signaled.
///
/// Stop-wins is the supreme override... if signaled, all operations halt.
/// This is modeled as a simple atomic check point. In a production system
/// this would be backed by a signal or watch channel.
pub fn check_stop_wins(stop_signaled: bool) -> Result<(), GovernanceError> {
    if stop_signaled {
        Err(GovernanceError::StopWins)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_wins_halts_immediately() {
        let result = check_stop_wins(true);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), GovernanceError::StopWins));
    }

    #[test]
    fn no_stop_allows_continue() {
        assert!(check_stop_wins(false).is_ok());
    }

    #[test]
    fn fail_closed_on_missing_trust_group() {
        let groups = vec![TrustGroup::new(
            "TG0",
            "Core specs",
            TrustLevel::Authoritative,
        )];
        let decision = policy::evaluate_source("unknown-repo", &groups);
        assert!(matches!(decision, GovernanceDecision::Deny(_)));
    }

    #[test]
    fn authoritative_source_allowed() {
        let mut tg = TrustGroup::new("TG0", "Core specs", TrustLevel::Authoritative);
        tg.add_repo_pattern("Origin");
        let groups = vec![tg];
        let decision = policy::evaluate_source("Origin", &groups);
        assert!(matches!(decision, GovernanceDecision::Allow { .. }));
    }

    #[test]
    fn reference_only_cannot_modify_specs() {
        let tg = TrustGroup::new("TG1", "Reference", TrustLevel::ReferenceOnly);
        assert!(!tg.may_modify());
    }

    #[test]
    fn license_policy_allow_mit() {
        let policy = LicensePolicy::default_tg0();
        assert!(policy.is_allowed("MIT"));
        assert!(policy.is_allowed("Apache-2.0"));
        assert!(!policy.is_allowed("GPL-3.0"));
    }

    #[test]
    fn license_policy_missing_blocked_in_reference() {
        let policy = LicensePolicy::default_tg1();
        assert!(!policy.allow_if_missing());
    }

    #[test]
    fn conflict_resolution_prefer_higher() {
        let resolution = ConflictResolution::resolve_cross_group(
            TrustLevel::Authoritative,
            TrustLevel::ReferenceOnly,
        );
        assert!(matches!(resolution, ConflictResolution::PreferHigher));
    }

    #[test]
    fn conflict_same_authoritative_fails_closed() {
        let resolution = ConflictResolution::resolve_cross_group(
            TrustLevel::Authoritative,
            TrustLevel::Authoritative,
        );
        assert!(matches!(resolution, ConflictResolution::FailClosed));
    }
}
