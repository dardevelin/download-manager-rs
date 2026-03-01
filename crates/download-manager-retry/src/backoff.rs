//! Retry/backoff strategy executor.

use core::time::Duration;

use download_manager_core::types::policy::RetryPolicy;

/// Executes retry logic based on a [`RetryPolicy`].
#[derive(Debug)]
pub struct RetryExecutor {
    policy: RetryPolicy,
}

impl RetryExecutor {
    /// Create from a `RetryPolicy`.
    pub fn new(policy: RetryPolicy) -> Self {
        Self { policy }
    }

    /// Given the current attempt number (1-based), return the delay before next retry.
    /// Returns `None` if retries are exhausted.
    pub fn delay_for_attempt(&self, attempt: u32) -> Option<Duration> {
        match &self.policy {
            RetryPolicy::None => None,
            RetryPolicy::Fixed { max_attempts, delay } => {
                if attempt < *max_attempts {
                    Some(*delay)
                } else {
                    None
                }
            }
            RetryPolicy::Exponential {
                max_attempts,
                initial_delay,
                multiplier,
            } => {
                if attempt < *max_attempts {
                    Some(exp_delay(*initial_delay, *multiplier, attempt))
                } else {
                    None
                }
            }
            RetryPolicy::ExponentialWithJitter {
                max_attempts,
                initial_delay,
                multiplier,
            } => {
                if attempt < *max_attempts {
                    let base = exp_delay(*initial_delay, *multiplier, attempt);
                    Some(apply_jitter(base, attempt))
                } else {
                    None
                }
            }
            RetryPolicy::Custom(f) => f(attempt),
            _ => None,
        }
    }

    /// Maximum number of total attempts (initial + retries).
    ///
    /// - `Some(1)` for `RetryPolicy::None` — one attempt, zero retries.
    /// - `Some(n)` for fixed/exponential — up to `n` total attempts.
    /// - `None` for custom policies — the policy controls termination.
    pub fn max_attempts(&self) -> Option<u32> {
        match &self.policy {
            RetryPolicy::None => Some(1),
            RetryPolicy::Fixed { max_attempts, .. }
            | RetryPolicy::Exponential { max_attempts, .. }
            | RetryPolicy::ExponentialWithJitter { max_attempts, .. } => Some(*max_attempts),
            RetryPolicy::Custom(_) | _ => None,
        }
    }
}

/// Compute exponential delay: `initial_delay * multiplier^(attempt - 1)`.
fn exp_delay(initial_delay: Duration, multiplier: f64, attempt: u32) -> Duration {
    let factor = multiplier.powi(attempt as i32 - 1);
    initial_delay.mul_f64(factor)
}

/// Apply random ±25% jitter to avoid thundering-herd synchronization.
fn apply_jitter(base: Duration, _attempt: u32) -> Duration {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let jitter_fraction = rng.gen_range(-0.25..=0.25);
    let jittered = base.as_secs_f64() * (1.0 + jitter_fraction);
    Duration::from_secs_f64(jittered.max(0.0))
}
