//! Corpus: management, indexing, and provenance for ingested source material.
//!
//! The corpus crate handles the lifecycle of ingested repos: discovery,
//! extraction, hashing, license gating, secret scanning, and index building.
//!
//! # Invariants
//! - Every extracted file has a sha256 hash in the index.
//! - Every repo has a recorded commit hash.
//! - Quarantined files are never used for synthesis.
//! - The corpus index is the single source of truth for provenance.
//!
//! # Corpus Reference
//! - Spider ingest spec from AD task definition.

pub mod index;

pub use index::{CorpusEntry, CorpusIndex, CorpusRepo, FileEntry, QuarantinedFile};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_index_add_repo() {
        let mut idx = CorpusIndex::new();
        idx.add_repo(CorpusRepo {
            owner: "default-user".into(),
            name: "Origin".into(),
            commit_hash: "1b4e5cf".into(),
            trust_group: "TG0_SELF_AUTHORITATIVE".into(),
            license: Some("MIT".into()),
            status: "extracted".into(),
        });
        assert_eq!(idx.repos().len(), 1);
    }

    #[test]
    fn corpus_file_entry_hash() {
        let entry = FileEntry::new("default-user/Origin/README.md", "abc123def456", "Origin");
        assert_eq!(entry.path, "default-user/Origin/README.md");
        assert!(!entry.sha256.is_empty());
    }

    #[test]
    fn quarantined_file_excluded() {
        let mut idx = CorpusIndex::new();
        idx.quarantine_file(QuarantinedFile {
            path: "default-user/Origin/secrets.env".into(),
            reason: "secret pattern match: GITHUB_TOKEN".into(),
        });
        assert!(!idx.quarantined_files().is_empty());
        assert!(idx.is_quarantined("default-user/Origin/secrets.env"));
    }

    #[test]
    fn corpus_serialization() {
        let mut idx = CorpusIndex::new();
        idx.add_repo(CorpusRepo {
            owner: "default-user".into(),
            name: "Test".into(),
            commit_hash: "abc123".into(),
            trust_group: "TG0".into(),
            license: Some("MIT".into()),
            status: "extracted".into(),
        });
        let yaml = serde_yaml::to_string(&idx).expect("serialize");
        assert!(yaml.contains("abc123"));
    }
}
