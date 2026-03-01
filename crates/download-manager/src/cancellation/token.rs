//! Cooperative cancellation token backed by `tokio_util::sync::CancellationToken`.

/// A cooperative cancellation token.
///
/// Cancelling a token also cancels all of its child tokens (recursively).
/// Cloning a token shares the same cancellation state.
///
/// Backed by [`tokio_util::sync::CancellationToken`] which correctly handles
/// all edge cases around notification ordering and deep hierarchies.
#[derive(Clone, Debug)]
pub struct CancellationToken {
    inner: tokio_util::sync::CancellationToken,
}

impl CancellationToken {
    /// Create a new, non-cancelled token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Signal cancellation. All waiters and child tokens are notified.
    pub fn cancel(&self) {
        self.inner.cancel();
    }

    /// Returns `true` if cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    /// Wait until cancellation is requested. Returns immediately if already cancelled.
    pub async fn cancelled(&self) {
        self.inner.cancelled().await;
    }

    /// Create a child token that is automatically cancelled when `self` is cancelled.
    ///
    /// The child can also be cancelled independently without affecting the parent.
    pub fn child_token(&self) -> CancellationToken {
        CancellationToken {
            inner: self.inner.child_token(),
        }
    }
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self {
            inner: tokio_util::sync::CancellationToken::new(),
        }
    }
}
