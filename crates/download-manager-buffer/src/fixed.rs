//! Fixed-size buffer allocator that creates a fresh allocation each time

use download_manager_core::traits::allocator::BufferAllocator;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Allocates a fresh `Box<[u8]>` of a given chunk size on every call
///
/// # Examples
///
/// ```
/// use download_manager_buffer::FixedAllocator;
/// use download_manager_core::traits::allocator::BufferAllocator;
///
/// let alloc = FixedAllocator::new(4096);
/// let buf = alloc.allocate(1024);
/// assert_eq!(buf.len(), 1024);
/// alloc.deallocate(buf);
/// ```
#[derive(Debug)]
pub struct FixedAllocator {
    chunk_size: usize,
    allocated: AtomicUsize,
}

impl FixedAllocator {
    /// Create a new `FixedAllocator` with the given chunk size
    #[must_use]
    pub fn new(chunk_size: usize) -> Self {
        Self {
            chunk_size,
            allocated: AtomicUsize::new(0),
        }
    }
}

impl BufferAllocator for FixedAllocator {
    fn allocate(&self, size: usize) -> Box<[u8]> {
        let len = if size > 0 { size } else { self.chunk_size };
        self.allocated.fetch_add(len, Ordering::Relaxed);
        vec![0u8; len].into_boxed_slice()
    }

    fn deallocate(&self, buffer: Box<[u8]>) {
        self.allocated.fetch_sub(buffer.len(), Ordering::Relaxed);
        drop(buffer);
    }

    fn allocated_bytes(&self) -> usize {
        self.allocated.load(Ordering::Relaxed)
    }

    fn max_bytes(&self) -> Option<usize> {
        None
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<FixedAllocator>();
};
