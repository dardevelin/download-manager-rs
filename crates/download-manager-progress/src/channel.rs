//! Channel-based progress reporter

use std::fmt;

use tokio::sync::mpsc;

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::ProgressEvent;

/// Reports progress by sending events through an MPSC channel
///
/// Uses `try_send` so the caller is never blocked; events are dropped
/// silently if the consumer falls behind.
#[derive(Clone)]
pub struct ChannelReporter {
    sender: mpsc::Sender<ProgressEvent>,
}

impl fmt::Debug for ChannelReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChannelReporter")
            .field("capacity", &self.sender.capacity())
            .finish()
    }
}

impl ChannelReporter {
    /// Creates a new channel reporter that sends events through the given sender
    #[must_use]
    pub fn new(sender: mpsc::Sender<ProgressEvent>) -> Self {
        Self { sender }
    }
}

impl ProgressObserver for ChannelReporter {
    fn on_event(&self, event: &ProgressEvent) {
        let _ = self.sender.try_send(event.clone());
    }
}

/// Creates a paired `ChannelReporter` and receiver with the given channel capacity
///
/// The `buffer` parameter sets the maximum number of [`ProgressEvent`] items
/// that can be buffered before the reporter drops events via `try_send`.
///
/// # Panics
///
/// Panics if `buffer` is zero (tokio channels require a capacity of at least 1).
///
/// # Examples
///
/// ```
/// use download_manager_progress::progress_channel;
///
/// let (reporter, mut rx) = progress_channel(16);
/// ```
#[must_use]
pub fn progress_channel(buffer: usize) -> (ChannelReporter, mpsc::Receiver<ProgressEvent>) {
    assert!(buffer > 0, "progress channel buffer must be at least 1");
    let (tx, rx) = mpsc::channel(buffer);
    (ChannelReporter::new(tx), rx)
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ChannelReporter>();
};

#[cfg(test)]
mod tests {
    use download_manager_core::traits::progress::ProgressObserver;
    use download_manager_core::types::id::DownloadId;
    use download_manager_core::types::progress::ProgressEvent;

    use super::progress_channel;

    #[tokio::test]
    async fn sends_event_through_channel() {
        let (reporter, mut rx) = progress_channel(8);

        let event = ProgressEvent::Started {
            id: DownloadId::from_raw(1),
            total_bytes: Some(512),
        };

        reporter.on_event(&event);

        let received = rx.recv().await.expect("should receive event");
        assert_eq!(received, event);
    }

    #[tokio::test]
    async fn drops_events_when_buffer_full() {
        let (reporter, mut rx) = progress_channel(1);

        let event = ProgressEvent::Cancelled {
            id: DownloadId::from_raw(2),
        };

        // Fill the single-slot buffer.
        reporter.on_event(&event);
        // This event should be silently dropped.
        reporter.on_event(&event);

        let received = rx.recv().await.expect("should receive first event");
        assert_eq!(received, event);

        // Channel should now be empty — try_recv returns Err.
        rx.try_recv().unwrap_err();
    }

    #[test]
    #[should_panic(expected = "progress channel buffer must be at least 1")]
    fn panics_on_zero_buffer() {
        let _ = progress_channel(0);
    }
}
