//! Pooled buffer allocator that reuses returned buffers

use download_manager_core::traits::allocator::BufferAllocator;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Pre-allocates a pool of buffers. `allocate()` takes from the pool (or
/// allocates fresh if the pool is empty), `deallocate()` returns to the pool
///
/// # Examples
///
/// ```
/// use download_manager_buffer::PooledAllocator;
/// use download_manager_core::traits::allocator::BufferAllocator;
///
/// let alloc = PooledAllocator::new(4096, 4);
/// let buf = alloc.allocate(4096);
/// assert_eq!(buf.len(), 4096);
/// alloc.deallocate(buf);
/// ```
#[derive(Debug)]
pub struct PooledAllocator {
    chunk_size: usize,
    pool: Mutex<Vec<Box<[u8]>>>,
    allocated: AtomicUsize,
}

impl PooledAllocator {
    /// Create a new `PooledAllocator` pre-filled with `initial_count` buffers
    /// of `chunk_size` bytes each
    #[must_use]
    pub fn new(chunk_size: usize, initial_count: usize) -> Self {
        let pool: Vec<Box<[u8]>> = (0..initial_count)
            .map(|_| vec![0u8; chunk_size].into_boxed_slice())
            .collect();
        Self {
            chunk_size,
            pool: Mutex::new(pool),
            allocated: AtomicUsize::new(0),
        }
    }
}

impl BufferAllocator for PooledAllocator {
    fn allocate(&self, size: usize) -> Box<[u8]> {
        let len = if size > 0 { size } else { self.chunk_size };
        let mut pool = self.pool.lock().unwrap_or_else(|e| e.into_inner());
        let buf = pool
            .iter()
            .position(|b| b.len() == len)
            .map(|i| pool.swap_remove(i))
            .unwrap_or_else(|| vec![0u8; len].into_boxed_slice());
        self.allocated.fetch_add(buf.len(), Ordering::Relaxed);
        buf
    }

    fn deallocate(&self, buffer: Box<[u8]>) {
        self.allocated.fetch_sub(buffer.len(), Ordering::Relaxed);
        let mut pool = self.pool.lock().unwrap_or_else(|e| e.into_inner());
        pool.push(buffer);
    }

    fn allocated_bytes(&self) -> usize {
        self.allocated.load(Ordering::Relaxed)
    }

    /// Returns `None` because the pool can grow beyond the initial allocation
    ///
    /// The initial pool is a pre-allocation optimization, not a hard capacity limit.
    /// Allocations that exceed the pool will create new buffers on the heap.
    fn max_bytes(&self) -> Option<usize> {
        None
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<PooledAllocator>();
};
