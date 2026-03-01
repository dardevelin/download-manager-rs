//! Central download manager coordinating submissions and cancellation

use crate::builder::DownloadManagerBuilder;
use crate::cancellation::CancellationToken;
use crate::download_builder::DownloadBuilder;
use crate::handle::{DownloadComplete, DownloadHandle};
use crate::queue::DownloadQueue;
use download_manager_core::strategy::Strategy;
use download_manager_core::types::byte_size::ByteSize;
use download_manager_core::types::error::DownloadResult;
use download_manager_core::types::id::DownloadId;
use download_manager_core::types::policy::{BufferStrategy, ConflictPolicy, RetryPolicy};
use download_manager_core::types::progress::DownloadProgress;
use download_manager_core::types::status::DownloadStatus;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{oneshot, watch, RwLock};

/// Per-download state tracked by the manager
struct ActiveDownload {
    cancel_token: CancellationToken,
    #[expect(dead_code, reason = "used when executor wires transport pipeline")]
    progress_tx: watch::Sender<DownloadProgress>,
    #[expect(dead_code, reason = "used when executor wires transport pipeline")]
    result_tx: Option<oneshot::Sender<DownloadResult<DownloadComplete>>>,
}

/// Shared state for the download manager
struct ManagerInner {
    strategy: Strategy,
    #[expect(dead_code, reason = "used when executor selects conflict handler")]
    conflict_policy: ConflictPolicy,
    #[expect(dead_code, reason = "used when executor selects retry handler")]
    retry_policy: RetryPolicy,
    #[expect(dead_code, reason = "used when executor selects buffer allocator")]
    buffer_strategy: BufferStrategy,
    #[expect(dead_code, reason = "used when executor enforces memory cap")]
    max_memory: Option<ByteSize>,
    #[expect(dead_code, reason = "used when executor wires bandwidth throttle")]
    global_bandwidth_limit: Option<ByteSize>,
    #[expect(dead_code, reason = "used when executor dequeues pending downloads")]
    queue: DownloadQueue,
    cancel_token: CancellationToken,
    next_id: AtomicU64,
    active_downloads: RwLock<HashMap<DownloadId, ActiveDownload>>,
    tags: RwLock<HashMap<String, Vec<DownloadId>>>,
    #[expect(dead_code, reason = "used when executor spawns download tasks")]
    runtime_handle: Option<tokio::runtime::Handle>,
}

/// The main download manager
///
/// Despite the generic name, `DownloadManager` is the conventional,
/// well-understood name for this domain concept.
///
/// `DownloadManager` is the primary entry point for scheduling, tracking, and
/// cancelling downloads. It is cheaply cloneable (backed by an `Arc`) and safe
/// to share across tasks and threads.
///
/// # Examples
///
/// ```rust,no_run
/// use download_manager::DownloadManager;
///
/// # async fn example() {
/// let manager = DownloadManager::new();
/// let dl = manager.download("https://example.com/file.zip").to("/tmp/file.zip");
/// let handle = manager.submit(dl).await.unwrap();
/// let result = handle.wait().await.unwrap();
/// # }
/// ```
#[derive(Clone)]
pub struct DownloadManager {
    inner: Arc<ManagerInner>,
}

impl DownloadManager {
    /// Create a manager with all default settings
    ///
    /// Equivalent to `DownloadManager::builder().build().unwrap()`.
    #[must_use]
    pub fn new() -> Self {
        Self::from_builder(DownloadManagerBuilder::default())
    }

    /// Return a [`DownloadManagerBuilder`] for fine-grained configuration
    #[must_use]
    pub fn builder() -> DownloadManagerBuilder {
        DownloadManagerBuilder::default()
    }

    /// Create from a built configuration
    pub(crate) fn from_builder(builder: DownloadManagerBuilder) -> Self {
        Self {
            inner: Arc::new(ManagerInner {
                strategy: builder.strategy,
                conflict_policy: builder.conflict_policy,
                retry_policy: builder.retry_policy,
                buffer_strategy: builder.buffer_strategy,
                max_memory: builder.max_memory,
                global_bandwidth_limit: builder.global_bandwidth_limit,
                queue: DownloadQueue::new(builder.max_concurrent),
                cancel_token: CancellationToken::new(),
                // Start IDs at 1 so that 0 can serve as a sentinel /
                // "no download" value if needed downstream.
                next_id: AtomicU64::new(1),
                active_downloads: RwLock::new(HashMap::new()),
                tags: RwLock::new(HashMap::new()),
                runtime_handle: builder.runtime_handle,
            }),
        }
    }

    /// Begin configuring a new download for the given URL
    ///
    /// Returns a [`DownloadBuilder`] that can be further customized and then
    /// passed to [`submit`](Self::submit).
    #[must_use]
    pub fn download(&self, url: impl Into<String>) -> DownloadBuilder {
        DownloadBuilder::new(url)
    }

    /// Submit a configured download and get a handle
    ///
    /// This creates the handle infrastructure (cancel token, progress watch
    /// channel, oneshot result channel) but does **not** start actual
    /// execution — that requires wiring an executor. The stored `result_tx`
    /// will be used by the executor to signal completion.
    ///
    /// Returns `DownloadResult` to allow future validation (e.g., checking
    /// the URL scheme is supported before enqueuing); currently infallible.
    ///
    /// # Errors
    ///
    /// Currently infallible. Returns `DownloadResult` to support future
    /// validation (e.g., checking scheme support before enqueuing)
    pub async fn submit(&self, builder: DownloadBuilder) -> DownloadResult<DownloadHandle> {
        let id = self.next_id();
        let cancel_token = self.inner.cancel_token.child_token();

        let initial_progress = DownloadProgress::builder(id, DownloadStatus::Queued).build();

        let (progress_tx, progress_rx) = tokio::sync::watch::channel(initial_progress);
        let (result_tx, result_rx) =
            tokio::sync::oneshot::channel::<DownloadResult<DownloadComplete>>();

        // Track per-download state so the executor can later drive the download.
        self.inner.active_downloads.write().await.insert(
            id,
            ActiveDownload {
                cancel_token: cancel_token.clone(),
                progress_tx,
                result_tx: Some(result_tx),
            },
        );

        // Track tag association.
        if let Some(ref tag) = builder.tag {
            self.inner
                .tags
                .write()
                .await
                .entry(tag.clone())
                .or_default()
                .push(id);
        }

        Ok(DownloadHandle::new(
            id,
            cancel_token,
            progress_rx,
            result_rx,
        ))
    }

    /// Cancel a specific download by its [`DownloadId`]
    pub async fn cancel(&self, id: DownloadId) {
        let map = self.inner.active_downloads.read().await;
        if let Some(active) = map.get(&id) {
            active.cancel_token.cancel();
        }
    }

    /// Remove a completed or cancelled download from tracking
    ///
    /// Called internally when a download finishes. Also available publicly
    /// for manual cleanup.
    pub async fn remove(&self, id: DownloadId) {
        self.inner.active_downloads.write().await.remove(&id);
        // Also clean up tags
        let mut tags = self.inner.tags.write().await;
        for ids in tags.values_mut() {
            ids.retain(|&stored_id| stored_id != id);
        }
    }

    /// Cancel every download that was tagged with `tag`
    pub async fn cancel_tag(&self, tag: &str) {
        let ids = {
            let tags = self.inner.tags.read().await;
            tags.get(tag).cloned().unwrap_or_default()
        };
        let active = self.inner.active_downloads.read().await;
        for id in ids {
            if let Some(dl) = active.get(&id) {
                dl.cancel_token.cancel();
            }
        }
    }

    /// Cancel all active and queued downloads managed by this instance
    pub fn cancel_all(&self) {
        self.inner.cancel_token.cancel();
    }

    fn next_id(&self) -> DownloadId {
        let raw = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        DownloadId::from_raw(raw)
    }
}

impl std::fmt::Debug for DownloadManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadManager")
            .field("strategy", &self.inner.strategy)
            .field("cancel_token", &self.inner.cancel_token)
            .finish_non_exhaustive()
    }
}

impl Default for DownloadManager {
    fn default() -> Self {
        Self::new()
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadManager>();
};
