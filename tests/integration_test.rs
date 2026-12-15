//! Integration tests for sigmaos-rebuilderd.

use sigmaos_rebuilderd::*;

#[test]
fn test_full_build_cycle() {
    let mut q = BuildQueue::new();
    let id = q.enqueue(BuildJob::new(0, "extra", "pkg", "1.0-1", "x86_64"));
    let mut w = Worker::new(WorkerConfig::default());
    let job = q.schedule_next("w1").unwrap();
    w.start_build(job.id).unwrap();
    w.finish_build(true);
    q.finish(id, true).unwrap();
    assert_eq!(q.stats().done, 1);
}

#[test]
fn test_status_report() {
    let r = StatusReport {
        worker: "w".into(),
        packages: vec![PackageStatus {
            repo: "extra".into(),
            pkgname: "x".into(),
            pkgver: "1".into(),
            status: BuildStatus::Success,
            worker: "w".into(),
            timestamp: 0,
            log_url: None,
        }],
        timestamp: 0,
    };
    assert!(r.to_json().contains("success"));
}
