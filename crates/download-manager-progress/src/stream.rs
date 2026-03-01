//! Stream-based progress reporter.

use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures_core::Stream;
use tokio::sync::mpsc;

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::ProgressEvent;

/// Reports progress by sending events into an MPSC channel that can be
/// consumed as an async `Stream`.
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
    /// Creates a reporter and the corresponding [`ProgressStream`].
    pub fn new(buffer: usize) -> (Self, ProgressStream) {
        let (tx, rx) = mpsc::channel(buffer);
        (Self { sender: tx }, ProgressStream { receiver: rx })
    }
}

impl ProgressObserver for StreamReporter {
    fn on_event(&self, event: &ProgressEvent) {
        let _ = self.sender.try_send(event.clone());
    }
}

/// An async `Stream` of `ProgressEvent` items.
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
