//! Builder for configuring a [`DownloadManager`] instance

use crate::manager::DownloadManager;
use download_manager_core::strategy::Strategy;
use download_manager_core::types::byte_size::ByteSize;
use download_manager_core::types::error::{DownloadError, DownloadResult};
use download_manager_core::types::policy::{BufferStrategy, ConflictPolicy, RetryPolicy};

impl std::fmt::Debug for DownloadManagerBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadManagerBuilder")
            .field("strategy", &self.strategy)
            .field("max_concurrent", &self.max_concurrent)
            .field("max_memory", &self.max_memory)
            .field("global_bandwidth_limit", &self.global_bandwidth_limit)
            .finish_non_exhaustive()
    }
}

/// Builder for constructing a configured [`DownloadManager`]
///
/// Provides fluent setters for every manager-level setting. Call
/// [`build`](Self::build) to validate the configuration and create the
/// manager.
///
/// # Examples
///
/// ```rust,no_run
/// use download_manager::{DownloadManager, ByteSize};
///
/// let manager = DownloadManager::builder()
///     .max_concurrent_downloads(8)
///     .max_memory(ByteSize::mib(512))
///     .build()
///     .unwrap();
/// ```
pub struct DownloadManagerBuilder {
    pub(crate) strategy: Strategy,
    pub(crate) max_concurrent: usize,
    pub(crate) max_memory: Option<ByteSize>,
    pub(crate) global_bandwidth_limit: Option<ByteSize>,
    pub(crate) conflict_policy: ConflictPolicy,
    pub(crate) retry_policy: RetryPolicy,
    pub(crate) buffer_strategy: BufferStrategy,
    pub(crate) runtime_handle: Option<tokio::runtime::Handle>,
}

impl Default for DownloadManagerBuilder {
    fn default() -> Self {
        Self {
            strategy: Strategy::default(),
            // Reasonable default for consumer broadband connections —
            // enough parallelism to saturate a typical link without
            // overwhelming the host or remote server.
            max_concurrent: 4,
            max_memory: None,
            global_bandwidth_limit: None,
            conflict_policy: ConflictPolicy::default(),
            retry_policy: RetryPolicy::default(),
            buffer_strategy: BufferStrategy::default(),
            runtime_handle: None,
        }
    }
}

impl DownloadManagerBuilder {
    /// Set the execution strategy (synchronous, parallel, or concurrent)
    #[must_use]
    pub fn strategy(mut self, s: Strategy) -> Self {
        self.strategy = s;
        self
    }

    /// Set the maximum number of downloads that may run at the same time
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager::DownloadManagerBuilder;
    ///
    /// let builder = DownloadManagerBuilder::default()
    ///     .max_concurrent_downloads(4);
    /// ```
    #[must_use]
    pub fn max_concurrent_downloads(mut self, n: usize) -> Self {
        self.max_concurrent = n;
        self
    }

    /// Set the maximum total memory the manager may use for buffering
    #[must_use]
    pub fn max_memory(mut self, size: ByteSize) -> Self {
        self.max_memory = Some(size);
        self
    }

    /// Set a global bandwidth limit shared across all downloads
    #[must_use]
    pub fn global_bandwidth_limit(mut self, limit: ByteSize) -> Self {
        self.global_bandwidth_limit = Some(limit);
        self
    }

    /// Set the default conflict resolution policy
    #[must_use]
    pub fn conflict_resolution(mut self, p: ConflictPolicy) -> Self {
        self.conflict_policy = p;
        self
    }

    /// Set the default retry policy for failed downloads
    #[must_use]
    pub fn retry(mut self, p: RetryPolicy) -> Self {
        self.retry_policy = p;
        self
    }

    /// Set the buffer allocation strategy
    #[must_use]
    pub fn buffer_strategy(mut self, s: BufferStrategy) -> Self {
        self.buffer_strategy = s;
        self
    }

    /// Provide an existing tokio runtime handle for the manager to use
    #[must_use]
    pub fn runtime(mut self, handle: tokio::runtime::Handle) -> Self {
        self.runtime_handle = Some(handle);
        self
    }

    /// Validate configuration and create the [`DownloadManager`]
    ///
    /// # Errors
    ///
    /// Returns [`DownloadError::config`] if:
    /// - `max_concurrent` is zero.
    /// - `global_bandwidth_limit` is `Some(0)`.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use download_manager::{DownloadManagerBuilder, ByteSize};
    ///
    /// let manager = DownloadManagerBuilder::default()
    ///     .max_concurrent_downloads(8)
    ///     .max_memory(ByteSize::mib(512))
    ///     .build()
    ///     .unwrap();
    /// ```
    pub fn build(self) -> DownloadResult<DownloadManager> {
        if self.max_concurrent == 0 {
            return Err(DownloadError::config("max_concurrent must be > 0"));
        }
        if let Some(ref limit) = self.global_bandwidth_limit {
            if limit.as_bytes() == 0 {
                return Err(DownloadError::config(
                    "global_bandwidth_limit must be > 0 bytes",
                ));
            }
        }
        Ok(DownloadManager::from_builder(self))
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadManagerBuilder>();
};
