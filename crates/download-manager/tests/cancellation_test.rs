use download_manager::CancellationToken;

#[test]
fn new_token_is_not_cancelled() {
    let token = CancellationToken::new();
    assert!(!token.is_cancelled());
}

#[test]
fn cancel_sets_cancelled() {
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
fn default_is_not_cancelled() {
    let token = CancellationToken::default();
    assert!(!token.is_cancelled());
}

#[tokio::test]
async fn cancelled_returns_immediately_when_already_cancelled() {
    let token = CancellationToken::new();
    token.cancel();
    // Should return immediately, not hang
    token.cancelled().await;
    assert!(token.is_cancelled());
}

#[tokio::test]
async fn cancelled_resolves_on_cancel() {
    let token = CancellationToken::new();
    let token2 = token.clone();

    let handle = tokio::spawn(async move {
        token2.cancelled().await;
        true
    });

    // Small delay to ensure the task is waiting
    tokio::task::yield_now().await;
    token.cancel();

    let result = handle.await.unwrap();
    assert!(result);
}

#[tokio::test]
async fn child_token_cancelled_when_parent_cancelled() {
    let parent = CancellationToken::new();
    let child = parent.child_token();

    assert!(!child.is_cancelled());
    parent.cancel();

    // Allow spawned propagation task to run
    tokio::task::yield_now().await;
    tokio::task::yield_now().await;

    assert!(child.is_cancelled());
}

#[tokio::test]
async fn child_token_independent_before_parent_cancel() {
    let parent = CancellationToken::new();
    let child = parent.child_token();

    // Cancelling child does not cancel parent
    child.cancel();
    assert!(child.is_cancelled());
    assert!(!parent.is_cancelled());
}

#[tokio::test]
async fn grandchild_token_propagation() {
    let grandparent = CancellationToken::new();
    let parent = grandparent.child_token();
    let child = parent.child_token();

    assert!(!child.is_cancelled());
    grandparent.cancel();

    // Give time for two levels of propagation
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }

    assert!(parent.is_cancelled());
    assert!(child.is_cancelled());
}
