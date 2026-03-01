//! Token-bucket bandwidth throttle.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};

use download_manager_core::traits::throttle::BandwidthThrottle;
use tokio::sync::Mutex;
use tokio::time::Instant;

struct State {
    tokens: f64,
    last_refill: Instant,
}

/// A token-bucket rate limiter that implements [`BandwidthThrottle`].
///
/// Tokens are refilled continuously based on elapsed time since the last
/// refill. When insufficient tokens are available, `acquire` sleeps until
/// enough tokens have accumulated.
pub struct TokenBucketThrottle {
    capacity: AtomicU64,
    rate: AtomicU64,
    state: Mutex<State>,
}

impl TokenBucketThrottle {
    /// Create a new throttle that permits `bytes_per_second` bytes per second.
    pub fn new(bytes_per_second: u64) -> Self {
        Self {
            capacity: AtomicU64::new(bytes_per_second),
            rate: AtomicU64::new(bytes_per_second),
            state: Mutex::new(State {
                tokens: bytes_per_second as f64,
                last_refill: Instant::now(),
            }),
        }
    }

    /// Refill tokens based on elapsed time and current rate.
    fn refill(state: &mut State, rate: u64) {
        let now = Instant::now();
        let elapsed = now.duration_since(state.last_refill).as_secs_f64();
        state.tokens += elapsed * rate as f64;
        if state.tokens > rate as f64 {
            state.tokens = rate as f64;
        }
        state.last_refill = now;
    }
}

impl fmt::Debug for TokenBucketThrottle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenBucketThrottle")
            .field("rate", &self.rate.load(Ordering::Relaxed))
            .field("capacity", &self.capacity.load(Ordering::Relaxed))
            .finish()
    }
}

impl BandwidthThrottle for TokenBucketThrottle {
    fn acquire(
        &self,
        bytes: usize,
    ) -> Pin<Box<dyn Future<Output = usize> + Send + '_>> {
        Box::pin(async move {
            let rate = self.rate.load(Ordering::Relaxed);

            // rate == 0 means "paused" — no bytes are permitted.
            if rate == 0 {
                return 0;
            }

            // Clamp request to capacity so we never wait forever.
            let capacity = self.capacity.load(Ordering::Acquire);
            let requested = (bytes as u64).min(capacity).max(1) as f64;

            loop {
                {
                    let mut state = self.state.lock().await;
                    Self::refill(&mut state, rate);

                    if state.tokens >= 1.0 {
                        let permitted = state.tokens.min(requested);
                        state.tokens -= permitted;
                        return permitted as usize;
                    }
                }
                // Not enough tokens – sleep until at least one token is available.
                let wait = 1.0 / rate as f64;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(wait)).await;
            }
        })
    }

    fn set_limit(&self, bytes_per_second: u64) {
        self.rate.store(bytes_per_second, Ordering::Release);
        self.capacity.store(bytes_per_second, Ordering::Release);
    }
}
