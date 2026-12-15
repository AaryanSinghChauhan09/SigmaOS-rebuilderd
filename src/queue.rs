//! Build queue — scheduling build jobs.

/// Job state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Waiting to be picked up.
    Queued,
    /// Currently building.
    Building,
    /// Completed successfully.
    Done,
    /// Failed.
    Failed,
    /// Cancelled.
    Cancelled,
}

/// A build job.
#[derive(Debug, Clone)]
pub struct BuildJob {
    /// Unique job id.
    pub id: u64,
    /// Repo (e.g. `core`, `extra`, `multilib`).
    pub repo: String,
    /// Package name.
    pub pkgname: String,
    /// Package version (`pkgver-pkgrel`).
    pub pkgver: String,
    /// Architecture.
    pub arch: String,
    /// Job state.
    pub state: JobState,
    /// Priority (higher = sooner).
    pub priority: i32,
    /// Enqueue timestamp.
    pub enqueued: i64,
    /// Worker that took it.
    pub worker: Option<String>,
}

impl BuildJob {
    /// New queued job.
    pub fn new(id: u64, repo: &str, pkgname: &str, pkgver: &str, arch: &str) -> Self {
        Self {
            id,
            repo: repo.into(),
            pkgname: pkgname.into(),
            pkgver: pkgver.into(),
            arch: arch.into(),
            state: JobState::Queued,
            priority: 0,
            enqueued: 0,
            worker: None,
        }
    }
}

/// A build queue (priority-ordered).
#[derive(Debug, Default)]
pub struct BuildQueue {
    /// Jobs sorted by priority desc, then enqueue order.
    pub jobs: Vec<BuildJob>,
    /// Next job id.
    next_id: u64,
}

impl BuildQueue {
    /// New empty queue.
    pub fn new() -> Self {
        Self {
            jobs: Vec::new(),
            next_id: 1,
        }
    }

    /// Enqueue a job.
    pub fn enqueue(&mut self, mut job: BuildJob) -> u64 {
        job.id = self.next_id;
        self.next_id += 1;
        job.state = JobState::Queued;
        let id = job.id;
        self.jobs.push(job);
        self.sort();
        id
    }

    /// Schedule next job for a worker.
    pub fn schedule_next(&mut self, worker: &str) -> Result<BuildJob, crate::RebuilderdError> {
        let job = self
            .jobs
            .iter_mut()
            .find(|j| j.state == JobState::Queued)
            .ok_or(crate::RebuilderdError::QueueEmpty)?;
        job.state = JobState::Building;
        job.worker = Some(worker.to_string());
        Ok(job.clone())
    }

    /// Mark a job done/failed.
    pub fn finish(&mut self, id: u64, success: bool) -> Result<(), crate::RebuilderdError> {
        let job = self.jobs.iter_mut().find(|j| j.id == id).ok_or_else(|| {
            crate::RebuilderdError::InvalidTransition(format!("job {id} not found"))
        })?;
        job.state = if success {
            JobState::Done
        } else {
            JobState::Failed
        };
        Ok(())
    }

    /// Cancel a queued job.
    pub fn cancel(&mut self, id: u64) -> Result<(), crate::RebuilderdError> {
        let job = self.jobs.iter_mut().find(|j| j.id == id).ok_or_else(|| {
            crate::RebuilderdError::InvalidTransition(format!("job {id} not found"))
        })?;
        if job.state != JobState::Queued {
            return Err(crate::RebuilderdError::InvalidTransition(
                "only queued jobs can be cancelled".into(),
            ));
        }
        job.state = JobState::Cancelled;
        Ok(())
    }

    /// Queue stats.
    pub fn stats(&self) -> QueueStats {
        let mut s = QueueStats::default();
        for j in &self.jobs {
            match j.state {
                JobState::Queued => s.queued += 1,
                JobState::Building => s.building += 1,
                JobState::Done => s.done += 1,
                JobState::Failed => s.failed += 1,
                JobState::Cancelled => s.cancelled += 1,
            }
        }
        s
    }

    fn sort(&mut self) {
        self.jobs.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then(a.enqueued.cmp(&b.enqueued))
        });
    }
}

/// Queue statistics.
#[derive(Debug, Default)]
pub struct QueueStats {
    /// Queued jobs.
    pub queued: usize,
    /// Building jobs.
    pub building: usize,
    /// Done jobs.
    pub done: usize,
    /// Failed jobs.
    pub failed: usize,
    /// Cancelled jobs.
    pub cancelled: usize,
}

/// Schedule next job (convenience wrapper).
pub fn schedule_next(
    queue: &mut BuildQueue,
    worker: &str,
) -> Result<BuildJob, crate::RebuilderdError> {
    queue.schedule_next(worker)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enqueue_schedule() {
        let mut q = BuildQueue::new();
        q.enqueue(BuildJob::new(0, "extra", "foo", "1.0-1", "x86_64"));
        let job = q.schedule_next("worker1").unwrap();
        assert_eq!(job.state, JobState::Building);
        assert_eq!(job.worker.as_deref(), Some("worker1"));
    }

    #[test]
    fn test_priority_order() {
        let mut q = BuildQueue::new();
        let mut low = BuildJob::new(0, "extra", "low", "1.0-1", "x86_64");
        low.priority = 1;
        let mut high = BuildJob::new(0, "extra", "high", "1.0-1", "x86_64");
        high.priority = 10;
        q.enqueue(low);
        q.enqueue(high);
        let job = q.schedule_next("w").unwrap();
        assert_eq!(job.pkgname, "high");
    }

    #[test]
    fn test_finish_cancel() {
        let mut q = BuildQueue::new();
        let id = q.enqueue(BuildJob::new(0, "core", "a", "1.0-1", "x86_64"));
        q.finish(id, true).unwrap();
        assert_eq!(q.stats().done, 1);
        // Can't cancel done job.
        assert!(q.cancel(id).is_err());
    }
}
