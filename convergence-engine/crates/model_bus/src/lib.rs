//! Model Bus: governed model invocation with capability tokens.
//!
//! The model bus mediates all interactions with external models.
//! No model call may bypass governance... every invocation requires
//! a capability token issued by the governance layer.
//!
//! # Invariants
//! - All model invocations require a valid capability token.
//! - Expired tokens are rejected... fail closed.
//! - Provenance is logged for every invocation (model, latency, trace_id).
//! - No vendor SDK imports outside this crate.
//!
//! # Corpus Reference
//! - Mathison: model-bus/router.ts (commit 624dd9e)
//! - Mathison: v2.2-model-bus.md (commit 624dd9e)

pub mod router;
pub mod types;

pub use router::ModelRouter;
pub use types::{
    CapabilityToken, ModelAdapter, ModelError, ModelRequest, ModelResponse, ProvenanceRecord,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_token_allows_invocation() {
        let router = ModelRouter::new();
        let token = CapabilityToken::new_test("model_invocation", 300);
        let request = ModelRequest {
            model_id: "test-model".into(),
            input: "hello".into(),
            token,
        };
        let result = router.invoke(request);
        assert!(result.is_ok());
    }

    #[test]
    fn expired_token_rejected() {
        let router = ModelRouter::new();
        let token = CapabilityToken::new_expired("model_invocation");
        let request = ModelRequest {
            model_id: "test-model".into(),
            input: "hello".into(),
            token,
        };
        let result = router.invoke(request);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ModelError::TokenExpired));
    }

    #[test]
    fn provenance_recorded() {
        let router = ModelRouter::new();
        let token = CapabilityToken::new_test("model_invocation", 300);
        let request = ModelRequest {
            model_id: "test-model".into(),
            input: "test input".into(),
            token,
        };
        let response = router.invoke(request).expect("should succeed");
        assert!(!response.provenance.trace_id.is_empty());
        assert_eq!(response.provenance.model_id, "test-model");
    }
}
