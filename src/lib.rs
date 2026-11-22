//! SigmaOS-rebuilderd component.
//!
//! Rust implementation of `archlinux/rebuilderd`: Arch's distributed
//! reproducible-build orchestrator — workers sync repos, build packages
//! in clean chroots, sign results, and upload status to archlinux.org.
//!
//! This port implements the orchestration core: worker model (sync →
//! build → sign → upload), build queue scheduling, and per-package
//! status tracking — the logic upstream's Go worker/server implement.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod queue;
pub mod status;
pub mod worker;

pub use error::RebuilderdError;
pub use queue::{BuildJob, BuildQueue, JobState, QueueStats, schedule_next};
pub use status::{BuildStatus, PackageStatus, StatusReport};
pub use worker::{Worker, WorkerConfig, WorkerState, WorkerStats};
