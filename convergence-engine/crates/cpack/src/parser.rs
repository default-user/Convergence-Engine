//! CPACK-MACRO/1.0 parser.
//!
//! Validates the magic string, parses YAML content, and enforces layer constraints.

use crate::types::{Cpack, CpackLayer};
use thiserror::Error;

/// Magic string required at the start of every CPACK document.
const CPACK_MAGIC: &str = "CPACK-MACRO/1.0";

/// Errors that can occur during CPACK parsing.
#[derive(Debug, Error)]
pub enum ParseError {
    #[error("missing CPACK-MACRO/1.0 magic string")]
    MissingMagic,

    #[error("invalid CPACK layer: {0}")]
    InvalidLayer(String),

    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("missing required field: {0}")]
    MissingField(String),
}

/// Parse a CPACK document from its string representation.
///
/// # Fail-closed behavior
/// - Missing magic string: returns `ParseError::MissingMagic`
/// - Unrecognized layer: returns `ParseError::InvalidLayer`
/// - Malformed YAML: returns `ParseError::Yaml`
pub fn parse_cpack(input: &str) -> Result<Cpack, ParseError> {
    // Check for magic string on the first line.
    let first_line = input.lines().next().unwrap_or("");
    if first_line.trim() != CPACK_MAGIC {
        return Err(ParseError::MissingMagic);
    }

    // Strip the magic line and parse the remaining YAML.
    let yaml_content = input
        .strip_prefix(first_line)
        .unwrap_or(input)
        .trim_start_matches('\n');

    // First pass: check if the layer value is valid before full parse.
    let raw: serde_yaml::Value = serde_yaml::from_str(yaml_content)?;
    if let Some(layer_str) = raw
        .get("meta")
        .and_then(|m| m.get("layer"))
        .and_then(|l| l.as_str())
    {
        if CpackLayer::from_str_checked(layer_str).is_none() {
            return Err(ParseError::InvalidLayer(layer_str.to_string()));
        }
    } else {
        return Err(ParseError::MissingField("meta.layer".into()));
    }

    // Full parse with typed deserialization.
    let cpack: Cpack = serde_yaml::from_str(yaml_content)?;
    Ok(cpack)
}
