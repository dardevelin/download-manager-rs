//! Conflict resolution implementations

use std::path::MAIN_SEPARATOR_STR;

use download_manager_core::traits::conflict::{ConflictAction, ConflictContext, ConflictResolver};
use download_manager_core::types::policy::ConflictPolicy;

/// Always skips the download
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SkipResolver;

impl ConflictResolver for SkipResolver {
    fn resolve(&self, _context: &ConflictContext) -> ConflictAction {
        ConflictAction::Skip
    }
}

/// Always overwrites the existing file
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct OverwriteResolver;

impl ConflictResolver for OverwriteResolver {
    fn resolve(&self, _context: &ConflictContext) -> ConflictAction {
        ConflictAction::Overwrite
    }
}

/// Generates a renamed path by appending a numeric suffix before the extension
///
/// The caller is responsible for incrementing the suffix across retries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenameResolver {
    suffix: u32,
}

impl RenameResolver {
    /// Creates a new `RenameResolver` with the given numeric suffix
    ///
    /// The `suffix` is the number inserted before the file extension in parentheses.
    /// For example, `suffix = 1` turns `"file.txt"` into `"file (1).txt"`, and
    /// `suffix = 0` produces `"file (0).txt"`.
    ///
    /// This resolver does **not** check the filesystem — the caller is responsible
    /// for choosing (and incrementing) the suffix to avoid collisions.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use download_manager_conflict::RenameResolver;
    /// use download_manager_core::traits::conflict::{ConflictAction, ConflictContext, ConflictResolver};
    /// use download_manager_core::types::id::DownloadId;
    ///
    /// let ctx = ConflictContext::new(
    ///     DownloadId::from_raw(1),
    ///     std::path::PathBuf::from("/tmp/file.txt"),
    ///     100,
    ///     Some(200),
    /// );
    /// let resolver = RenameResolver::new(1);
    /// match resolver.resolve(&ctx) {
    ///     ConflictAction::Rename(path) => assert!(path.ends_with("file (1).txt")),
    ///     _ => panic!("expected Rename"),
    /// }
    /// ```
    #[must_use]
    pub fn new(suffix: u32) -> Self {
        Self { suffix }
    }
}

impl ConflictResolver for RenameResolver {
    /// # Limitations
    ///
    /// Non-UTF-8 path components produce a lossy conversion; the renamed
    /// path may not round-trip exactly on such file systems.
    fn resolve(&self, context: &ConflictContext) -> ConflictAction {
        let path = &context.path;
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let ext = path.extension().and_then(|s| s.to_str());
        let parent = path.parent().and_then(|p| p.to_str()).unwrap_or("");
        let renamed = if let Some(ext) = ext {
            if parent.is_empty() {
                format!("{stem} ({}).{ext}", self.suffix)
            } else {
                format!("{parent}{MAIN_SEPARATOR_STR}{stem} ({}).{ext}", self.suffix)
            }
        } else if parent.is_empty() {
            format!("{stem} ({})", self.suffix)
        } else {
            format!("{parent}{MAIN_SEPARATOR_STR}{stem} ({})", self.suffix)
        };
        ConflictAction::Rename(renamed)
    }
}

/// Resumes the download if the existing file is smaller than expected, otherwise skips
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ResumeResolver;

impl ConflictResolver for ResumeResolver {
    fn resolve(&self, context: &ConflictContext) -> ConflictAction {
        if let Some(expected) = context.expected_size {
            if context.existing_size < expected {
                return ConflictAction::Resume;
            }
        }
        ConflictAction::Skip
    }
}

/// Always aborts the download with an error
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ErrorResolver;

impl ConflictResolver for ErrorResolver {
    fn resolve(&self, _context: &ConflictContext) -> ConflictAction {
        ConflictAction::Abort
    }
}

/// Resolve a conflict using a `ConflictPolicy`, returning the appropriate `ConflictAction`
///
/// # Examples
///
/// ```
/// use download_manager_conflict::resolve;
/// use download_manager_core::types::policy::ConflictPolicy;
/// use download_manager_core::traits::conflict::ConflictContext;
/// use download_manager_core::types::id::DownloadId;
///
/// let ctx = ConflictContext::new(
///     DownloadId::from_raw(1),
///     std::path::PathBuf::from("/tmp/file.txt"),
///     100,
///     Some(200),
/// );
/// let action = resolve(&ConflictPolicy::Skip, &ctx);
/// # use download_manager_core::traits::conflict::ConflictAction;
/// assert!(matches!(action, ConflictAction::Skip));
/// ```
#[must_use]
pub fn resolve(policy: &ConflictPolicy, context: &ConflictContext) -> ConflictAction {
    match policy {
        ConflictPolicy::Skip => SkipResolver.resolve(context),
        ConflictPolicy::Overwrite => OverwriteResolver.resolve(context),
        // Start with suffix 1 for the first rename attempt.
        ConflictPolicy::Rename => RenameResolver::new(1).resolve(context),
        ConflictPolicy::Resume => ResumeResolver.resolve(context),
        ConflictPolicy::Error => ErrorResolver.resolve(context),
        ConflictPolicy::Custom(resolver) => resolver.resolve(context),
        _ => ConflictAction::Abort,
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<OverwriteResolver>();
    assert_send_sync::<RenameResolver>();
    assert_send_sync::<SkipResolver>();
    assert_send_sync::<ResumeResolver>();
    assert_send_sync::<ErrorResolver>();
};
