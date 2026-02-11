//! Corpus index data structures.

use serde::{Deserialize, Serialize};

/// Top-level corpus index.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CorpusIndex {
    repos: Vec<CorpusRepo>,
    files: Vec<FileEntry>,
    quarantined: Vec<QuarantinedFile>,
    blocked_repos: Vec<BlockedRepo>,
}

impl CorpusIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_repo(&mut self, repo: CorpusRepo) {
        self.repos.push(repo);
    }

    pub fn add_file(&mut self, entry: FileEntry) {
        self.files.push(entry);
    }

    pub fn quarantine_file(&mut self, qf: QuarantinedFile) {
        self.quarantined.push(qf);
    }

    pub fn block_repo(&mut self, name: String, reason: String) {
        self.blocked_repos.push(BlockedRepo { name, reason });
    }

    pub fn repos(&self) -> &[CorpusRepo] {
        &self.repos
    }

    pub fn files(&self) -> &[FileEntry] {
        &self.files
    }

    pub fn quarantined_files(&self) -> &[QuarantinedFile] {
        &self.quarantined
    }

    pub fn is_quarantined(&self, path: &str) -> bool {
        self.quarantined.iter().any(|q| q.path == path)
    }
}

/// A corpus entry trait for shared behavior.
pub trait CorpusEntry {
    fn path(&self) -> &str;
    fn repo_name(&self) -> &str;
}

/// Metadata for a repo in the corpus.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusRepo {
    pub owner: String,
    pub name: String,
    pub commit_hash: String,
    pub trust_group: String,
    pub license: Option<String>,
    pub status: String,
}

/// A file entry with hash for integrity verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub sha256: String,
    pub repo: String,
}

impl FileEntry {
    pub fn new(
        path: impl Into<String>,
        sha256: impl Into<String>,
        repo: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            sha256: sha256.into(),
            repo: repo.into(),
        }
    }
}

impl CorpusEntry for FileEntry {
    fn path(&self) -> &str {
        &self.path
    }

    fn repo_name(&self) -> &str {
        &self.repo
    }
}

/// A quarantined file that was excluded from synthesis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantinedFile {
    pub path: String,
    pub reason: String,
}

/// A repo that was blocked from ingestion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedRepo {
    pub name: String,
    pub reason: String,
}
