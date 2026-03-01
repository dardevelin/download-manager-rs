//! Per-download configuration builder

use download_manager_core::types::checksum::Checksum;
use download_manager_core::types::error::DownloadError;
use download_manager_core::types::policy::{ConflictPolicy, RetryPolicy};
use download_manager_core::types::priority::Priority;
use download_manager_core::types::progress::DownloadProgress;
use download_manager_core::types::request::DownloadRequest;
use std::path::PathBuf;
use std::sync::Arc;

impl std::fmt::Debug for DownloadBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadBuilder")
            .field("url", &self.url)
            .field("destination", &self.destination)
            .field("priority", &self.priority)
            .finish_non_exhaustive()
    }
}

/// Fluent builder for configuring a single download
///
/// Obtained from [`DownloadManager::download`](crate::DownloadManager::download). Chain setters to configure
/// destination, priority, headers, checksum verification, chunking, and more,
/// then pass the builder to [`DownloadManager::submit`](crate::DownloadManager::submit).
///
/// # Examples
///
/// ```rust,no_run
/// use download_manager::{DownloadManager, Priority, Checksum};
///
/// # async fn example() {
/// let manager = DownloadManager::new();
/// let dl = manager
///     .download("https://example.com/data.tar.gz")
///     .to("/tmp/data.tar.gz")
///     .priority(Priority::High)
///     .resumable(true)
///     .chunks(4)
///     .tag("batch-1");
///
/// let handle = manager.submit(dl).await.unwrap();
/// # }
/// ```
pub struct DownloadBuilder {
    pub(crate) url: String,
    pub(crate) destination: Option<PathBuf>,
    pub(crate) priority: Priority,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) checksum: Option<Checksum>,
    pub(crate) chunks: Option<u32>,
    pub(crate) resumable: bool,
    pub(crate) tag: Option<String>,
    pub(crate) conflict_policy: Option<ConflictPolicy>,
    pub(crate) retry_policy: Option<RetryPolicy>,
    pub(crate) on_progress: Option<Arc<dyn Fn(DownloadProgress) + Send + Sync>>,
}

impl DownloadBuilder {
    pub(crate) fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            destination: None,
            priority: Priority::default(),
            headers: Vec::new(),
            checksum: None,
            chunks: None,
            resumable: false,
            tag: None,
            conflict_policy: None,
            retry_policy: None,
            on_progress: None,
        }
    }

    /// Set the destination file path
    #[must_use]
    pub fn to(mut self, path: impl Into<PathBuf>) -> Self {
        self.destination = Some(path.into());
        self
    }

    /// Set the scheduling priority for this download
    #[must_use]
    pub fn priority(mut self, p: Priority) -> Self {
        self.priority = p;
        self
    }

    /// Add a custom HTTP header to the request
    #[must_use]
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    /// Set a checksum to verify after download completes
    #[must_use]
    pub fn verify(mut self, checksum: Checksum) -> Self {
        self.checksum = Some(checksum);
        self
    }

    /// Split the download into `n` parallel chunks
    #[must_use]
    pub fn chunks(mut self, n: u32) -> Self {
        self.chunks = Some(n);
        self
    }

    /// Enable or disable resume support for this download
    #[must_use]
    pub fn resumable(mut self, r: bool) -> Self {
        self.resumable = r;
        self
    }

    /// Assign a tag for group cancellation via [`DownloadManager::cancel_tag`](crate::DownloadManager::cancel_tag)
    #[must_use]
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// Override the manager-level conflict policy for this download
    #[must_use]
    pub fn conflict_policy(mut self, p: ConflictPolicy) -> Self {
        self.conflict_policy = Some(p);
        self
    }

    /// Override the manager-level retry policy for this download
    #[must_use]
    pub fn retry_policy(mut self, p: RetryPolicy) -> Self {
        self.retry_policy = Some(p);
        self
    }

    /// Register a callback invoked on each progress update
    #[must_use]
    pub fn on_progress(mut self, cb: impl Fn(DownloadProgress) + Send + Sync + 'static) -> Self {
        self.on_progress = Some(Arc::new(cb));
        self
    }

    /// Build the [`DownloadRequest`] (internal use by manager)
    ///
    /// # Errors
    ///
    /// Returns [`DownloadError`] if the URL fails validation.
    #[expect(dead_code, reason = "used when executor wires transports")]
    pub(crate) fn build_request(&self) -> Result<DownloadRequest, DownloadError> {
        let mut req =
            DownloadRequest::new(&self.url).map_err(|e| DownloadError::config(e.to_string()))?;
        for (k, v) in &self.headers {
            req = req.with_header(k, v);
        }
        Ok(req)
    }
}

impl Clone for DownloadBuilder {
    fn clone(&self) -> Self {
        Self {
            url: self.url.clone(),
            destination: self.destination.clone(),
            priority: self.priority,
            headers: self.headers.clone(),
            checksum: None, // Checksum may contain Box<dyn IntegrityVerifier> which is not Clone
            chunks: self.chunks,
            resumable: self.resumable,
            tag: self.tag.clone(),
            conflict_policy: self.conflict_policy.clone(),
            retry_policy: self.retry_policy.clone(),
            on_progress: self.on_progress.clone(),
        }
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadBuilder>();
};
