//! Pipeline stage definitions and context.

use thiserror::Error;

/// Errors that can occur during pipeline execution.
#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("STOP-WINS: pipeline halted by user revocation")]
    StopWins,

    #[error("stage '{stage}' failed: {reason}")]
    StageFailure { stage: String, reason: String },

    #[error("governance check failed: {0}")]
    GovernanceFailure(String),
}

/// Context passed through pipeline stages.
#[derive(Debug, Clone)]
pub struct PipelineContext {
    /// Whether stop-wins has been signaled.
    pub stop_signaled: bool,
    /// Artifacts produced by completed stages.
    pub artifacts: Vec<String>,
    /// Key-value metadata for inter-stage communication.
    pub metadata: std::collections::HashMap<String, String>,
}

impl PipelineContext {
    pub fn new() -> Self {
        Self {
            stop_signaled: false,
            artifacts: Vec::new(),
            metadata: std::collections::HashMap::new(),
        }
    }
}

impl Default for PipelineContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of a successful pipeline run.
#[derive(Debug, Clone)]
pub struct PipelineResult {
    pub stages_completed: usize,
    pub artifacts: Vec<String>,
}

/// Trait for pipeline stages.
pub trait PipelineStage {
    /// Name of this stage for logging and tracing.
    fn name(&self) -> &str;

    /// Execute this stage, mutating the pipeline context.
    ///
    /// Returns `Ok(())` on success, or a `PipelineError` on failure.
    /// Failures cause the entire pipeline to fail closed.
    fn execute(&self, ctx: &mut PipelineContext) -> Result<(), PipelineError>;
}
