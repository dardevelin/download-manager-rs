//! Priority-based download queue with concurrency control

use download_manager_core::traits::scheduler::{DownloadScheduler, QueuedDownload};
use download_manager_core::types::id::DownloadId;
use std::cmp::Ordering as CmpOrdering;
use std::collections::BinaryHeap;
use std::sync::Mutex;

struct QueueState {
    pending: BinaryHeap<PriorityEntry>,
    active_count: usize,
}

/// Priority-based download queue with concurrency control
///
/// Downloads are ordered by [`Priority`](download_manager_core::types::priority::Priority)
/// (highest first) with FIFO tie-breaking within the same level.
pub struct DownloadQueue {
    state: Mutex<QueueState>,
    max_concurrent: usize,
}

struct PriorityEntry {
    download: QueuedDownload,
}

// Higher priority first; ties broken by earlier queued_at (lower epoch = earlier).
impl Eq for PriorityEntry {}

impl PartialEq for PriorityEntry {
    fn eq(&self, other: &Self) -> bool {
        self.download.id == other.download.id
    }
}

impl Ord for PriorityEntry {
    fn cmp(&self, other: &Self) -> CmpOrdering {
        self.download
            .priority
            .cmp(&other.download.priority)
            .then_with(|| {
                // Earlier queued_at should come first (reverse order for a max-heap).
                other
                    .download
                    .queued_at_epoch_ms
                    .cmp(&self.download.queued_at_epoch_ms)
            })
    }
}

impl PartialOrd for PriorityEntry {
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Debug for DownloadQueue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f.debug_struct("DownloadQueue")
            .field("max_concurrent", &self.max_concurrent)
            .field("active_count", &state.active_count)
            .field("pending_count", &state.pending.len())
            .finish_non_exhaustive()
    }
}

impl DownloadQueue {
    /// Create a new queue with the given concurrency limit
    ///
    /// # Panics
    ///
    /// Panics if `max_concurrent` is zero.
    #[must_use]
    pub(crate) fn new(max_concurrent: usize) -> Self {
        assert!(max_concurrent > 0, "max_concurrent must be > 0");
        Self {
            state: Mutex::new(QueueState {
                pending: BinaryHeap::new(),
                active_count: 0,
            }),
            max_concurrent,
        }
    }

    /// Add a download to the pending queue
    pub fn enqueue(&self, download: QueuedDownload) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.pending.push(PriorityEntry { download });
    }

    /// Dequeue the highest-priority entry if the concurrency limit allows
    #[must_use]
    pub fn try_dequeue(&self) -> Option<QueuedDownload> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.active_count >= self.max_concurrent {
            return None;
        }
        let entry = state.pending.pop()?;
        state.active_count += 1;
        Some(entry.download)
    }

    /// Mark one active download as completed, freeing a concurrency slot
    pub fn mark_completed(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        debug_assert!(
            state.active_count > 0,
            "mark_completed called more times than active downloads"
        );
        state.active_count = state.active_count.saturating_sub(1);
    }

    /// Return the number of currently active downloads
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .active_count
    }

    /// Return the number of downloads waiting in the queue
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .pending
            .len()
    }

    /// Returns `true` if the active count has reached the concurrency limit
    #[must_use]
    pub fn is_full(&self) -> bool {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.active_count >= self.max_concurrent
    }
}

/// Default FIFO-with-priority scheduler
///
/// Selects the highest-priority pending download, breaking ties by
/// queue order (earlier enqueue time wins).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PriorityScheduler;

impl PriorityScheduler {
    /// Select the highest-priority pending download
    ///
    /// Breaks ties by queue order (earlier enqueue time wins).
    #[must_use]
    pub fn next(&self, pending: &[QueuedDownload]) -> Option<DownloadId> {
        pending
            .iter()
            .max_by(|a, b| {
                a.priority
                    .cmp(&b.priority)
                    .then_with(|| b.queued_at_epoch_ms.cmp(&a.queued_at_epoch_ms))
            })
            .map(|d| d.id)
    }

    /// Notify the scheduler that a download has completed
    pub fn notify_completed(&mut self, _id: DownloadId) {}
}

impl DownloadScheduler for PriorityScheduler {
    fn next(&self, pending: &[QueuedDownload]) -> Option<DownloadId> {
        self.next(pending)
    }

    fn notify_completed(&mut self, id: DownloadId) {
        self.notify_completed(id);
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadQueue>();
    assert_send_sync::<PriorityScheduler>();
};

#[cfg(test)]
mod tests {
    use super::*;
    use download_manager_core::types::priority::Priority;

    fn make_download(id: u64, priority: Priority, epoch_ms: u64) -> QueuedDownload {
        QueuedDownload::new(DownloadId::from_raw(id), priority, epoch_ms)
    }

    #[test]
    fn enqueue_and_dequeue_respects_priority() {
        let queue = DownloadQueue::new(4);
        queue.enqueue(make_download(1, Priority::Low, 100));
        queue.enqueue(make_download(2, Priority::High, 200));
        queue.enqueue(make_download(3, Priority::Normal, 300));

        let first = queue.try_dequeue().expect("should dequeue");
        assert_eq!(
            first.id,
            DownloadId::from_raw(2),
            "High priority dequeued first"
        );

        let second = queue.try_dequeue().expect("should dequeue");
        assert_eq!(
            second.id,
            DownloadId::from_raw(3),
            "Normal priority dequeued second"
        );

        let third = queue.try_dequeue().expect("should dequeue");
        assert_eq!(
            third.id,
            DownloadId::from_raw(1),
            "Low priority dequeued third"
        );
    }

    #[test]
    fn concurrency_limit_respected() {
        let queue = DownloadQueue::new(2);
        queue.enqueue(make_download(1, Priority::Normal, 100));
        queue.enqueue(make_download(2, Priority::Normal, 200));
        queue.enqueue(make_download(3, Priority::Normal, 300));

        assert!(queue.try_dequeue().is_some());
        assert!(queue.try_dequeue().is_some());
        // Limit of 2 reached; third dequeue must return None
        assert!(queue.try_dequeue().is_none());
        assert!(queue.is_full());
    }

    #[test]
    fn mark_completed_frees_slot() {
        let queue = DownloadQueue::new(1);
        queue.enqueue(make_download(1, Priority::Normal, 100));
        queue.enqueue(make_download(2, Priority::Normal, 200));

        assert!(queue.try_dequeue().is_some());
        // Slot exhausted
        assert!(queue.try_dequeue().is_none());

        queue.mark_completed();
        // Slot freed; second item can now dequeue
        assert!(queue.try_dequeue().is_some());
    }

    #[test]
    fn fifo_within_same_priority() {
        let queue = DownloadQueue::new(4);
        queue.enqueue(make_download(10, Priority::Normal, 100));
        queue.enqueue(make_download(20, Priority::Normal, 200));
        queue.enqueue(make_download(30, Priority::Normal, 300));

        let first = queue.try_dequeue().expect("should dequeue");
        assert_eq!(
            first.id,
            DownloadId::from_raw(10),
            "Earlier enqueue time wins"
        );

        let second = queue.try_dequeue().expect("should dequeue");
        assert_eq!(second.id, DownloadId::from_raw(20));

        let third = queue.try_dequeue().expect("should dequeue");
        assert_eq!(third.id, DownloadId::from_raw(30));
    }

    #[test]
    #[should_panic(expected = "max_concurrent must be > 0")]
    fn zero_concurrency_panics() {
        let _ = DownloadQueue::new(0);
    }
}
