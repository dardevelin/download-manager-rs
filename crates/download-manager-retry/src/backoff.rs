//! Retry/backoff strategy executor

use core::time::Duration;

use download_manager_core::types::policy::RetryPolicy;

/// Executes retry logic based on a [`RetryPolicy`]
#[derive(Debug, Clone)]
pub struct RetryExecutor {
    policy: RetryPolicy,
}

impl RetryExecutor {
    /// Creates a new executor that computes retry delays according to the given policy
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_retry::RetryExecutor;
    /// use download_manager_core::types::policy::RetryPolicy;
    /// use core::time::Duration;
    ///
    /// let executor = RetryExecutor::new(RetryPolicy::Fixed {
    ///     max_attempts: 3,
    ///     delay: Duration::from_secs(1),
    /// });
    /// assert_eq!(executor.delay_for_attempt(1), Some(Duration::from_secs(1)));
    /// assert_eq!(executor.delay_for_attempt(3), None); // exhausted
    /// ```
    #[must_use]
    pub fn new(policy: RetryPolicy) -> Self {
        Self { policy }
    }

    /// Given the current attempt number (1-based), return the delay before next retry
    ///
    /// Returns `None` if retries are exhausted.
    #[must_use]
    pub fn delay_for_attempt(&self, attempt: u32) -> Option<Duration> {
        #[expect(
            clippy::match_same_arms,
            reason = "explicit None arm documents the intentional no-retry behavior"
        )]
        match &self.policy {
            RetryPolicy::None => None,
            RetryPolicy::Fixed {
                max_attempts,
                delay,
            } => (attempt < *max_attempts).then_some(*delay),
            RetryPolicy::Exponential {
                max_attempts,
                initial_delay,
                multiplier,
            } => (attempt < *max_attempts).then(|| exp_delay(*initial_delay, *multiplier, attempt)),
            RetryPolicy::ExponentialWithJitter {
                max_attempts,
                initial_delay,
                multiplier,
            } => (attempt < *max_attempts).then(|| {
                let base = exp_delay(*initial_delay, *multiplier, attempt);
                apply_jitter(base)
            }),
            RetryPolicy::Custom(f) => f(attempt),
            _ => None,
        }
    }

    /// Maximum number of total attempts (initial + retries)
    ///
    /// - `Some(1)` for `RetryPolicy::None` — one attempt, zero retries.
    /// - `Some(n)` for fixed/exponential — up to `n` total attempts.
    /// - `None` for custom policies — the policy controls termination.
    #[must_use]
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

/// Compute exponential delay: `initial_delay * multiplier^(attempt - 1)`
fn exp_delay(initial_delay: Duration, multiplier: f64, attempt: u32) -> Duration {
    #[expect(
        clippy::cast_possible_wrap,
        reason = "retry attempt counts never approach i32::MAX"
    )]
    let factor = multiplier.powi(attempt as i32 - 1);
    // Clamp to prevent panic in Duration::mul_f64 on overflow/NaN/infinity.
    let factor = if factor.is_finite() && factor >= 0.0 {
        factor.min(f64::from(u32::MAX))
    } else {
        1.0
    };
    initial_delay.mul_f64(factor)
}

/// Jitter fraction applied symmetrically around the base delay.
/// ±25 % provides enough randomization to decorrelate retries across
/// concurrent clients without dramatically altering the backoff curve.
const JITTER_FRACTION: f64 = 0.25;

/// Apply random ±25% jitter to avoid thundering-herd synchronization.
fn apply_jitter(base: Duration) -> Duration {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let jitter_fraction = rng.gen_range(-JITTER_FRACTION..=JITTER_FRACTION);
    let jittered = base.as_secs_f64() * (1.0 + jitter_fraction);
    Duration::from_secs_f64(jittered.max(0.0))
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<RetryExecutor>();
};
