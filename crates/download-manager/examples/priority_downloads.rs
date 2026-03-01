//! Queue multiple downloads with different priorities.
//!
//! Higher-priority downloads are scheduled first when the queue is constrained.

use download_manager::{DownloadManager, Priority};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dm = DownloadManager::builder()
        .max_concurrent_downloads(2)
        .build()?;

    let critical = dm
        .download("https://example.com/urgent-patch.bin")
        .to("/tmp/urgent-patch.bin")
        .priority(Priority::Critical);

    let normal = dm
        .download("https://example.com/update.bin")
        .to("/tmp/update.bin")
        .priority(Priority::Normal);

    let background = dm
        .download("https://example.com/telemetry.json")
        .to("/tmp/telemetry.json")
        .priority(Priority::Background);

    let h1 = dm.submit(critical).await?;
    let h2 = dm.submit(normal).await?;
    let h3 = dm.submit(background).await?;

    println!("Submitted three downloads:");
    println!("  Critical:   {}", h1.id());
    println!("  Normal:     {}", h2.id());
    println!("  Background: {}", h3.id());

    Ok(())
}
