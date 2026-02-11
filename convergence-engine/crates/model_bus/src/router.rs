//! Model router with capability enforcement.

use crate::types::{ModelError, ModelRequest, ModelResponse, ProvenanceRecord};
use chrono::Utc;
use uuid::Uuid;

/// Routes model requests to adapters with capability enforcement.
pub struct ModelRouter {
    /// Required capability for model invocations.
    required_capability: String,
}

impl ModelRouter {
    pub fn new() -> Self {
        Self {
            required_capability: "model_invocation".into(),
        }
    }

    /// Invoke a model through the governed bus.
    ///
    /// Validates the capability token before routing to the adapter.
    /// Records provenance for every invocation.
    pub fn invoke(&self, request: ModelRequest) -> Result<ModelResponse, ModelError> {
        // Validate token expiry.
        if request.token.is_expired() {
            return Err(ModelError::TokenExpired);
        }

        // Validate capability type.
        if request.token.capability != self.required_capability {
            return Err(ModelError::InvalidCapability {
                expected: self.required_capability.clone(),
                actual: request.token.capability.clone(),
            });
        }

        let start = std::time::Instant::now();

        // In a real implementation this would route to a model adapter.
        // For now we return a governed placeholder response.
        let output = format!("[governed-response] model={}", request.model_id);

        let latency = start.elapsed().as_millis() as u64;

        Ok(ModelResponse {
            output,
            provenance: ProvenanceRecord {
                trace_id: Uuid::new_v4().to_string(),
                model_id: request.model_id,
                invoked_at: Utc::now(),
                latency_ms: latency,
            },
        })
    }
}

impl Default for ModelRouter {
    fn default() -> Self {
        Self::new()
    }
}
