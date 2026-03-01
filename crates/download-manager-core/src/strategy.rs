//! Execution strategy selection

/// The execution strategy used by the download manager
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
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
    #[default]
    Concurrent,
}

impl core::fmt::Display for Strategy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Synchronous => f.write_str("sync"),
            Self::Parallel { threads } => write!(f, "parallel({threads})"),
            Self::Concurrent => f.write_str("async"),
        }
    }
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Strategy>();
};
