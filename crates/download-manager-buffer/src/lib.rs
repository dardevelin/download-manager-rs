//! Buffer allocator implementations for download-manager-rs.
//!
//! # Available Allocators
//!
//! | Feature | Allocator | Description |
//! |---------|-----------|-------------|
//! | `fixed` (default) | [`FixedAllocator`] | Fresh heap allocation per request |
//! | `pooled` | `PooledAllocator` | Reuses returned buffers from a pool |
//! | `tracking` | `TrackingAllocator` | Tracks total bytes with advisory capacity |

#[cfg(feature = "fixed")]
pub mod fixed;
#[cfg(feature = "fixed")]
#[doc(inline)]
pub use fixed::FixedAllocator;

#[cfg(feature = "pooled")]
pub mod pooled;
#[cfg(feature = "pooled")]
#[doc(inline)]
pub use pooled::PooledAllocator;

#[cfg(feature = "tracking")]
pub mod tracking;
#[cfg(feature = "tracking")]
#[doc(inline)]
pub use tracking::TrackingAllocator;

#[cfg(test)]
#[cfg(feature = "fixed")]
mod tests {
    use super::*;
    use download_manager_core::traits::allocator::BufferAllocator;

    #[test]
    fn fixed_allocator_returns_correct_size() {
        let alloc = FixedAllocator::new(4096);
        let buf = alloc.allocate(1024);
        assert_eq!(buf.len(), 1024);
    }

    #[test]
    fn fixed_allocator_uses_chunk_size_when_zero() {
        let alloc = FixedAllocator::new(4096);
        let buf = alloc.allocate(0);
        assert_eq!(buf.len(), 4096);
    }

    #[test]
    fn fixed_allocator_tracks_allocated_bytes() {
        let alloc = FixedAllocator::new(4096);
        assert_eq!(alloc.allocated_bytes(), 0);

        let buf1 = alloc.allocate(1024);
        assert_eq!(alloc.allocated_bytes(), 1024);

        let buf2 = alloc.allocate(2048);
        assert_eq!(alloc.allocated_bytes(), 3072);

        alloc.deallocate(buf1);
        assert_eq!(alloc.allocated_bytes(), 2048);

        alloc.deallocate(buf2);
        assert_eq!(alloc.allocated_bytes(), 0);
    }

    #[test]
    fn fixed_allocator_max_bytes_is_none() {
        let alloc = FixedAllocator::new(4096);
        assert_eq!(alloc.max_bytes(), None);
    }

    #[test]
    fn fixed_allocator_buffer_is_zeroed() {
        let alloc = FixedAllocator::new(4096);
        let buf = alloc.allocate(128);
        assert!(buf.iter().all(|&b| b == 0));
    }
}

#[cfg(test)]
#[cfg(feature = "pooled")]
mod pooled_tests {
    use super::*;
    use download_manager_core::traits::allocator::BufferAllocator;

    #[test]
    fn pooled_allocator_returns_correct_size() {
        let alloc = PooledAllocator::new(4096, 2);
        let buf = alloc.allocate(4096);
        assert_eq!(buf.len(), 4096);
        alloc.deallocate(buf);
    }

    #[test]
    fn pooled_allocator_reuses_buffer_from_pool() {
        let alloc = PooledAllocator::new(4096, 1);
        let buf1 = alloc.allocate(4096);
        let ptr1 = buf1.as_ptr();
        alloc.deallocate(buf1);
        let buf2 = alloc.allocate(4096);
        let ptr2 = buf2.as_ptr();
        assert_eq!(ptr1, ptr2, "allocator should reuse the pooled buffer");
        alloc.deallocate(buf2);
    }

    #[test]
    fn pooled_allocator_allocates_fresh_when_pool_empty() {
        // Pool starts empty; allocate must still succeed.
        let alloc = PooledAllocator::new(4096, 0);
        let buf = alloc.allocate(4096);
        assert_eq!(buf.len(), 4096);
        alloc.deallocate(buf);
    }

    #[test]
    fn pooled_allocator_tracks_allocated_bytes() {
        let alloc = PooledAllocator::new(4096, 2);
        assert_eq!(alloc.allocated_bytes(), 0);

        let buf1 = alloc.allocate(4096);
        assert_eq!(alloc.allocated_bytes(), 4096);

        let buf2 = alloc.allocate(4096);
        assert_eq!(alloc.allocated_bytes(), 8192);

        alloc.deallocate(buf1);
        assert_eq!(alloc.allocated_bytes(), 4096);

        alloc.deallocate(buf2);
        assert_eq!(alloc.allocated_bytes(), 0);
    }

    #[test]
    fn pooled_allocator_max_bytes_is_none() {
        let alloc = PooledAllocator::new(4096, 2);
        assert_eq!(alloc.max_bytes(), None);
    }
}

#[cfg(test)]
#[cfg(feature = "tracking")]
mod tracking_tests {
    use super::*;
    use download_manager_core::traits::allocator::BufferAllocator;

    #[test]
    fn tracking_allocator_max_bytes_returns_configured_capacity() {
        let alloc = TrackingAllocator::new(4096, 65536);
        assert_eq!(alloc.max_bytes(), Some(65536));
    }

    #[test]
    fn tracking_allocator_allocated_bytes_increases_on_allocate() {
        let alloc = TrackingAllocator::new(4096, 65536);
        assert_eq!(alloc.allocated_bytes(), 0);

        let buf = alloc.allocate(1024);
        assert_eq!(alloc.allocated_bytes(), 1024);
        alloc.deallocate(buf);
    }

    #[test]
    fn tracking_allocator_allocated_bytes_decreases_on_deallocate() {
        let alloc = TrackingAllocator::new(4096, 65536);
        let buf1 = alloc.allocate(1024);
        let buf2 = alloc.allocate(2048);
        assert_eq!(alloc.allocated_bytes(), 3072);

        alloc.deallocate(buf1);
        assert_eq!(alloc.allocated_bytes(), 2048);

        alloc.deallocate(buf2);
        assert_eq!(alloc.allocated_bytes(), 0);
    }

    #[test]
    fn tracking_allocator_exceeding_max_capacity_still_succeeds() {
        // max_capacity is advisory; allocations beyond it must not panic or fail.
        let alloc = TrackingAllocator::new(4096, 512);
        let buf = alloc.allocate(1024);
        assert_eq!(buf.len(), 1024);
        // allocated_bytes should reflect reality even past the advisory limit.
        assert_eq!(alloc.allocated_bytes(), 1024);
        alloc.deallocate(buf);
        assert_eq!(alloc.allocated_bytes(), 0);
    }

    #[test]
    fn tracking_allocator_uses_chunk_size_when_zero_requested() {
        let alloc = TrackingAllocator::new(4096, 65536);
        let buf = alloc.allocate(0);
        assert_eq!(buf.len(), 4096);
        assert_eq!(alloc.allocated_bytes(), 4096);
        alloc.deallocate(buf);
        assert_eq!(alloc.allocated_bytes(), 0);
    }
}
