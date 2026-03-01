//! Token-bucket bandwidth throttle

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};

use download_manager_core::traits::throttle::BandwidthThrottle;
use tokio::sync::{Mutex, Notify};
use tokio::time::Instant;

/// Minimum number of tokens required before a grant is issued
///
/// Fractional tokens below this threshold accumulate until they
/// reach this value, preventing zero-length grants.
const MIN_GRANT_TOKENS: f64 = 1.0;

struct State {
    tokens: f64,
    last_refill: Instant,
}

/// A token-bucket rate limiter that implements [`BandwidthThrottle`]
///
/// Tokens are refilled continuously based on elapsed time since the last
/// refill. When insufficient tokens are available, `acquire` sleeps until
/// enough tokens have accumulated.
pub struct TokenBucketThrottle {
    capacity: AtomicU64,
    rate: AtomicU64,
    state: Mutex<State>,
    notify: Notify,
}

impl TokenBucketThrottle {
    /// Creates a new throttle that permits `bytes_per_second` bytes per second
    ///
    /// # Rate of zero
    ///
    /// Passing `bytes_per_second = 0` creates a paused throttle. All
    /// `acquire()` calls will block until `set_limit()` is called with
    /// a non-zero rate.
    ///
    /// Both the refill rate and the token capacity are set to `bytes_per_second`,
    /// meaning the bucket can hold at most one second's worth of tokens. There is
    /// no burst allowance beyond that single-second window.
    ///
    /// The bucket starts full, so the first `acquire()` call succeeds
    /// immediately for up to `bytes_per_second` bytes.
    #[must_use]
    pub fn new(bytes_per_second: u64) -> Self {
        Self {
            capacity: AtomicU64::new(bytes_per_second),
            rate: AtomicU64::new(bytes_per_second),
            state: Mutex::new(State {
                tokens: bytes_per_second as f64,
                last_refill: Instant::now(),
            }),
            notify: Notify::new(),
        }
    }

    /// Refills tokens based on elapsed time and current rate
    ///
    /// Tokens are capped at `capacity` so that the bucket cannot accumulate
    /// an unbounded number of tokens when idle.
    fn refill(state: &mut State, rate: u64, capacity: u64) {
        let now = Instant::now();
        let elapsed = now.duration_since(state.last_refill).as_secs_f64();
        // Precision note: `as f64` loses precision for rates above 2^53
        // (~9 PB/s), which is well beyond practical network throughput.
        state.tokens += elapsed * rate as f64;
        if state.tokens > capacity as f64 {
            state.tokens = capacity as f64;
        }
        state.last_refill = now;
    }
}

impl fmt::Debug for TokenBucketThrottle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenBucketThrottle")
            .field("rate", &self.rate.load(Ordering::Relaxed))
            .field("capacity", &self.capacity.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

impl BandwidthThrottle for TokenBucketThrottle {
    fn acquire(&self, bytes: usize) -> Pin<Box<dyn Future<Output = usize> + Send + '_>> {
        Box::pin(async move {
            loop {
                let rate = self.rate.load(Ordering::Relaxed);

                // rate == 0 means "paused" — wait until set_limit() wakes us.
                if rate == 0 {
                    self.notify.notified().await;
                    continue;
                }

                // Clamp request to capacity so we never wait forever.
                let capacity = self.capacity.load(Ordering::Acquire);
                // Ensure at least 1 byte is requested to prevent zero-length grants.
                let requested = (bytes as u64).min(capacity).max(1) as f64;

                {
                    let mut state = self.state.lock().await;
                    Self::refill(&mut state, rate, capacity);

                    // Require at least one full token before granting; partial tokens are accumulated until they reach this threshold.
                    if state.tokens >= MIN_GRANT_TOKENS {
                        let permitted = state.tokens.min(requested);
                        state.tokens -= permitted;
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "permitted is clamped to capacity which fits in usize"
                        )]
                        return permitted as usize;
                    }
                }
                // Not enough tokens – sleep until at least one token is available.
                // Time in seconds to accumulate one token at the current rate.
                let wait = MIN_GRANT_TOKENS / rate as f64;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(wait)).await;
            }
        })
    }

    /// Sets a new throughput limit
    ///
    /// This updates both the refill rate and the token capacity to
    /// `bytes_per_second`, so the bucket continues to hold at most one
    /// second's worth of tokens. Setting the limit to `0` effectively
    /// pauses all acquisition until a non-zero limit is restored.
    fn set_limit(&self, bytes_per_second: u64) {
        self.rate.store(bytes_per_second, Ordering::Release);
        self.capacity.store(bytes_per_second, Ordering::Release);
        self.notify.notify_waiters();
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TokenBucketThrottle>();
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    #[tokio::test]
    async fn acquire_returns_immediately_when_bucket_full() {
        let throttle = TokenBucketThrottle::new(1000);
        let granted = throttle.acquire(500).await;
        assert_eq!(granted, 500);
    }

    #[tokio::test]
    async fn acquire_clamps_to_capacity() {
        let throttle = TokenBucketThrottle::new(100);
        let granted = throttle.acquire(500).await;
        assert!(granted <= 100);
    }

    #[tokio::test]
    async fn acquire_minimum_one_byte() {
        let throttle = TokenBucketThrottle::new(1000);
        let granted = throttle.acquire(0).await;
        assert!(granted >= 1);
    }

    #[tokio::test]
    async fn set_limit_changes_rate() {
        use download_manager_core::traits::throttle::BandwidthThrottle;
        let throttle = TokenBucketThrottle::new(100);
        let _ = throttle.acquire(100).await;
        throttle.set_limit(200);
        tokio::time::sleep(Duration::from_millis(50)).await;
        let granted = throttle.acquire(50).await;
        assert!(granted > 0);
    }

    #[tokio::test]
    async fn set_limit_unblocks_paused_throttle() {
        use download_manager_core::traits::throttle::BandwidthThrottle;
        let throttle = Arc::new(TokenBucketThrottle::new(0));
        let throttle_clone = Arc::clone(&throttle);
        let handle = tokio::spawn(async move { throttle_clone.acquire(10).await });
        tokio::time::sleep(Duration::from_millis(50)).await;
        throttle.set_limit(1000);
        let granted = tokio::time::timeout(Duration::from_secs(2), handle)
            .await
            .expect("should not timeout")
            .expect("task should not panic");
        assert!(granted > 0);
    }

    #[test]
    fn debug_impl_works() {
        let throttle = TokenBucketThrottle::new(1000);
        let debug = format!("{throttle:?}");
        assert!(debug.contains("TokenBucketThrottle"));
    }
}
