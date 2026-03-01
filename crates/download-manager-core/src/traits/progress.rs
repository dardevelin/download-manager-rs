//! Progress observer trait.
//!
//! Implement [`ProgressObserver`] to receive [`ProgressEvent`] notifications
//! as downloads start, receive data, retry, complete, or fail.

#[cfg(feature = "alloc")]
use crate::types::progress::ProgressEvent;

/// Receives progress notifications from the download manager
///
/// # Examples
///
/// ```
/// use download_manager_core::traits::progress::ProgressObserver;
/// use download_manager_core::types::progress::ProgressEvent;
///
/// struct PrintObserver;
///
/// impl ProgressObserver for PrintObserver {
///     fn on_event(&self, event: &ProgressEvent) {
///         println!("{event:?}");
///     }
/// }
/// ```
#[cfg(feature = "alloc")]
pub trait ProgressObserver: Send + Sync {
    /// Called for each progress event during a download's lifecycle
    fn on_event(&self, event: &ProgressEvent);
}
