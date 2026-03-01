//! Policy enums for configuring download behavior.

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::sync::Arc;
#[cfg(feature = "std")]
use std::sync::Arc;

#[cfg(feature = "alloc")]
use core::time::Duration;

#[cfg(feature = "alloc")]
use crate::traits::allocator::BufferAllocator;
#[cfg(feature = "alloc")]
use crate::traits::conflict::ConflictResolver;

/// What to do when the output target already exists
///
/// # Examples
///
/// ```
/// use download_manager_core::types::policy::ConflictPolicy;
///
/// let policy = ConflictPolicy::Overwrite;
/// assert_eq!(policy.to_string(), "overwrite");
///
/// let policy = ConflictPolicy::Skip;
/// assert_eq!(policy.to_string(), "skip");
/// ```
#[non_exhaustive]
#[cfg(feature = "alloc")]
#[derive(Default)]
pub enum ConflictPolicy {
    /// Silently skip the download
    Skip,
    /// Replace the existing file
    Overwrite,
    /// Auto-rename (e.g., `file(1).txt`)
    Rename,
    /// Resume from the existing partial download
    Resume,
    /// Return an error
    #[default]
    Error,
    /// Use a custom [`ConflictResolver`] implementation
    Custom(Arc<dyn ConflictResolver>),
}

#[cfg(feature = "alloc")]
impl Clone for ConflictPolicy {
    fn clone(&self) -> Self {
        match self {
            Self::Skip => Self::Skip,
            Self::Overwrite => Self::Overwrite,
            Self::Rename => Self::Rename,
            Self::Resume => Self::Resume,
            Self::Error => Self::Error,
            Self::Custom(resolver) => Self::Custom(Arc::clone(resolver)),
        }
    }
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
impl core::fmt::Display for ConflictPolicy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Skip => f.write_str("skip"),
            Self::Overwrite => f.write_str("overwrite"),
            Self::Rename => f.write_str("rename"),
            Self::Resume => f.write_str("resume"),
            Self::Error => f.write_str("error"),
            Self::Custom(_) => f.write_str("custom"),
        }
    }
}

/// Retry policy for failed downloads
///
/// # Examples
///
/// ```
/// use core::time::Duration;
/// use download_manager_core::types::policy::RetryPolicy;
///
/// let policy = RetryPolicy::None;
/// assert_eq!(policy.to_string(), "none");
///
/// let policy = RetryPolicy::Fixed {
///     max_attempts: 3,
///     delay: Duration::from_secs(1),
/// };
/// assert_eq!(policy.to_string(), "fixed(attempts=3, delay=1s)");
/// ```
#[non_exhaustive]
#[cfg(feature = "alloc")]
#[derive(Default)]
pub enum RetryPolicy {
    /// No retries
    #[default]
    None,
    /// Fixed delay between retries
    Fixed {
        /// Maximum number of retry attempts
        max_attempts: u32,
        /// Constant delay between each attempt
        delay: Duration,
    },
    /// Exponential backoff
    Exponential {
        /// Maximum number of retry attempts
        max_attempts: u32,
        /// Delay before the first retry
        initial_delay: Duration,
        /// Factor by which the delay grows each attempt
        multiplier: f64,
    },
    /// Exponential backoff with random jitter
    ExponentialWithJitter {
        /// Maximum number of retry attempts
        max_attempts: u32,
        /// Delay before the first retry
        initial_delay: Duration,
        /// Factor by which the delay grows each attempt
        multiplier: f64,
    },
    /// Custom retry function: given attempt number, return delay or `None` to stop
    Custom(Arc<dyn Fn(u32) -> Option<Duration> + Send + Sync>),
}

#[cfg(feature = "alloc")]
impl Clone for RetryPolicy {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Fixed {
                max_attempts,
                delay,
            } => Self::Fixed {
                max_attempts: *max_attempts,
                delay: *delay,
            },
            Self::Exponential {
                max_attempts,
                initial_delay,
                multiplier,
            } => Self::Exponential {
                max_attempts: *max_attempts,
                initial_delay: *initial_delay,
                multiplier: *multiplier,
            },
            Self::ExponentialWithJitter {
                max_attempts,
                initial_delay,
                multiplier,
            } => Self::ExponentialWithJitter {
                max_attempts: *max_attempts,
                initial_delay: *initial_delay,
                multiplier: *multiplier,
            },
            Self::Custom(f) => Self::Custom(Arc::clone(f)),
        }
    }
}

#[cfg(feature = "alloc")]
impl RetryPolicy {
    /// Create an exponential backoff policy with the default 2× multiplier
    #[must_use]
    pub fn exponential(max_attempts: u32, initial_delay: Duration) -> Self {
        Self::Exponential {
            max_attempts,
            initial_delay,
            // Default doubling multiplier — a conventional base for exponential
            // backoff (RFC 6298, AWS SDK patterns). Callers can use the
            // `Exponential` variant directly for a custom multiplier.
            multiplier: 2.0,
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for RetryPolicy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Fixed {
                max_attempts,
                delay,
            } => {
                write!(f, "Fixed(attempts={max_attempts}, delay={delay:?})")
            }
            Self::Exponential {
                max_attempts,
                initial_delay,
                multiplier,
            } => {
                write!(f, "Exponential(attempts={max_attempts}, init={initial_delay:?}, mult={multiplier})")
            }
            Self::ExponentialWithJitter {
                max_attempts,
                initial_delay,
                multiplier,
            } => {
                write!(f, "ExponentialWithJitter(attempts={max_attempts}, init={initial_delay:?}, mult={multiplier})")
            }
            Self::Custom(_) => write!(f, "Custom(...)"),
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Display for RetryPolicy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::None => f.write_str("none"),
            Self::Fixed {
                max_attempts,
                delay,
            } => {
                write!(f, "fixed(attempts={max_attempts}, delay={delay:?})")
            }
            Self::Exponential {
                max_attempts,
                initial_delay,
                multiplier,
            } => {
                write!(f, "exponential(attempts={max_attempts}, initial={initial_delay:?}, multiplier={multiplier})")
            }
            Self::ExponentialWithJitter {
                max_attempts,
                initial_delay,
                multiplier,
            } => {
                write!(f, "exponential_with_jitter(attempts={max_attempts}, initial={initial_delay:?}, multiplier={multiplier})")
            }
            Self::Custom(_) => f.write_str("custom"),
        }
    }
}

/// Buffer allocation strategy
///
/// # Examples
///
/// ```
/// use download_manager_core::types::policy::BufferStrategy;
///
/// let strategy = BufferStrategy::Default;
/// assert_eq!(strategy.to_string(), "default");
///
/// let strategy = BufferStrategy::Fixed { chunk_size: 4096 };
/// assert_eq!(strategy.to_string(), "fixed(chunk_size=4096)");
/// ```
#[non_exhaustive]
#[cfg(feature = "alloc")]
#[derive(Default)]
pub enum BufferStrategy {
    /// Default 8 KB fixed buffers
    #[default]
    Default,
    /// Fixed-size buffers with a custom chunk size
    Fixed {
        /// Size of each buffer in bytes
        chunk_size: usize,
    },
    /// Pre-allocated buffer pool
    Pooled {
        /// Size of each buffer in bytes
        chunk_size: usize,
        /// Number of buffers to pre-allocate
        pool_count: usize,
    },
    /// Ring buffer with the given capacity
    Ring {
        /// Total ring buffer capacity in bytes
        capacity: usize,
    },
    /// Custom [`BufferAllocator`] implementation
    Custom(Arc<dyn BufferAllocator>),
}

#[cfg(feature = "alloc")]
impl Clone for BufferStrategy {
    fn clone(&self) -> Self {
        match self {
            Self::Default => Self::Default,
            Self::Fixed { chunk_size } => Self::Fixed {
                chunk_size: *chunk_size,
            },
            Self::Pooled {
                chunk_size,
                pool_count,
            } => Self::Pooled {
                chunk_size: *chunk_size,
                pool_count: *pool_count,
            },
            Self::Ring { capacity } => Self::Ring {
                capacity: *capacity,
            },
            Self::Custom(allocator) => Self::Custom(Arc::clone(allocator)),
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for BufferStrategy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Default => write!(f, "Default"),
            Self::Fixed { chunk_size } => write!(f, "Fixed(chunk_size={chunk_size})"),
            Self::Pooled {
                chunk_size,
                pool_count,
            } => {
                write!(f, "Pooled(chunk={chunk_size}, pool={pool_count})")
            }
            Self::Ring { capacity } => write!(f, "Ring(capacity={capacity})"),
            Self::Custom(_) => write!(f, "Custom(...)"),
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Display for BufferStrategy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Default => f.write_str("default"),
            Self::Fixed { chunk_size } => write!(f, "fixed(chunk_size={chunk_size})"),
            Self::Pooled {
                chunk_size,
                pool_count,
            } => {
                write!(f, "pooled(chunk={chunk_size}, pool={pool_count})")
            }
            Self::Ring { capacity } => write!(f, "ring(capacity={capacity})"),
            Self::Custom(_) => f.write_str("custom"),
        }
    }
}

// ── Send + Sync assertions ──────────────────────────────────────────

#[cfg(feature = "alloc")]
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ConflictPolicy>();
    assert_send_sync::<RetryPolicy>();
    assert_send_sync::<BufferStrategy>();
};
