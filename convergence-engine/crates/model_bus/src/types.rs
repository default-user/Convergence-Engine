//! Types for the model bus.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// A capability token authorizing a model invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityToken {
    pub token_id: String,
    pub capability: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl CapabilityToken {
    /// Create a test token with the given TTL in seconds.
    pub fn new_test(capability: impl Into<String>, ttl_seconds: i64) -> Self {
        let now = Utc::now();
        Self {
            token_id: Uuid::new_v4().to_string(),
            capability: capability.into(),
            issued_at: now,
            expires_at: now + Duration::seconds(ttl_seconds),
        }
    }

    /// Create an already-expired token for testing.
    pub fn new_expired(capability: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            token_id: Uuid::new_v4().to_string(),
            capability: capability.into(),
            issued_at: now - Duration::seconds(600),
            expires_at: now - Duration::seconds(300),
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
}

/// A request to invoke a model.
#[derive(Debug, Clone)]
pub struct ModelRequest {
    pub model_id: String,
    pub input: String,
    pub token: CapabilityToken,
}

/// A response from a model invocation.
#[derive(Debug, Clone)]
pub struct ModelResponse {
    pub output: String,
    pub provenance: ProvenanceRecord,
}

/// Provenance record for a model invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub trace_id: String,
    pub model_id: String,
    pub invoked_at: DateTime<Utc>,
    pub latency_ms: u64,
}

/// Errors from model bus operations.
#[derive(Debug, Error)]
pub enum ModelError {
    #[error("capability token expired")]
    TokenExpired,

    #[error("invalid capability: expected '{expected}', got '{actual}'")]
    InvalidCapability { expected: String, actual: String },

    #[error("model not found: {0}")]
    ModelNotFound(String),

    #[error("invocation failed: {0}")]
    InvocationFailed(String),
}

/// Trait for model adapters.
pub trait ModelAdapter {
    fn model_id(&self) -> &str;
    fn invoke(&self, input: &str) -> Result<String, ModelError>;
}
