//! Simplest possible usage — create a manager and submit a download.
//!
//! Since executors are stubs, this compiles and runs but won't actually
//! download anything yet.

use download_manager::DownloadManager;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dm = DownloadManager::new();

    let builder = dm
        .download("https://example.com/file.bin")
        .to("/tmp/file.bin");

    let handle = dm.submit(builder).await?;
    println!("Download submitted! id={}", handle.id());

    Ok(())
}
