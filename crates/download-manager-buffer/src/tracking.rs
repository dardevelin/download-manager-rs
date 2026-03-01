//! Capacity-tracking buffer allocator

use download_manager_core::traits::allocator::BufferAllocator;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A capacity-tracking buffer allocator
///
/// Tracks the total number of allocated bytes via an atomic counter.
/// The `max_capacity` is advisory — allocations that would exceed it
/// still succeed, but callers can check [`allocated_bytes`](Self::allocated_bytes)
/// to monitor memory pressure.
///
/// # Examples
///
/// ```
/// use download_manager_buffer::TrackingAllocator;
/// use download_manager_core::traits::allocator::BufferAllocator;
///
/// let alloc = TrackingAllocator::new(4096, 65536);
/// let buf = alloc.allocate(1024);
/// assert_eq!(buf.len(), 1024);
/// assert_eq!(alloc.allocated_bytes(), 1024);
/// alloc.deallocate(buf);
/// assert_eq!(alloc.allocated_bytes(), 0);
/// ```
#[derive(Debug)]
pub struct TrackingAllocator {
    chunk_size: usize,
    max_capacity: usize,
    allocated: AtomicUsize,
}

impl TrackingAllocator {
    /// Create a new `TrackingAllocator` with the given chunk size and maximum
    /// total byte capacity
    #[must_use]
    pub fn new(chunk_size: usize, max_capacity: usize) -> Self {
        Self {
            chunk_size,
            max_capacity,
            allocated: AtomicUsize::new(0),
        }
    }
}

impl BufferAllocator for TrackingAllocator {
    fn allocate(&self, size: usize) -> Box<[u8]> {
        let len = if size > 0 { size } else { self.chunk_size };
        // Always track the allocation so deallocate() remains symmetric.
        self.allocated.fetch_add(len, Ordering::Relaxed);
        vec![0u8; len].into_boxed_slice()
    }

    fn deallocate(&self, buffer: Box<[u8]>) {
        let len = buffer.len();
        drop(buffer);
        self.allocated.fetch_sub(len, Ordering::Relaxed);
    }

    fn allocated_bytes(&self) -> usize {
        self.allocated.load(Ordering::Relaxed)
    }

    fn max_bytes(&self) -> Option<usize> {
        Some(self.max_capacity)
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TrackingAllocator>();
};
