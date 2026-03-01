//! Using the `on_progress` callback to observe download progress.
//!
//! The callback fires as the executor reports progress. Since executors are
//! stubs, the callback won't fire yet — but the wiring is in place.

use download_manager::{DownloadManager, DownloadStatus};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dm = DownloadManager::new();

    let builder = dm
        .download("https://example.com/data.tar.gz")
        .to("/tmp/data.tar.gz")
        .on_progress(|progress| {
            let pct = progress
                .percentage()
                .map(|p| format!("{p:.1}%"))
                .unwrap_or_else(|| "unknown".into());

            match progress.status {
                DownloadStatus::Queued => {
                    println!("[{}] Queued", progress.id);
                }
                DownloadStatus::Downloading => {
                    println!(
                        "[{}] {pct} — {} downloaded, {}/s",
                        progress.id,
                        progress.bytes_downloaded,
                        progress.speed_human_readable(),
                    );
                }
                DownloadStatus::Completed => {
                    println!(
                        "[{}] Complete! {} bytes in {:?}",
                        progress.id, progress.bytes_downloaded, progress.elapsed,
                    );
                }
                _ => {
                    println!("[{}] Status: {:?}", progress.id, progress.status);
                }
            }
        });

    let handle = dm.submit(builder).await?;
    println!("Download {} submitted with progress callback", handle.id());

    // Snapshot current progress (will be the initial Queued state).
    let snap = handle.progress();
    println!("Current status: {:?}", snap.status);

    Ok(())
}
