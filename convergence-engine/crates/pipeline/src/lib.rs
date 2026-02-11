//! Pipeline: governed processing stages for convergence operations.
//!
//! The pipeline orchestrates the flow from corpus ingestion through CPACK
//! resolution to final synthesis output. Every stage is governed by trust
//! group policies and stop-wins checks.
//!
//! # Invariants
//! - Every pipeline run checks stop-wins before each stage.
//! - Fail-closed on any stage error... no partial outputs.
//! - Pipeline stages are deterministic given the same inputs.
//!
//! # Corpus Reference
//! - Mathison: governed-executor.ts (commit 624dd9e)
//! - Mathison: ONE_PATH_LAW.md (commit 624dd9e)

pub mod stages;

pub use stages::{PipelineContext, PipelineError, PipelineResult, PipelineStage};

/// Run the full convergence pipeline.
///
/// Executes each stage in order, checking stop-wins between stages.
/// Returns the final pipeline result or fails closed on any error.
pub fn run_pipeline(
    stages: &[Box<dyn PipelineStage>],
    ctx: &mut PipelineContext,
) -> Result<PipelineResult, PipelineError> {
    for stage in stages {
        // Check stop-wins before each stage.
        if ctx.stop_signaled {
            return Err(PipelineError::StopWins);
        }

        tracing::info!(stage = stage.name(), "executing pipeline stage");
        stage.execute(ctx)?;
    }

    Ok(PipelineResult {
        stages_completed: stages.len(),
        artifacts: ctx.artifacts.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockStage {
        name: String,
    }

    impl PipelineStage for MockStage {
        fn name(&self) -> &str {
            &self.name
        }

        fn execute(&self, ctx: &mut PipelineContext) -> Result<(), PipelineError> {
            ctx.artifacts.push(format!("artifact_from_{}", self.name));
            Ok(())
        }
    }

    struct FailingStage;

    impl PipelineStage for FailingStage {
        fn name(&self) -> &str {
            "failing"
        }

        fn execute(&self, _ctx: &mut PipelineContext) -> Result<(), PipelineError> {
            Err(PipelineError::StageFailure {
                stage: "failing".into(),
                reason: "intentional test failure".into(),
            })
        }
    }

    #[test]
    fn pipeline_runs_all_stages() {
        let stages: Vec<Box<dyn PipelineStage>> = vec![
            Box::new(MockStage {
                name: "ingest".into(),
            }),
            Box::new(MockStage {
                name: "resolve".into(),
            }),
            Box::new(MockStage {
                name: "synthesize".into(),
            }),
        ];
        let mut ctx = PipelineContext::new();
        let result = run_pipeline(&stages, &mut ctx).expect("pipeline should succeed");
        assert_eq!(result.stages_completed, 3);
        assert_eq!(result.artifacts.len(), 3);
    }

    #[test]
    fn pipeline_stop_wins_halts() {
        let stages: Vec<Box<dyn PipelineStage>> = vec![Box::new(MockStage {
            name: "ingest".into(),
        })];
        let mut ctx = PipelineContext::new();
        ctx.stop_signaled = true;
        let result = run_pipeline(&stages, &mut ctx);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PipelineError::StopWins));
    }

    #[test]
    fn pipeline_fail_closed_on_stage_error() {
        let stages: Vec<Box<dyn PipelineStage>> = vec![
            Box::new(MockStage { name: "ok".into() }),
            Box::new(FailingStage),
        ];
        let mut ctx = PipelineContext::new();
        let result = run_pipeline(&stages, &mut ctx);
        assert!(result.is_err());
    }
}
