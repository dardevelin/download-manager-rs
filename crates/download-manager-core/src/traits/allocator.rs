//! Buffer allocator trait.
//!
//! Implement [`BufferAllocator`] to control how I/O buffers are created and
//! recycled.  Built-in strategies include fixed-size, pooled, and tracking
//! allocators.

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;

/// Allocates and manages buffers used for download I/O.
///
/// Custom allocators can implement memory pooling, arena allocation,
/// or other strategies to control memory usage.
#[cfg(feature = "alloc")]
pub trait BufferAllocator: Send + Sync {
    /// Allocate a buffer of the requested size.
    fn allocate(&self, size: usize) -> Box<[u8]>;

    /// Return a buffer to the allocator (for pool-based implementations).
    fn deallocate(&self, buffer: Box<[u8]>);

    /// Total bytes currently allocated by this allocator.
    fn allocated_bytes(&self) -> usize;

    /// Maximum bytes this allocator will use, if bounded.
    fn max_bytes(&self) -> Option<usize>;
}
