use crate::Error;
use std::{path::PathBuf, time::Duration};

/// Whether the chain published its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputStatus {
    /// The candidate was written. Without safe output it may be larger or partial.
    Written,
    /// Safe output kept the original bytes because the candidate was not smaller.
    KeptOriginal,
    /// Safe output left the destination untouched because an optimizer failed.
    Discarded,
}

/// The result of one entry in the configured chain.
#[derive(Debug)]
pub enum OptimizerStatus {
    /// The optimizer returned successfully, which does not imply a size reduction.
    Succeeded,
    /// The optimizer did not support the current image.
    Skipped,
    /// The optimizer failed and the error policy allowed the chain to continue.
    Failed(Error),
}

/// Timing and status of a configured optimizer, including skipped entries.
#[derive(Debug)]
pub struct OptimizerReport {
    /// Optimizer name, in configured execution order.
    pub name: String,
    /// Execution result or reason the optimizer did not run.
    pub status: OptimizerStatus,
    /// Time spent checking support and executing this optimizer.
    pub elapsed: Duration,
}

/// Result of a completed chain. Aborted chains return an [`Error`] instead.
#[derive(Debug)]
pub struct OptimizationReport {
    /// Requested input path, with file URLs resolved.
    pub input: PathBuf,
    /// Requested destination, not the safe-mode working path.
    pub output: PathBuf,
    /// Input size before running any optimizer.
    pub original_bytes: u64,
    /// Candidate size before acceptance, or `None` if a failed optimizer removed it.
    pub candidate_bytes: Option<u64>,
    /// Whether the destination was written, retained or left untouched on failure.
    pub status: OutputStatus,
    /// Total time, including copying, optimizer execution and publication.
    pub elapsed: Duration,
    /// Every configured optimizer, in execution order.
    pub optimizers: Vec<OptimizerReport>,
}

impl OptimizationReport {
    /// Bytes saved by a published candidate; zero for growth or discarded output.
    pub fn bytes_saved(&self) -> u64 {
        if self.status == OutputStatus::Written {
            self.original_bytes
                .saturating_sub(self.candidate_bytes.unwrap_or(self.original_bytes))
        } else {
            0
        }
    }
}
