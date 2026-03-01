//! Callback-based progress reporter

use std::fmt;
use std::sync::Arc;

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::ProgressEvent;

/// Reports progress by invoking a user-supplied closure
pub struct CallbackReporter {
    callback: Arc<dyn Fn(ProgressEvent) + Send + Sync>,
}

impl fmt::Debug for CallbackReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackReporter").finish_non_exhaustive()
    }
}

impl CallbackReporter {
    /// Creates a new callback reporter that invokes the given closure on each event
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_progress::CallbackReporter;
    /// use download_manager_core::types::progress::ProgressEvent;
    /// use std::sync::Arc;
    ///
    /// let reporter = CallbackReporter::new(Arc::new(|event: ProgressEvent| {
    ///     println!("{event:?}");
    /// }));
    /// ```
    #[must_use]
    pub fn new(callback: Arc<dyn Fn(ProgressEvent) + Send + Sync>) -> Self {
        Self { callback }
    }
}

impl ProgressObserver for CallbackReporter {
    fn on_event(&self, event: &ProgressEvent) {
        (self.callback)(event.clone());
    }
}

impl Clone for CallbackReporter {
    fn clone(&self) -> Self {
        Self {
            callback: Arc::clone(&self.callback),
        }
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CallbackReporter>();
};

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    use download_manager_core::traits::progress::ProgressObserver;
    use download_manager_core::types::id::DownloadId;
    use download_manager_core::types::progress::ProgressEvent;

    use super::CallbackReporter;

    #[test]
    fn invokes_closure_on_event() {
        let counter = Arc::new(AtomicU64::new(0));
        let counter_clone = Arc::clone(&counter);

        let reporter = CallbackReporter::new(Arc::new(move |_event| {
            counter_clone.fetch_add(1, Ordering::Relaxed);
        }));

        let event = ProgressEvent::Started {
            id: DownloadId::from_raw(1),
            total_bytes: Some(1024),
        };

        reporter.on_event(&event);
        reporter.on_event(&event);

        assert_eq!(counter.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn cloned_reporter_shares_closure() {
        let counter = Arc::new(AtomicU64::new(0));
        let counter_clone = Arc::clone(&counter);

        let reporter = CallbackReporter::new(Arc::new(move |_event| {
            counter_clone.fetch_add(1, Ordering::Relaxed);
        }));
        let cloned = reporter.clone();

        let event = ProgressEvent::Cancelled {
            id: DownloadId::from_raw(42),
        };

        reporter.on_event(&event);
        cloned.on_event(&event);

        assert_eq!(counter.load(Ordering::Relaxed), 2);
    }
}
