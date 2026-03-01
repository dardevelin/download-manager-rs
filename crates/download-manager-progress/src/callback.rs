//! Callback-based progress reporter.

use std::fmt;
use std::sync::Arc;

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::ProgressEvent;

/// Reports progress by invoking a user-supplied closure.
pub struct CallbackReporter {
    callback: Arc<dyn Fn(ProgressEvent) + Send + Sync>,
}

impl fmt::Debug for CallbackReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackReporter").finish_non_exhaustive()
    }
}

impl CallbackReporter {
    /// Creates a new callback reporter that invokes the given closure on each event.
    pub fn new(callback: Arc<dyn Fn(ProgressEvent) + Send + Sync>) -> Self {
        Self { callback }
    }
}

impl ProgressObserver for CallbackReporter {
    fn on_event(&self, event: &ProgressEvent) {
        (self.callback)(event.clone());
    }
}
