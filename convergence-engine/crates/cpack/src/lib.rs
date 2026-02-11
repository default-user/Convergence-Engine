//! CPACK: parser and validator for CPACK-MACRO/1.0 format.
//!
//! A CPACK (Convergence Pack) is a structured configuration unit that encodes
//! rules, scope, and routing for the convergence engine. CPACKs are organized
//! into layers (general, project, style, task) with priority-based resolution.
//!
//! # Invariants
//! - Every CPACK must declare a valid layer (general, project, style, task).
//! - Layer priority determines merge order... higher priority wins.
//! - Invalid layer declarations cause fail-closed rejection.
//! - CPACK files must begin with the magic string "CPACK-MACRO/1.0".
//!
//! # Corpus Reference
//! - Embedded CPACK specs defined in AD task specification.

pub mod parser;
pub mod types;

pub use parser::{parse_cpack, ParseError};
pub use types::{Cpack, CpackLayer, CpackMeta, CpackRules};

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_CPACK: &str = r#"CPACK-MACRO/1.0
meta:
  id: CPACK_TEST_01
  layer: general
  priority: 10
  audience: public
rules:
  do:
    - "Test rule one"
    - "Test rule two"
integrity:
  expiry: "none"
"#;

    const INVALID_LAYER_CPACK: &str = r#"CPACK-MACRO/1.0
meta:
  id: CPACK_BAD_01
  layer: invalid_layer
  priority: 10
  audience: public
"#;

    const NO_MAGIC_CPACK: &str = r#"meta:
  id: CPACK_NO_MAGIC
  layer: general
  priority: 10
"#;

    #[test]
    fn parse_valid_cpack() {
        let cpack = parse_cpack(VALID_CPACK).expect("should parse valid CPACK");
        assert_eq!(cpack.meta.id, "CPACK_TEST_01");
        assert_eq!(cpack.meta.layer, CpackLayer::General);
        assert_eq!(cpack.meta.priority, 10);
    }

    #[test]
    fn invalid_layer_fails_closed() {
        let result = parse_cpack(INVALID_LAYER_CPACK);
        assert!(result.is_err(), "invalid layer must fail closed");
        match result.unwrap_err() {
            ParseError::InvalidLayer(layer) => assert_eq!(layer, "invalid_layer"),
            other => panic!("expected InvalidLayer, got: {other}"),
        }
    }

    #[test]
    fn missing_magic_string_fails() {
        let result = parse_cpack(NO_MAGIC_CPACK);
        assert!(result.is_err(), "missing magic string must fail");
        assert!(matches!(result.unwrap_err(), ParseError::MissingMagic));
    }

    #[test]
    fn layer_priority_ordering() {
        assert!(CpackLayer::Task.default_priority() > CpackLayer::General.default_priority());
        assert!(CpackLayer::Project.default_priority() > CpackLayer::Style.default_priority());
    }

    #[test]
    fn cpack_serialization_roundtrip() {
        let cpack = parse_cpack(VALID_CPACK).expect("parse");
        let yaml = serde_yaml::to_string(&cpack).expect("serialize");
        let reparsed: Cpack = serde_yaml::from_str(&yaml).expect("deserialize");
        assert_eq!(reparsed.meta.id, cpack.meta.id);
    }
}
