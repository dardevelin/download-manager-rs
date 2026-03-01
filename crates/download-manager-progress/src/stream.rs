//! Stream-based progress reporter

use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures_core::Stream;
use tokio::sync::mpsc;

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::ProgressEvent;

/// Reports progress by sending events into an MPSC channel that can be
/// consumed as an async `Stream`.
#[derive(Clone)]
pub struct StreamReporter {
    sender: mpsc::Sender<ProgressEvent>,
}

impl fmt::Debug for StreamReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamReporter")
            .field("capacity", &self.sender.capacity())
            .finish()
    }
}

impl StreamReporter {
    /// Creates a new stream-based progress reporter with the given channel capacity
    ///
    /// The `buffer` parameter sets the maximum number of [`ProgressEvent`] items
    /// that can be buffered before the reporter drops events via `try_send`.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is zero (tokio channels require a capacity of at least 1).
    #[must_use]
    pub fn new(buffer: usize) -> (Self, ProgressStream) {
        assert!(buffer > 0, "stream reporter buffer must be at least 1");
        let (tx, rx) = mpsc::channel(buffer);
        (Self { sender: tx }, ProgressStream { receiver: rx })
    }
}

impl ProgressObserver for StreamReporter {
    fn on_event(&self, event: &ProgressEvent) {
        let _ = self.sender.try_send(event.clone());
    }
}

/// An async `Stream` of `ProgressEvent` items
pub struct ProgressStream {
    receiver: mpsc::Receiver<ProgressEvent>,
}

impl fmt::Debug for ProgressStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProgressStream").finish_non_exhaustive()
    }
}

impl Stream for ProgressStream {
    type Item = ProgressEvent;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.receiver.poll_recv(cx)
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<StreamReporter>();
    assert_send_sync::<ProgressStream>();
};

#[cfg(test)]
mod tests {
    use download_manager_core::traits::progress::ProgressObserver;
    use download_manager_core::types::id::DownloadId;
    use download_manager_core::types::progress::ProgressEvent;
    use tokio_stream::StreamExt;

    use super::StreamReporter;

    #[test]
    #[should_panic(expected = "stream reporter buffer must be at least 1")]
    fn panics_on_zero_buffer() {
        let _ = StreamReporter::new(0);
    }

    #[tokio::test]
    async fn events_are_sent_through_stream() {
        let (reporter, mut stream) = StreamReporter::new(8);

        let event = ProgressEvent::Started {
            id: DownloadId::from_raw(1),
            total_bytes: Some(1024),
        };

        reporter.on_event(&event);
        drop(reporter);

        let received = stream.next().await.expect("should receive event");
        assert_eq!(received, event);

        // After the sender is dropped and no more items, the stream ends.
        assert!(stream.next().await.is_none());
    }
}
