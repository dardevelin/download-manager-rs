//! Buffer allocator trait.
//!
//! Implement [`BufferAllocator`] to control how I/O buffers are created and
//! recycled.  Built-in strategies include fixed-size, pooled, and tracking
//! allocators.

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;

/// Allocates and manages buffers used for download I/O
///
/// Custom allocators can implement memory pooling, arena allocation,
/// or other strategies to control memory usage.
///
/// # Examples
///
/// ```
/// use download_manager_core::traits::allocator::BufferAllocator;
///
/// struct SimpleAllocator {
///     max: usize,
/// }
///
/// impl BufferAllocator for SimpleAllocator {
///     fn allocate(&self, size: usize) -> Box<[u8]> {
///         if size <= self.max {
///             vec![0; size].into_boxed_slice()
///         } else {
///             panic!("allocation too large");
///         }
///     }
///
///     fn deallocate(&self, _buf: Box<[u8]>) {}
///
///     fn allocated_bytes(&self) -> usize { 0 }
///
///     fn max_bytes(&self) -> Option<usize> { Some(self.max) }
/// }
/// ```
#[cfg(feature = "alloc")]
pub trait BufferAllocator: Send + Sync {
    /// Allocate a buffer of the requested size
    fn allocate(&self, size: usize) -> Box<[u8]>;

    /// Return a buffer to the allocator (for pool-based implementations)
    fn deallocate(&self, buffer: Box<[u8]>);

    /// Total bytes currently allocated by this allocator
    #[must_use]
    fn allocated_bytes(&self) -> usize;

    /// Maximum bytes this allocator will use, if bounded
    #[must_use]
    fn max_bytes(&self) -> Option<usize>;
}
