//! Policy enums for configuring download behavior.

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;

use core::time::Duration;

use crate::traits::allocator::BufferAllocator;
use crate::traits::conflict::ConflictResolver;

/// What to do when the output target already exists.
///
/// **Note:** This type intentionally does not implement `Clone` because
/// the `Custom` variant contains a trait object (`Box<dyn ConflictResolver>`)
/// which cannot be cloned generically.
#[non_exhaustive]
#[cfg(feature = "alloc")]
pub enum ConflictPolicy {
    /// Silently skip the download.
    Skip,
    /// Replace the existing file.
    Overwrite,
    /// Auto-rename (e.g., `file(1).txt`).
    Rename,
    /// Resume from the existing partial download.
    Resume,
    /// Return an error.
    Error,
    /// Use a custom [`ConflictResolver`] implementation.
    Custom(Box<dyn ConflictResolver>),
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for ConflictPolicy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Skip => write!(f, "Skip"),
            Self::Overwrite => write!(f, "Overwrite"),
            Self::Rename => write!(f, "Rename"),
            Self::Resume => write!(f, "Resume"),
            Self::Error => write!(f, "Error"),
            Self::Custom(_) => write!(f, "Custom(...)"),
        }
    }
}

#[cfg(feature = "alloc")]
impl Default for ConflictPolicy {
    fn default() -> Self {
        Self::Error
    }
}

/// Retry policy for failed downloads.
#[non_exhaustive]
#[cfg(feature = "alloc")]
pub enum RetryPolicy {
    /// No retries.
    None,
    /// Fixed delay between retries.
    Fixed {
        /// Maximum number of retry attempts.
        max_attempts: u32,
        /// Constant delay between each attempt.
        delay: Duration,
    },
    /// Exponential backoff.
    Exponential {
        /// Maximum number of retry attempts.
        max_attempts: u32,
        /// Delay before the first retry.
        initial_delay: Duration,
        /// Factor by which the delay grows each attempt.
        multiplier: f64,
    },
    /// Exponential backoff with random jitter.
    ExponentialWithJitter {
        /// Maximum number of retry attempts.
        max_attempts: u32,
        /// Delay before the first retry.
        initial_delay: Duration,
        /// Factor by which the delay grows each attempt.
        multiplier: f64,
    },
    /// Custom retry function: given attempt number, return delay or `None` to stop.
    Custom(Box<dyn Fn(u32) -> Option<Duration> + Send + Sync>),
}

#[cfg(feature = "alloc")]
impl RetryPolicy {
    /// Create an exponential backoff policy with the default 2× multiplier.
    pub fn exponential(max_attempts: u32, initial_delay: Duration) -> Self {
        Self::Exponential {
            max_attempts,
            initial_delay,
            multiplier: 2.0,
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for RetryPolicy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Fixed { max_attempts, delay } => {
                write!(f, "Fixed(attempts={max_attempts}, delay={delay:?})")
            }
            Self::Exponential { max_attempts, initial_delay, multiplier } => {
                write!(f, "Exponential(attempts={max_attempts}, init={initial_delay:?}, mult={multiplier})")
            }
            Self::ExponentialWithJitter { max_attempts, initial_delay, multiplier } => {
                write!(f, "ExponentialWithJitter(attempts={max_attempts}, init={initial_delay:?}, mult={multiplier})")
            }
            Self::Custom(_) => write!(f, "Custom(...)"),
        }
    }
}

#[cfg(feature = "alloc")]
impl Default for RetryPolicy {
    fn default() -> Self {
        Self::None
    }
}

/// Buffer allocation strategy.
#[non_exhaustive]
#[cfg(feature = "alloc")]
pub enum BufferStrategy {
    /// Default 8 KB fixed buffers.
    Default,
    /// Fixed-size buffers with a custom chunk size.
    Fixed {
        /// Size of each buffer in bytes.
        chunk_size: usize,
    },
    /// Pre-allocated buffer pool.
    Pooled {
        /// Size of each buffer in bytes.
        chunk_size: usize,
        /// Number of buffers to pre-allocate.
        pool_count: usize,
    },
    /// Ring buffer with the given capacity.
    Ring {
        /// Total ring buffer capacity in bytes.
        capacity: usize,
    },
    /// Custom [`BufferAllocator`] implementation.
    Custom(Box<dyn BufferAllocator>),
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for BufferStrategy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Default => write!(f, "Default"),
            Self::Fixed { chunk_size } => write!(f, "Fixed(chunk_size={chunk_size})"),
            Self::Pooled { chunk_size, pool_count } => {
                write!(f, "Pooled(chunk={chunk_size}, pool={pool_count})")
            }
            Self::Ring { capacity } => write!(f, "Ring(capacity={capacity})"),
            Self::Custom(_) => write!(f, "Custom(...)"),
        }
    }
}

#[cfg(feature = "alloc")]
impl Default for BufferStrategy {
    fn default() -> Self {
        Self::Default
    }
}
