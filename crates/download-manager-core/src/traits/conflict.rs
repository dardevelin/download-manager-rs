//! Conflict resolver trait.
//!
//! Implement [`ConflictResolver`] to decide what happens when the download
//! destination already exists — skip, overwrite, rename, resume, or abort.

use crate::types::id::DownloadId;

/// Context provided to a conflict resolver when the target already exists
#[non_exhaustive]
#[cfg(all(feature = "alloc", feature = "std"))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConflictContext {
    /// The unique identifier of the download.
    pub id: DownloadId,
    /// Path of the existing file.
    pub path: std::path::PathBuf,
    /// Size of the existing file in bytes.
    pub existing_size: u64,
    /// Expected total size of the download, if known.
    pub expected_size: Option<u64>,
}

#[cfg(all(feature = "alloc", feature = "std"))]
impl ConflictContext {
    /// Creates a new conflict context
    #[must_use]
    pub fn new(
        id: DownloadId,
        path: std::path::PathBuf,
        existing_size: u64,
        expected_size: Option<u64>,
    ) -> Self {
        Self {
            id,
            path,
            existing_size,
            expected_size,
        }
    }
}

/// Context provided to a conflict resolver when the target already exists
#[non_exhaustive]
#[cfg(all(feature = "alloc", not(feature = "std")))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConflictContext {
    /// The unique identifier of the download.
    pub id: DownloadId,
    /// Path of the existing file.
    pub path: alloc::string::String,
    /// Size of the existing file in bytes.
    pub existing_size: u64,
    /// Expected total size of the download, if known.
    pub expected_size: Option<u64>,
}

#[cfg(all(feature = "alloc", not(feature = "std")))]
impl ConflictContext {
    /// Creates a new conflict context
    #[must_use]
    pub fn new(
        id: DownloadId,
        path: alloc::string::String,
        existing_size: u64,
        expected_size: Option<u64>,
    ) -> Self {
        Self {
            id,
            path,
            existing_size,
            expected_size,
        }
    }
}

/// Action to take when a conflict is detected
#[non_exhaustive]
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConflictAction {
    /// Do nothing — skip the download entirely.
    Skip,
    /// Replace the existing file with the new download.
    Overwrite,
    /// Save the download to a new path.
    Rename(alloc::string::String),
    /// Resume from the existing partial data.
    Resume,
    /// Abort the download with an error.
    Abort,
}

#[cfg(feature = "alloc")]
impl core::fmt::Display for ConflictAction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Overwrite => f.write_str("overwrite"),
            Self::Rename(path) => write!(f, "rename({path})"),
            Self::Skip => f.write_str("skip"),
            Self::Resume => f.write_str("resume"),
            Self::Abort => f.write_str("abort"),
        }
    }
}

/// Decides what to do when the output target already exists
///
/// # Examples
///
/// ```
/// use download_manager_core::traits::conflict::{ConflictResolver, ConflictAction, ConflictContext};
///
/// struct AlwaysSkip;
///
/// impl ConflictResolver for AlwaysSkip {
///     fn resolve(&self, _ctx: &ConflictContext) -> ConflictAction {
///         ConflictAction::Skip
///     }
/// }
/// ```
#[cfg(feature = "alloc")]
pub trait ConflictResolver: Send + Sync {
    /// Inspect the conflict context and return the desired action
    fn resolve(&self, context: &ConflictContext) -> ConflictAction;
}

// ── Send + Sync assertions ──────────────────────────────────────────

#[cfg(feature = "alloc")]
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ConflictContext>();
    assert_send_sync::<ConflictAction>();
};
