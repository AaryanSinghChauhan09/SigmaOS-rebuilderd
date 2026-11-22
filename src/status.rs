//! Package build status tracking.
//!
//! Upstream rebuilderd workers report per-package build status to
//! archlinux.org (rebuilt-by tracking). This port models the status
//! data + the JSON report format.

/// Build status for one package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildStatus {
    /// Not yet built.
    Unknown,
    /// Build in progress.
    Building,
    /// Built successfully.
    Success,
    /// Build failed.
    Failed,
    /// Build skipped (unreproducible/blocked).
    Skipped,
}

/// Per-package status record.
#[derive(Debug, Clone)]
pub struct PackageStatus {
    /// Repo.
    pub repo: String,
    /// Package name.
    pub pkgname: String,
    /// Package version.
    pub pkgver: String,
    /// Build status.
    pub status: BuildStatus,
    /// Worker that built it.
    pub worker: String,
    /// Build timestamp.
    pub timestamp: i64,
    /// Build log URL (optional).
    pub log_url: Option<String>,
}

/// A status report for archlinux.org upload.
#[derive(Debug)]
pub struct StatusReport {
    /// Worker name.
    pub worker: String,
    /// Packages reported.
    pub packages: Vec<PackageStatus>,
    /// Report timestamp.
    pub timestamp: i64,
}

impl StatusReport {
    /// Serialize to JSON-ish format (upstream uses JSON).
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"worker\":\"");
        out.push_str(&self.worker);
        out.push_str("\",\"packages\":[");
        for (i, p) in self.packages.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"repo\":\"{}\",\"pkgname\":\"{}\",\"pkgver\":\"{}\",\"status\":\"{}\",\"worker\":\"{}\"}}",
                p.repo,
                p.pkgname,
                p.pkgver,
                match p.status {
                    BuildStatus::Unknown => "unknown",
                    BuildStatus::Building => "building",
                    BuildStatus::Success => "success",
                    BuildStatus::Failed => "failed",
                    BuildStatus::Skipped => "skipped",
                },
                p.worker
            ));
        }
        out.push_str(&format!("],\"timestamp\":{}}}", self.timestamp));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_report_json() {
        let report = StatusReport {
            worker: "w1".into(),
            packages: vec![PackageStatus {
                repo: "extra".into(),
                pkgname: "foo".into(),
                pkgver: "1.0-1".into(),
                status: BuildStatus::Success,
                worker: "w1".into(),
                timestamp: 1000,
                log_url: None,
            }],
            timestamp: 1000,
        };
        let json = report.to_json();
        assert!(json.contains("\"worker\":\"w1\""));
        assert!(json.contains("\"status\":\"success\""));
    }
}
