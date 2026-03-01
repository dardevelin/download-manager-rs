//! Bandwidth throttle trait.
//!
//! Implement [`BandwidthThrottle`] to control download speed.  The manager
//! calls [`acquire`](BandwidthThrottle::acquire) before each write to obtain
//! a byte budget.  Call [`set_limit`](BandwidthThrottle::set_limit) to change
//! the rate dynamically at runtime.

#[cfg(feature = "alloc")]
use core::future::Future;
#[cfg(feature = "alloc")]
use core::pin::Pin;

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;

/// Controls download speed by gating how many bytes can be transferred
///
/// Implementations may use token-bucket, leaky-bucket, or any other
/// rate-limiting algorithm
///
/// # Examples
///
/// ```ignore
/// use download_manager_core::traits::throttle::BandwidthThrottle;
///
/// struct NoThrottle;
///
/// impl BandwidthThrottle for NoThrottle {
///     fn acquire(&self, bytes: usize) -> std::pin::Pin<Box<dyn std::future::Future<Output = usize> + Send + '_>> {
///         Box::pin(async move { bytes })
///     }
///
///     fn set_limit(&self, _bytes_per_second: u64) {}
/// }
/// ```
#[cfg(feature = "alloc")]
pub trait BandwidthThrottle: Send + Sync {
    /// Request permission to transfer up to `bytes` bytes
    ///
    /// Returns the number of bytes actually permitted, which may be *less*
    /// than requested (a partial grant). The caller must respect the
    /// returned value and only transfer that many bytes before calling
    /// `acquire` again for additional capacity.
    ///
    /// Implementations should await internally until at least one byte of
    /// capacity is available so that callers do not need to busy-loop.
    fn acquire(&self, bytes: usize) -> Pin<Box<dyn Future<Output = usize> + Send + '_>>;

    /// Dynamically update the rate limit
    fn set_limit(&self, bytes_per_second: u64);
}
