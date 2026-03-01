use download_manager::{DownloadQueue, Priority};
use download_manager_core::traits::scheduler::QueuedDownload;
use download_manager_core::types::id::DownloadId;

fn make_download(id: u64, priority: Priority, epoch_ms: u64) -> QueuedDownload {
    QueuedDownload {
        id: DownloadId::from_raw(id),
        priority,
        queued_at_epoch_ms: epoch_ms,
    }
}

#[test]
fn empty_queue_returns_none() {
    let queue = DownloadQueue::new(4);
    assert_eq!(queue.try_dequeue().map(|d| d.id), None);
    assert_eq!(queue.active_count(), 0);
    assert_eq!(queue.pending_count(), 0);
}

#[test]
fn enqueue_and_dequeue_single() {
    let queue = DownloadQueue::new(4);
    queue.enqueue(make_download(1, Priority::Normal, 1000));
    assert_eq!(queue.pending_count(), 1);

    let d = queue.try_dequeue().unwrap();
    assert_eq!(d.id, DownloadId::from_raw(1));
    assert_eq!(queue.active_count(), 1);
    assert_eq!(queue.pending_count(), 0);
}

#[test]
fn dequeue_respects_priority_order() {
    let queue = DownloadQueue::new(4);
    queue.enqueue(make_download(1, Priority::Low, 1000));
    queue.enqueue(make_download(2, Priority::High, 1001));
    queue.enqueue(make_download(3, Priority::Normal, 1002));

    // High priority first
    let d1 = queue.try_dequeue().unwrap();
    assert_eq!(d1.id, DownloadId::from_raw(2));

    // Then Normal
    let d2 = queue.try_dequeue().unwrap();
    assert_eq!(d2.id, DownloadId::from_raw(3));

    // Then Low
    let d3 = queue.try_dequeue().unwrap();
    assert_eq!(d3.id, DownloadId::from_raw(1));
}

#[test]
fn same_priority_fifo_by_epoch() {
    let queue = DownloadQueue::new(4);
    queue.enqueue(make_download(1, Priority::Normal, 1000));
    queue.enqueue(make_download(2, Priority::Normal, 999)); // earlier
    queue.enqueue(make_download(3, Priority::Normal, 1001));

    // Earlier epoch first
    let d1 = queue.try_dequeue().unwrap();
    assert_eq!(d1.id, DownloadId::from_raw(2));

    let d2 = queue.try_dequeue().unwrap();
    assert_eq!(d2.id, DownloadId::from_raw(1));

    let d3 = queue.try_dequeue().unwrap();
    assert_eq!(d3.id, DownloadId::from_raw(3));
}

#[test]
fn concurrency_limit_blocks_dequeue() {
    let queue = DownloadQueue::new(2);
    queue.enqueue(make_download(1, Priority::Normal, 1000));
    queue.enqueue(make_download(2, Priority::Normal, 1001));
    queue.enqueue(make_download(3, Priority::Normal, 1002));

    let _d1 = queue.try_dequeue().unwrap();
    let _d2 = queue.try_dequeue().unwrap();
    assert_eq!(queue.active_count(), 2);
    assert!(queue.is_full());

    // Third dequeue should return None (at limit)
    assert!(queue.try_dequeue().is_none());
    assert_eq!(queue.pending_count(), 1);
}

#[test]
fn mark_completed_frees_slot() {
    let queue = DownloadQueue::new(1);
    queue.enqueue(make_download(1, Priority::Normal, 1000));
    queue.enqueue(make_download(2, Priority::Normal, 1001));

    let _d1 = queue.try_dequeue().unwrap();
    assert!(queue.is_full());

    queue.mark_completed();
    assert!(!queue.is_full());
    assert_eq!(queue.active_count(), 0);

    let d2 = queue.try_dequeue().unwrap();
    assert_eq!(d2.id, DownloadId::from_raw(2));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "mark_completed called more times than active downloads")]
fn mark_completed_panics_on_underflow() {
    let queue = DownloadQueue::new(4);
    // Marking completed with 0 active should panic in debug mode
    queue.mark_completed();
}
