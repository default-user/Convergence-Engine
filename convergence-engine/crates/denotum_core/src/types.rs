//! Core types for the denotum system.

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Unique identifier for a denotum.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DenotumId(String);

impl DenotumId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DenotumId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A canonical definition for a term.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
    text: String,
}

impl Definition {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

/// Provenance record linking a denotum to its source material.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub source: String,
    pub commit_hash: Option<String>,
    pub trust_group: String,
}

/// A denotum: a semantic atom with identity, definition, and provenance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Denotum {
    id: DenotumId,
    term: String,
    definition: Definition,
    provenance: Vec<Provenance>,
}

impl Denotum {
    /// Create a new denotum with an auto-generated ID.
    pub fn new(term: impl Into<String>, definition_text: impl Into<String>) -> Self {
        let term = term.into();
        let id = DenotumId::new(format!(
            "denotum_{}",
            term.to_lowercase()
                .replace(|c: char| !c.is_alphanumeric(), "_")
        ));
        Self {
            id,
            term,
            definition: Definition::new(definition_text),
            provenance: Vec::new(),
        }
    }

    pub fn id(&self) -> &DenotumId {
        &self.id
    }

    pub fn term(&self) -> &str {
        &self.term
    }

    pub fn definition(&self) -> &Definition {
        &self.definition
    }

    pub fn provenance(&self) -> &[Provenance] {
        &self.provenance
    }

    pub fn add_provenance(&mut self, p: Provenance) {
        self.provenance.push(p);
    }
}

/// Errors that can occur in denotum operations.
#[derive(Debug, Error)]
pub enum DenotumError {
    #[error("denotum not found: {0}")]
    NotFound(DenotumId),

    #[error("duplicate denotum term: {0}")]
    Duplicate(String),

    #[error("invalid definition: {0}")]
    InvalidDefinition(String),
}
