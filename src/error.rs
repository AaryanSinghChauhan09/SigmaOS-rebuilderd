//! Error types for the rebuilderd component.

/// Errors in rebuilderd operations.
#[derive(Debug, thiserror::Error)]
pub enum RebuilderdError {
    /// Build failed.
    #[error("build failed: {0}")]
    BuildFailed(String),

    /// Queue is empty.
    #[error("queue empty")]
    QueueEmpty,

    /// Invalid state transition.
    #[error("invalid transition: {0}")]
    InvalidTransition(String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
