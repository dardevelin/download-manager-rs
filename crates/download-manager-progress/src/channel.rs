//! Channel-based progress reporter.

use std::fmt;

use tokio::sync::mpsc;

use download_manager_core::traits::progress::ProgressObserver;
use download_manager_core::types::progress::ProgressEvent;

/// Reports progress by sending events through an MPSC channel.
///
/// Uses `try_send` so the caller is never blocked; events are dropped
/// silently if the consumer falls behind.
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
    /// Creates a new channel reporter that sends events through the given sender.
    pub fn new(sender: mpsc::Sender<ProgressEvent>) -> Self {
        Self { sender }
    }
}

impl ProgressObserver for ChannelReporter {
    fn on_event(&self, event: &ProgressEvent) {
        let _ = self.sender.try_send(event.clone());
    }
}

/// Creates a paired `ChannelReporter` and receiver.
pub fn progress_channel(buffer: usize) -> (ChannelReporter, mpsc::Receiver<ProgressEvent>) {
    let (tx, rx) = mpsc::channel(buffer);
    (ChannelReporter::new(tx), rx)
}
