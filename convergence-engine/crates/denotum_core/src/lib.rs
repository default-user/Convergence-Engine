//! Denotum Core: semantic primitives and data structures for convergence operations.
//!
//! A denotum is a unit of meaning... a semantic atom that carries a precise definition
//! and provenance chain. This crate provides the foundational types used across the
//! convergence engine.
//!
//! # Invariants
//! - Every denotum has a unique identifier and a canonical definition.
//! - Definitions are immutable once published.
//! - Provenance chains are append-only.
//!
//! # Corpus Reference
//! - Origin repo: `denotum.seed.yaml` (commit 1b4e5cf)
//! - Origin repo: `docs/specs/denotum_specification.md`

pub mod types;

pub use types::{Definition, Denotum, DenotumError, DenotumId, Provenance};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denotum_roundtrip() {
        let d = Denotum::new(
            "convergence",
            "Collapse competing models into one coherent truth",
        );
        assert_eq!(d.term(), "convergence");
        assert!(!d.id().as_str().is_empty());
    }

    #[test]
    fn denotum_with_provenance() {
        let mut d = Denotum::new("oracle", "A proposer... never an authority");
        d.add_provenance(Provenance {
            source: "corpus/Origin/denotum.seed.yaml".into(),
            commit_hash: Some("1b4e5cf".into()),
            trust_group: "TG0_SELF_AUTHORITATIVE".into(),
        });
        assert_eq!(d.provenance().len(), 1);
    }

    #[test]
    fn denotum_serialization() {
        let d = Denotum::new("stop-wins", "User revocation preempts all operations");
        let json = serde_json::to_string(&d).expect("serialize");
        let parsed: Denotum = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.term(), d.term());
        assert_eq!(parsed.definition().text(), d.definition().text());
    }
}
