//! Conflict resolver trait.
//!
//! Implement [`ConflictResolver`] to decide what happens when the download
//! destination already exists — skip, overwrite, rename, resume, or abort.

use crate::types::id::DownloadId;

/// Context provided to a conflict resolver when the target already exists.
#[cfg(all(feature = "alloc", feature = "std"))]
#[derive(Debug)]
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

/// Context provided to a conflict resolver when the target already exists.
#[cfg(all(feature = "alloc", not(feature = "std")))]
#[derive(Debug)]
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

/// Action to take when a conflict is detected.
#[non_exhaustive]
#[cfg(feature = "alloc")]
#[derive(Debug)]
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

/// Decides what to do when the output target already exists.
#[cfg(feature = "alloc")]
pub trait ConflictResolver: Send + Sync {
    /// Inspect the conflict context and return the desired action.
    fn resolve(&self, context: &ConflictContext) -> ConflictAction;
}
