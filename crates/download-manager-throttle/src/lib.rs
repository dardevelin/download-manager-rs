//! Bandwidth throttling for download streams.

pub mod token_bucket;

pub use token_bucket::TokenBucketThrottle;
