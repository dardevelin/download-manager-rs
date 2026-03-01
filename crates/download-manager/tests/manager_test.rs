use download_manager::*;

#[tokio::test]
async fn test_manager_creation() {
    let _dm = DownloadManager::new();
}

#[tokio::test]
async fn test_manager_default() {
    let _dm = DownloadManager::default();
}

#[tokio::test]
async fn test_builder_defaults() {
    let _dm = DownloadManager::builder()
        .strategy(Strategy::Concurrent)
        .max_concurrent_downloads(4)
        .build()
        .unwrap();
}

#[tokio::test]
async fn test_builder_all_options() {
    let _dm = DownloadManager::builder()
        .strategy(Strategy::Concurrent)
        .max_concurrent_downloads(2)
        .max_memory(ByteSize::mib(100))
        .global_bandwidth_limit(ByteSize::mib(10))
        .conflict_resolution(download_manager::ConflictPolicy::Overwrite)
        .retry(download_manager::RetryPolicy::None)
        .buffer_strategy(download_manager::BufferStrategy::Fixed { chunk_size: 8192 })
        .build()
        .unwrap();
}

#[tokio::test]
async fn test_builder_zero_concurrent_fails() {
    let result = DownloadManager::builder()
        .max_concurrent_downloads(0)
        .build();
    result.unwrap_err();
}

#[tokio::test]
async fn test_download_submission() {
    let dm = DownloadManager::new();
    let builder = dm
        .download("https://example.com/test.bin")
        .to("/tmp/test.bin");
    let handle = dm.submit(builder).await.unwrap();
    assert!(!handle.is_cancelled());
}

#[tokio::test]
async fn test_download_ids_are_unique() {
    let dm = DownloadManager::new();
    let h1 = dm
        .submit(dm.download("https://example.com/a.bin").to("/tmp/a.bin"))
        .await
        .unwrap();
    let h2 = dm
        .submit(dm.download("https://example.com/b.bin").to("/tmp/b.bin"))
        .await
        .unwrap();
    assert_ne!(h1.id(), h2.id());
}

#[tokio::test]
async fn test_cancellation_via_manager() {
    let dm = DownloadManager::new();
    let builder = dm
        .download("https://example.com/test.bin")
        .to("/tmp/test.bin");
    let handle = dm.submit(builder).await.unwrap();
    let id = handle.id();
    assert!(!handle.is_cancelled());
    dm.cancel(id).await;
    assert!(handle.is_cancelled());
}

#[tokio::test]
async fn test_cancel_all() {
    let dm = DownloadManager::new();
    let h1 = dm
        .submit(dm.download("https://example.com/a.bin").to("/tmp/a.bin"))
        .await
        .unwrap();
    let h2 = dm
        .submit(dm.download("https://example.com/b.bin").to("/tmp/b.bin"))
        .await
        .unwrap();
    dm.cancel_all();
    // Parent token is cancelled; child tokens are cancelled asynchronously.
    // Give a small yield for the spawned tasks to propagate.
    tokio::task::yield_now().await;
    tokio::task::yield_now().await;
    assert!(h1.is_cancelled());
    assert!(h2.is_cancelled());
}

#[tokio::test]
async fn test_cancel_tag() {
    let dm = DownloadManager::new();
    let h1 = dm
        .submit(
            dm.download("https://example.com/a.bin")
                .to("/tmp/a.bin")
                .tag("batch"),
        )
        .await
        .unwrap();
    let h2 = dm
        .submit(
            dm.download("https://example.com/b.bin")
                .to("/tmp/b.bin")
                .tag("other"),
        )
        .await
        .unwrap();
    dm.cancel_tag("batch").await;
    assert!(h1.is_cancelled());
    assert!(!h2.is_cancelled());
}

#[tokio::test]
async fn test_handle_progress_initial_status() {
    let dm = DownloadManager::new();
    let handle = dm
        .submit(dm.download("https://example.com/a.bin").to("/tmp/a.bin"))
        .await
        .unwrap();
    let progress = handle.progress();
    assert_eq!(progress.bytes_downloaded, 0);
}

#[tokio::test]
async fn test_manager_clone() {
    let dm = DownloadManager::new();
    let dm2 = dm.clone();
    let handle = dm2
        .submit(dm2.download("https://example.com/a.bin").to("/tmp/a.bin"))
        .await
        .unwrap();
    // Cancel through original
    dm.cancel(handle.id()).await;
    assert!(handle.is_cancelled());
}
