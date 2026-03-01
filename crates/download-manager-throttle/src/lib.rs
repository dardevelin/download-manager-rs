//! Bandwidth throttling for download streams
//!
//! This crate provides implementations of the `BandwidthThrottle` trait from
//! `download-manager-core`, allowing callers to limit the throughput of
//! download operations.
//!
//! # Available implementations
//!
//! * [`TokenBucketThrottle`] — a token-bucket rate limiter. Tokens are
//!   refilled continuously based on wall-clock elapsed time and consumed by
//!   each call to [`acquire()`](download_manager_core::traits::throttle::BandwidthThrottle::acquire).
//!   The bucket capacity equals the per-second rate, so at most one second's
//!   worth of tokens can accumulate (no large bursts after idle periods).
//!
//! # Dynamic rate changes
//!
//! All throttle implementations support changing the rate at runtime via
//! [`set_limit()`](download_manager_core::traits::throttle::BandwidthThrottle::set_limit).
//! Setting the limit to `0` pauses acquisition; restoring a non-zero value
//! resumes it immediately.

pub mod token_bucket;

#[doc(inline)]
pub use token_bucket::TokenBucketThrottle;
