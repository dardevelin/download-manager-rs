//! Buffer allocator implementations for download-manager-rs.

pub mod fixed;
pub use fixed::FixedAllocator;

#[cfg(feature = "pooled")]
pub mod pooled;
#[cfg(feature = "pooled")]
pub use pooled::PooledAllocator;

#[cfg(feature = "ring")]
pub mod tracking;
#[cfg(feature = "ring")]
pub use tracking::TrackingAllocator;

#[cfg(test)]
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
