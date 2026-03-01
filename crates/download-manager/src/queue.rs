use download_manager_core::traits::scheduler::{DownloadScheduler, QueuedDownload};
use download_manager_core::types::id::DownloadId;
use std::cmp::Ordering as CmpOrdering;
use std::collections::BinaryHeap;
use std::sync::Mutex;

struct QueueState {
    pending: BinaryHeap<PriorityEntry>,
    active_count: usize,
}

/// Priority-based download queue with concurrency control.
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
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        f.debug_struct("DownloadQueue")
            .field("max_concurrent", &self.max_concurrent)
            .field("active_count", &state.active_count)
            .field("pending_count", &state.pending.len())
            .finish()
    }
}

impl DownloadQueue {
    /// Create a new queue with the given concurrency limit.
    ///
    /// # Panics
    ///
    /// Panics if `max_concurrent` is zero.
    pub fn new(max_concurrent: usize) -> Self {
        assert!(max_concurrent > 0, "max_concurrent must be > 0");
        Self {
            state: Mutex::new(QueueState {
                pending: BinaryHeap::new(),
                active_count: 0,
            }),
            max_concurrent,
        }
    }

    /// Add a download to the pending queue.
    pub fn enqueue(&self, download: QueuedDownload) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.pending.push(PriorityEntry { download });
    }

    /// Dequeue the highest-priority entry if the concurrency limit allows.
    pub fn try_dequeue(&self) -> Option<QueuedDownload> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.active_count >= self.max_concurrent {
            return None;
        }
        let entry = state.pending.pop()?;
        state.active_count += 1;
        Some(entry.download)
    }

    /// Mark one active download as completed, freeing a concurrency slot.
    pub fn mark_completed(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        debug_assert!(state.active_count > 0, "mark_completed called more times than active downloads");
        state.active_count = state.active_count.saturating_sub(1);
    }

    /// Return the number of currently active downloads.
    pub fn active_count(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).active_count
    }

    /// Return the number of downloads waiting in the queue.
    pub fn pending_count(&self) -> usize {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).pending.len()
    }

    /// Returns `true` if the active count has reached the concurrency limit.
    pub fn is_full(&self) -> bool {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.active_count >= self.max_concurrent
    }
}

/// Default FIFO-with-priority scheduler.
///
/// Selects the highest-priority pending download, breaking ties by
/// queue order (earlier enqueue time wins).
#[derive(Debug)]
pub struct PriorityScheduler;

impl DownloadScheduler for PriorityScheduler {
    fn next(&self, pending: &[QueuedDownload]) -> Option<DownloadId> {
        pending
            .iter()
            .max_by(|a, b| {
                a.priority
                    .cmp(&b.priority)
                    .then_with(|| b.queued_at_epoch_ms.cmp(&a.queued_at_epoch_ms))
            })
            .map(|d| d.id)
    }

    fn notify_completed(&mut self, _id: DownloadId) {}
}
