//! Cooperative cancellation token backed by `tokio_util::sync::CancellationToken`.

/// A cooperative cancellation token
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
    /// Create a new, non-cancelled token
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Signal cancellation. All waiters and child tokens are notified
    pub fn cancel(&self) {
        self.inner.cancel();
    }

    /// Returns `true` if cancellation has been requested
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    /// Wait until cancellation is requested. Returns immediately if already cancelled
    pub async fn cancelled(&self) {
        self.inner.cancelled().await;
    }

    /// Create a child token that is automatically cancelled when `self` is cancelled
    ///
    /// The child can also be cancelled independently without affecting the parent.
    #[must_use]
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

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CancellationToken>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initially_not_cancelled() {
        let token = CancellationToken::new();
        assert!(!token.is_cancelled());
    }

    #[test]
    fn cancel_sets_flag() {
        let token = CancellationToken::new();
        token.cancel();
        assert!(token.is_cancelled());
    }

    #[test]
    fn clone_shares_state() {
        let token = CancellationToken::new();
        let clone = token.clone();
        token.cancel();
        assert!(clone.is_cancelled());
    }

    #[test]
    fn child_token_cancelled_when_parent_cancelled() {
        let parent = CancellationToken::new();
        let child = parent.child_token();
        parent.cancel();
        assert!(child.is_cancelled());
    }

    #[test]
    fn child_cancel_does_not_cancel_parent() {
        let parent = CancellationToken::new();
        let child = parent.child_token();
        child.cancel();
        assert!(child.is_cancelled());
        assert!(!parent.is_cancelled());
    }
}
