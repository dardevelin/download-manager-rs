//! Configuring the download manager builder with all available options.

use download_manager::{
    BufferStrategy, ByteSize, ConflictPolicy, DownloadManager, RetryPolicy, Strategy,
};
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dm = DownloadManager::builder()
        .strategy(Strategy::Concurrent)
        .max_concurrent_downloads(8)
        .max_memory(ByteSize::mib(512))
        .global_bandwidth_limit(ByteSize::mib(10))
        .conflict_resolution(ConflictPolicy::Rename)
        .retry(RetryPolicy::Exponential {
            max_attempts: 5,
            initial_delay: Duration::from_secs(1),
            multiplier: 2.0,
        })
        .buffer_strategy(BufferStrategy::Pooled {
            chunk_size: 64 * 1024,
            pool_count: 16,
        })
        .build()?;

    let builder = dm
        .download("https://example.com/large-file.zip")
        .to("/tmp/large-file.zip");

    let handle = dm.submit(builder).await?;
    println!("Configured manager submitted download id={}", handle.id());

    Ok(())
}
