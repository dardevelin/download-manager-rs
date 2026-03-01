//! Retry and backoff strategies for failed downloads

pub mod backoff;

#[doc(inline)]
pub use backoff::RetryExecutor;

#[cfg(test)]
mod tests {
    use super::*;
    use download_manager_core::types::policy::RetryPolicy;
    use std::time::Duration;

    #[test]
    fn none_policy_always_returns_none() {
        let executor = RetryExecutor::new(RetryPolicy::None);
        assert_eq!(executor.delay_for_attempt(1), None);
        assert_eq!(executor.delay_for_attempt(2), None);
        assert_eq!(executor.max_attempts(), Some(1));
    }

    #[test]
    fn fixed_policy_returns_constant_delay() {
        let delay = Duration::from_secs(1);
        let executor = RetryExecutor::new(RetryPolicy::Fixed {
            max_attempts: 3,
            delay,
        });
        assert_eq!(executor.delay_for_attempt(1), Some(delay));
        assert_eq!(executor.delay_for_attempt(2), Some(delay));
        // Attempt 3 == max_attempts, so no more retries
        assert_eq!(executor.delay_for_attempt(3), None);
    }

    #[test]
    fn exponential_delays_increase() {
        let executor = RetryExecutor::new(RetryPolicy::Exponential {
            max_attempts: 5,
            initial_delay: Duration::from_secs(1),
            multiplier: 2.0,
        });
        let d1 = executor.delay_for_attempt(1).unwrap();
        let d2 = executor.delay_for_attempt(2).unwrap();
        let d3 = executor.delay_for_attempt(3).unwrap();
        // Each delay should be double the previous
        assert_eq!(d1, Duration::from_secs(1));
        assert_eq!(d2, Duration::from_secs(2));
        assert_eq!(d3, Duration::from_secs(4));
        // Exhausted at max_attempts
        assert_eq!(executor.delay_for_attempt(5), None);
    }

    #[test]
    fn exponential_max_attempts() {
        let executor = RetryExecutor::new(RetryPolicy::Exponential {
            max_attempts: 3,
            initial_delay: Duration::from_millis(100),
            multiplier: 2.0,
        });
        assert_eq!(executor.max_attempts(), Some(3));
    }

    #[test]
    fn exponential_with_jitter_returns_some_delay() {
        let executor = RetryExecutor::new(RetryPolicy::ExponentialWithJitter {
            max_attempts: 3,
            initial_delay: Duration::from_secs(1),
            multiplier: 2.0,
        });
        let d = executor.delay_for_attempt(1);
        assert!(d.is_some());
        // Jittered delay should be roughly near 1 second (±25%)
        let millis = d.unwrap().as_millis();
        assert!((750..=1250).contains(&millis));
    }

    #[test]
    fn custom_policy() {
        let executor = RetryExecutor::new(RetryPolicy::Custom(std::sync::Arc::new(|attempt| {
            (attempt < 2).then(|| Duration::from_millis(100))
        })));
        assert_eq!(
            executor.delay_for_attempt(1),
            Some(Duration::from_millis(100))
        );
        assert_eq!(executor.delay_for_attempt(2), None);
    }

    #[test]
    fn fixed_max_attempts_zero_never_retries() {
        let exec = RetryExecutor::new(RetryPolicy::Fixed {
            max_attempts: 0,
            delay: Duration::from_secs(1),
        });
        assert_eq!(exec.delay_for_attempt(0), None);
    }

    #[test]
    fn max_attempts_one_allows_initial_but_no_retry() {
        let exec = RetryExecutor::new(RetryPolicy::Fixed {
            max_attempts: 1,
            delay: Duration::from_secs(1),
        });
        assert_eq!(exec.delay_for_attempt(1), None);
        assert_eq!(exec.max_attempts(), Some(1));
    }

    #[test]
    fn exponential_with_nan_multiplier() {
        let exec = RetryExecutor::new(RetryPolicy::Exponential {
            max_attempts: 3,
            initial_delay: Duration::from_secs(1),
            multiplier: f64::NAN,
        });
        let delay = exec.delay_for_attempt(1);
        assert!(delay.is_some());
    }

    #[test]
    fn exponential_with_infinity_multiplier() {
        let exec = RetryExecutor::new(RetryPolicy::Exponential {
            max_attempts: 3,
            initial_delay: Duration::from_millis(1),
            multiplier: f64::INFINITY,
        });
        let delay = exec.delay_for_attempt(1);
        assert!(delay.is_some());
    }
}
