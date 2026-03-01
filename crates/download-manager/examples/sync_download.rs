//! Using `Strategy::Synchronous` and `SyncExecutor` for blocking downloads
//! without an async runtime.
//!
//! This is useful for CLI tools or scripts that don't need concurrency.

use download_manager::{DownloadId, SyncExecutor};

fn main() {
    let executor = SyncExecutor::new();

    // In a real application the manager would provide the DownloadId.
    // Here we demonstrate the executor directly.
    let id = DownloadId::from_raw(1);

    match executor.execute_blocking(id) {
        Ok(complete) => {
            println!(
                "Download {} finished: {} bytes in {:?}",
                complete.id, complete.total_bytes, complete.duration,
            );
        }
        Err(e) => {
            eprintln!("Download failed: {e}");
        }
    }
}
