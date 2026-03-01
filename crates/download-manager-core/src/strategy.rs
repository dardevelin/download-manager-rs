//! Execution strategy selection.

/// The execution strategy used by the download manager.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Strategy {
    /// Single-threaded synchronous I/O. No async runtime required.
    Synchronous,
    /// Thread-pool based parallel downloads with the given thread count.
    Parallel {
        /// Number of OS threads in the pool.
        threads: usize,
    },
    /// Async concurrent downloads on a tokio runtime.
    ///
    /// The runtime can be provided via the builder or the current one is used.
    Concurrent,
}

impl Default for Strategy {
    fn default() -> Self {
        Self::Concurrent
    }
}
