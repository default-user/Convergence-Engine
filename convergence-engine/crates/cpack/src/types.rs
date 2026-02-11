//! Types for the CPACK-MACRO/1.0 format.

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// The recognized CPACK layers, ordered by default priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CpackLayer {
    General,
    Style,
    Project,
    Task,
}

impl CpackLayer {
    /// Default priority for each layer.
    pub fn default_priority(self) -> u32 {
        match self {
            CpackLayer::General => 10,
            CpackLayer::Style => 30,
            CpackLayer::Project => 50,
            CpackLayer::Task => 90,
        }
    }

    pub fn from_str_checked(s: &str) -> Option<Self> {
        match s {
            "general" => Some(CpackLayer::General),
            "style" => Some(CpackLayer::Style),
            "project" => Some(CpackLayer::Project),
            "task" => Some(CpackLayer::Task),
            _ => None,
        }
    }
}

impl fmt::Display for CpackLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CpackLayer::General => write!(f, "general"),
            CpackLayer::Style => write!(f, "style"),
            CpackLayer::Project => write!(f, "project"),
            CpackLayer::Task => write!(f, "task"),
        }
    }
}

/// Metadata block of a CPACK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpackMeta {
    pub id: String,
    pub layer: CpackLayer,
    pub priority: u32,
    #[serde(default)]
    pub audience: String,
}

/// Scope definition within a CPACK.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CpackScope {
    #[serde(default)]
    pub includes: Vec<String>,
    #[serde(default)]
    pub excludes: Vec<String>,
}

/// Rules block of a CPACK.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CpackRules {
    #[serde(default, rename = "do")]
    pub do_rules: Vec<String>,
    #[serde(default)]
    pub grounding: Option<serde_yaml::Value>,
    #[serde(default)]
    pub hard_constraints: Vec<String>,
}

/// Integrity metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CpackIntegrity {
    #[serde(default)]
    pub expiry: Option<String>,
}

/// A parsed CPACK document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cpack {
    pub meta: CpackMeta,
    #[serde(default)]
    pub core: Option<CpackCore>,
    #[serde(default)]
    pub rules: CpackRules,
    #[serde(default)]
    pub integrity: CpackIntegrity,
    #[serde(default)]
    pub procedure: Vec<CpackProcedureStep>,
}

/// Core block with scope, pointers, routing.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CpackCore {
    #[serde(default)]
    pub scope: CpackScope,
    #[serde(default)]
    pub lexicon_top: Vec<LexiconEntry>,
    #[serde(default)]
    pub pointers: Option<serde_yaml::Value>,
    #[serde(default)]
    pub routing: Vec<serde_yaml::Value>,
}

/// A lexicon entry defining a term.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexiconEntry {
    pub term: String,
    pub local_definition: String,
}

/// A procedure step in a task CPACK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpackProcedureStep {
    pub step: String,
    pub action: String,
}

/// Errors from CPACK layer validation.
#[derive(Debug, Error)]
pub enum LayerError {
    #[error("unrecognized CPACK layer: {0}")]
    Unrecognized(String),
}
