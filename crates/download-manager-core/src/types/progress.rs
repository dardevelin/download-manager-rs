//! Progress reporting types.

use core::fmt;
use core::time::Duration;

#[cfg(feature = "alloc")]
use crate::types::error::DownloadError;
use crate::types::id::DownloadId;
use crate::types::status::DownloadStatus;

/// Snapshot of a download's current progress
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadProgress {
    /// Unique download identifier
    pub id: DownloadId,
    /// Current lifecycle status
    pub status: DownloadStatus,
    /// Bytes transferred so far
    pub bytes_downloaded: u64,
    /// Total expected bytes, if known
    pub total_bytes: Option<u64>,
    /// Current transfer speed in bytes per second
    pub speed_bytes_per_sec: f64,
    /// Time elapsed since the download started
    pub elapsed: Duration,
    /// Estimated time remaining, if total size is known
    pub eta: Option<Duration>,
}

impl DownloadProgress {
    /// Create a builder pre-populated with the two required fields
    ///
    /// Use the builder when you want to set only a subset of optional fields
    /// without specifying every parameter.
    #[must_use]
    pub fn builder(id: DownloadId, status: DownloadStatus) -> DownloadProgressBuilder {
        DownloadProgressBuilder {
            id,
            status,
            bytes_downloaded: 0,
            total_bytes: None,
            speed_bytes_per_sec: 0.0,
            elapsed: Duration::ZERO,
            eta: None,
        }
    }

    /// Percentage complete (0.0..=100.0), or `None` if total is unknown
    #[must_use]
    pub fn percentage(&self) -> Option<f64> {
        self.total_bytes.map(|total| {
            if total == 0 {
                100.0
            } else {
                (self.bytes_downloaded as f64 / total as f64) * 100.0
            }
        })
    }

    /// Returns `true` if the download has completed
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.status == DownloadStatus::Completed
    }

    /// Human-readable speed string (e.g., "12.5 MiB/s")
    #[must_use]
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
            alloc::format!("{s:.0} B/s")
        }
    }
}

impl fmt::Display for DownloadProgress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.total_bytes, self.percentage()) {
            (Some(total), Some(pct)) => {
                write!(
                    f,
                    "[{}] {} {}/{} ({:.1}%)",
                    self.id, self.status, self.bytes_downloaded, total, pct,
                )
            }
            _ => {
                write!(
                    f,
                    "[{}] {} {}/? (?%)",
                    self.id, self.status, self.bytes_downloaded,
                )
            }
        }
    }
}

// ── DownloadProgressBuilder ─────────────────────────────────────────

/// Builder for [`DownloadProgress`] providing a forward-compatible
/// construction path (since `DownloadProgress` is `#[non_exhaustive]`
/// — new fields may be added in the future).
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadProgressBuilder {
    id: DownloadId,
    status: DownloadStatus,
    bytes_downloaded: u64,
    total_bytes: Option<u64>,
    speed_bytes_per_sec: f64,
    elapsed: Duration,
    eta: Option<Duration>,
}

impl DownloadProgressBuilder {
    /// Set the number of bytes downloaded so far
    #[must_use]
    pub fn bytes_downloaded(mut self, bytes: u64) -> Self {
        self.bytes_downloaded = bytes;
        self
    }

    /// Set the total expected bytes
    #[must_use]
    pub fn total_bytes(mut self, total: Option<u64>) -> Self {
        self.total_bytes = total;
        self
    }

    /// Set the current transfer speed in bytes per second
    #[must_use]
    pub fn speed_bytes_per_sec(mut self, speed: f64) -> Self {
        self.speed_bytes_per_sec = speed;
        self
    }

    /// Set the time elapsed since the download started
    #[must_use]
    pub fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = elapsed;
        self
    }

    /// Set the estimated time remaining
    #[must_use]
    pub fn eta(mut self, eta: Option<Duration>) -> Self {
        self.eta = eta;
        self
    }

    /// Consume the builder and produce a [`DownloadProgress`]
    #[must_use]
    pub fn build(self) -> DownloadProgress {
        DownloadProgress {
            id: self.id,
            status: self.status,
            bytes_downloaded: self.bytes_downloaded,
            total_bytes: self.total_bytes,
            speed_bytes_per_sec: self.speed_bytes_per_sec,
            elapsed: self.elapsed,
            eta: self.eta,
        }
    }
}

// ── ProgressEvent ───────────────────────────────────────────────────

/// Progress event emitted during download operations
#[non_exhaustive]
#[derive(Debug, Clone)]
#[cfg(feature = "alloc")]
pub enum ProgressEvent {
    /// The download has started; total size may be known
    Started {
        /// Unique download identifier
        id: DownloadId,
        /// Total expected bytes, if the server provided `Content-Length`
        total_bytes: Option<u64>,
    },
    /// New data was received
    BytesReceived {
        /// Unique download identifier
        id: DownloadId,
        /// Cumulative bytes downloaded so far
        bytes_downloaded: u64,
        /// Total expected bytes, if known
        total_bytes: Option<u64>,
    },
    /// A chunk finished downloading
    ChunkCompleted {
        /// Unique download identifier
        id: DownloadId,
        /// Index of the completed chunk
        chunk_index: u32,
    },
    /// A failed attempt is being retried
    Retrying {
        /// Unique download identifier
        id: DownloadId,
        /// Attempt number (1-based)
        attempt: u32,
        /// Human-readable retry reason
        reason: alloc::string::String,
    },
    /// The download completed successfully
    Completed {
        /// Unique download identifier
        id: DownloadId,
        /// Total bytes downloaded
        total_bytes: u64,
        /// Wall-clock duration
        duration: Duration,
    },
    /// The download failed
    Failed {
        /// Unique download identifier
        id: DownloadId,
        /// The error that caused the download to fail
        error: DownloadError,
    },
    /// The download was cancelled
    Cancelled {
        /// Unique download identifier
        id: DownloadId,
    },
}

#[cfg(feature = "alloc")]
impl PartialEq for ProgressEvent {
    #[expect(
        clippy::match_same_arms,
        reason = "each variant must be matched explicitly for correctness"
    )]
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Started {
                    id: a_id,
                    total_bytes: a_tb,
                },
                Self::Started {
                    id: b_id,
                    total_bytes: b_tb,
                },
            ) => a_id == b_id && a_tb == b_tb,
            (
                Self::BytesReceived {
                    id: a,
                    bytes_downloaded: ab,
                    total_bytes: at,
                },
                Self::BytesReceived {
                    id: b,
                    bytes_downloaded: bb,
                    total_bytes: bt,
                },
            ) => a == b && ab == bb && at == bt,
            (
                Self::ChunkCompleted {
                    id: a,
                    chunk_index: ai,
                },
                Self::ChunkCompleted {
                    id: b,
                    chunk_index: bi,
                },
            ) => a == b && ai == bi,
            (
                Self::Retrying {
                    id: a,
                    attempt: aa,
                    reason: ar,
                },
                Self::Retrying {
                    id: b,
                    attempt: ba,
                    reason: br,
                },
            ) => a == b && aa == ba && ar == br,
            (
                Self::Completed {
                    id: a,
                    total_bytes: at,
                    duration: ad,
                },
                Self::Completed {
                    id: b,
                    total_bytes: bt,
                    duration: bd,
                },
            ) => a == b && at == bt && ad == bd,
            (Self::Failed { id: a, .. }, Self::Failed { id: b, .. }) => a == b,
            (Self::Cancelled { id: a }, Self::Cancelled { id: b }) => a == b,
            _ => false,
        }
    }
}

// ── ChunkProgress ───────────────────────────────────────────────────

/// Progress of a single chunk within a chunked download
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkProgress {
    /// Zero-based chunk index
    pub chunk_index: u32,
    /// Bytes downloaded for this chunk so far
    pub bytes_downloaded: u64,
    /// Total size of this chunk in bytes
    pub total_bytes: u64,
}

impl ChunkProgress {
    /// Creates a new chunk progress snapshot
    #[must_use]
    pub fn new(chunk_index: u32, bytes_downloaded: u64, total_bytes: u64) -> Self {
        Self {
            chunk_index,
            bytes_downloaded,
            total_bytes,
        }
    }
}

impl fmt::Display for ChunkProgress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "chunk {}: {}/{}",
            self.chunk_index, self.bytes_downloaded, self.total_bytes,
        )
    }
}

// ── Send + Sync assertions ──────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadProgress>();
    assert_send_sync::<ChunkProgress>();
    assert_send_sync::<DownloadProgressBuilder>();
};

#[cfg(feature = "alloc")]
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ProgressEvent>();
};
