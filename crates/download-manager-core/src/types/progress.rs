//! Progress reporting types.

use core::time::Duration;

#[cfg(feature = "alloc")]
use crate::types::error::DownloadError;
use crate::types::id::DownloadId;
use crate::types::status::DownloadStatus;

/// Snapshot of a download's current progress.
#[derive(Debug, Clone)]
pub struct DownloadProgress {
    /// Unique download identifier.
    pub id: DownloadId,
    /// Current lifecycle status.
    pub status: DownloadStatus,
    /// Bytes transferred so far.
    pub bytes_downloaded: u64,
    /// Total expected bytes, if known.
    pub total_bytes: Option<u64>,
    /// Current transfer speed in bytes per second.
    pub speed_bytes_per_sec: f64,
    /// Time elapsed since the download started.
    pub elapsed: Duration,
    /// Estimated time remaining, if total size is known.
    pub eta: Option<Duration>,
}

impl DownloadProgress {
    /// Percentage complete (0.0..=100.0), or `None` if total is unknown.
    pub fn percentage(&self) -> Option<f64> {
        self.total_bytes.map(|total| {
            if total == 0 {
                100.0
            } else {
                (self.bytes_downloaded as f64 / total as f64) * 100.0
            }
        })
    }

    /// Returns `true` if the download has completed.
    pub fn is_complete(&self) -> bool {
        self.status == DownloadStatus::Completed
    }

    /// Human-readable speed string (e.g., "12.5 MiB/s").
    #[cfg(feature = "alloc")]
    pub fn speed_human_readable(&self) -> alloc::string::String {
        use crate::types::byte_size::{GIB_F64, KIB_F64, MIB_F64};

        let s = self.speed_bytes_per_sec;
        if s >= GIB_F64 {
            alloc::format!("{:.1} GiB/s", s / GIB_F64)
        } else if s >= MIB_F64 {
            alloc::format!("{:.1} MiB/s", s / MIB_F64)
        } else if s >= KIB_F64 {
            alloc::format!("{:.1} KiB/s", s / KIB_F64)
        } else {
            alloc::format!("{:.0} B/s", s)
        }
    }
}

/// Progress event emitted during download operations.
#[non_exhaustive]
#[derive(Debug, Clone)]
#[cfg(feature = "alloc")]
pub enum ProgressEvent {
    /// The download has started; total size may be known.
    Started {
        /// Unique download identifier.
        id: DownloadId,
        /// Total expected bytes, if the server provided `Content-Length`.
        total_bytes: Option<u64>,
    },
    /// New data was received.
    BytesReceived {
        /// Unique download identifier.
        id: DownloadId,
        /// Cumulative bytes downloaded so far.
        bytes_downloaded: u64,
        /// Total expected bytes, if known.
        total_bytes: Option<u64>,
    },
    /// A chunk finished downloading.
    ChunkCompleted {
        /// Unique download identifier.
        id: DownloadId,
        /// Index of the completed chunk.
        chunk_index: u32,
    },
    /// A failed attempt is being retried.
    Retrying {
        /// Unique download identifier.
        id: DownloadId,
        /// Attempt number (1-based).
        attempt: u32,
        /// Human-readable retry reason.
        reason: alloc::string::String,
    },
    /// The download completed successfully.
    Completed {
        /// Unique download identifier.
        id: DownloadId,
        /// Total bytes downloaded.
        total_bytes: u64,
        /// Wall-clock duration.
        duration: Duration,
    },
    /// The download failed.
    Failed {
        /// Unique download identifier.
        id: DownloadId,
        /// The error that caused the download to fail.
        error: DownloadError,
    },
    /// The download was cancelled.
    Cancelled {
        /// Unique download identifier.
        id: DownloadId,
    },
}

/// Progress of a single chunk within a chunked download.
#[derive(Debug, Clone)]
pub struct ChunkProgress {
    /// Zero-based chunk index.
    pub chunk_index: u32,
    /// Bytes downloaded for this chunk so far.
    pub bytes_downloaded: u64,
    /// Total size of this chunk in bytes.
    pub total_bytes: u64,
}
