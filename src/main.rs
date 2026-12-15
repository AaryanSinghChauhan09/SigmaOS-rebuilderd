//! rebuilderd — distributed build orchestrator CLI.

use sigmaos_rebuilderd::{BuildJob, BuildQueue, Worker, WorkerConfig};

fn main() {
    let mut q = BuildQueue::new();
    q.enqueue(BuildJob::new(0, "extra", "foo", "1.0-1", "x86_64"));
    q.enqueue(BuildJob::new(0, "multilib", "bar", "2.0-1", "x86_64"));
    let mut w = Worker::new(WorkerConfig::default());
    match q.schedule_next(&w.config.name) {
        Ok(job) => {
            w.start_build(job.id).unwrap();
            println!(
                "rebuilderd: building {}-{} ({})",
                job.pkgname, job.pkgver, job.repo
            );
            w.finish_build(true);
        }
        Err(e) => eprintln!("rebuilderd: {e}"),
    }
    let s = q.stats();
    println!(
        "queue: {} queued, {} done, {} failed",
        s.queued, s.done, s.failed
    );
}
