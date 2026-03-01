//! Download status states.

/// The current state of a download
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum DownloadStatus {
    /// Waiting in the queue to start
    #[default]
    Queued,
    /// Actively transferring data
    Downloading,
    /// Download paused by user
    Paused,
    /// Verifying integrity (checksum)
    Verifying,
    /// Download completed successfully
    Completed,
    /// Download failed with an error description
    #[cfg(feature = "alloc")]
    Failed(alloc::string::String),
    /// Download was cancelled
    Cancelled,
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadStatus>();
};

impl core::fmt::Display for DownloadStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Queued => f.write_str("Queued"),
            Self::Downloading => f.write_str("Downloading"),
            Self::Paused => f.write_str("Paused"),
            Self::Verifying => f.write_str("Verifying"),
            Self::Completed => f.write_str("Completed"),
            #[cfg(feature = "alloc")]
            Self::Failed(msg) => write!(f, "Failed: {msg}"),
            Self::Cancelled => f.write_str("Cancelled"),
        }
    }
}
