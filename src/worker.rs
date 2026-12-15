//! Worker model — a rebuilderd build worker.
//!
//! Upstream workers: sync repo → pick job → clean chroot build →
//! sign package → upload build status to archlinux.org. This port
//! models worker state + the build lifecycle.

/// Worker state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    /// Idle, waiting for work.
    Idle,
    /// Syncing repo packages.
    Syncing,
    /// Building a package.
    Building,
    /// Signing built package.
    Signing,
    /// Uploading results.
    Uploading,
    /// Offline/error.
    Offline,
}

/// Worker configuration.
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// Worker name/hostname.
    pub name: String,
    /// Repos this worker builds (e.g. `["extra", "multilib"]`).
    pub repos: Vec<String>,
    /// Max concurrent builds.
    pub max_builds: usize,
    /// Whether to sign packages.
    pub sign: bool,
    /// Whether to upload status.
    pub upload: bool,
    /// Chroot name for builds.
    pub chroot: String,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            name: "worker".into(),
            repos: vec!["extra".into()],
            max_builds: 1,
            sign: true,
            upload: true,
            chroot: "rebuilderd".into(),
        }
    }
}

/// Worker runtime state.
#[derive(Debug)]
pub struct Worker {
    /// Config.
    pub config: WorkerConfig,
    /// Current state.
    pub state: WorkerState,
    /// Current job being built.
    pub current_job: Option<u64>,
    /// Stats.
    pub stats: WorkerStats,
}

impl Worker {
    /// New worker.
    pub fn new(config: WorkerConfig) -> Self {
        Self {
            config,
            state: WorkerState::Idle,
            current_job: None,
            stats: WorkerStats::default(),
        }
    }

    /// Transition to a new state.
    pub fn transition(&mut self, new: WorkerState) {
        self.state = new;
    }

    /// Start building a job.
    pub fn start_build(&mut self, job_id: u64) -> Result<(), crate::RebuilderdError> {
        if self.state == WorkerState::Building {
            return Err(crate::RebuilderdError::InvalidTransition(
                "already building".into(),
            ));
        }
        self.state = WorkerState::Building;
        self.current_job = Some(job_id);
        self.stats.builds_started += 1;
        Ok(())
    }

    /// Finish current build.
    pub fn finish_build(&mut self, success: bool) {
        if success {
            self.stats.builds_done += 1;
        } else {
            self.stats.builds_failed += 1;
        }
        self.current_job = None;
        self.state = WorkerState::Idle;
    }

    /// Whether worker can take a job for `repo`.
    pub fn can_build(&self, repo: &str) -> bool {
        self.config.repos.iter().any(|r| r == repo)
    }
}

/// Worker statistics.
#[derive(Debug, Default)]
pub struct WorkerStats {
    /// Builds started.
    pub builds_started: u64,
    /// Builds completed successfully.
    pub builds_done: u64,
    /// Builds failed.
    pub builds_failed: u64,
    /// Packages synced.
    pub packages_synced: u64,
    /// Results uploaded.
    pub uploaded: u64,
}

/// Build lifecycle steps (upstream worker loop).
pub fn build_lifecycle() -> Vec<WorkerState> {
    vec![
        WorkerState::Syncing,
        WorkerState::Building,
        WorkerState::Signing,
        WorkerState::Uploading,
        WorkerState::Idle,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_worker_lifecycle() {
        let mut w = Worker::new(WorkerConfig::default());
        w.start_build(1).unwrap();
        assert_eq!(w.state, WorkerState::Building);
        w.finish_build(true);
        assert_eq!(w.state, WorkerState::Idle);
        assert_eq!(w.stats.builds_done, 1);
    }

    #[test]
    fn test_can_build_repo() {
        let w = Worker::new(WorkerConfig {
            repos: vec!["extra".into(), "multilib".into()],
            ..Default::default()
        });
        assert!(w.can_build("extra"));
        assert!(!w.can_build("core"));
    }
}
