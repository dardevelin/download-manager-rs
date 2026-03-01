//! Cancelling individual downloads and all downloads sharing a tag.

use download_manager::DownloadManager;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dm = DownloadManager::new();

    // Submit a download and cancel it by handle.
    let builder = dm
        .download("https://example.com/big-file.iso")
        .to("/tmp/big-file.iso");
    let handle = dm.submit(builder).await?;
    println!("Submitted {}, cancelling...", handle.id());
    handle.cancel();
    println!("  is_cancelled = {}", handle.is_cancelled());

    // Submit tagged downloads and cancel them all at once.
    let a = dm
        .download("https://example.com/a.bin")
        .to("/tmp/a.bin")
        .tag("batch-1");
    let b = dm
        .download("https://example.com/b.bin")
        .to("/tmp/b.bin")
        .tag("batch-1");

    let ha = dm.submit(a).await?;
    let hb = dm.submit(b).await?;

    dm.cancel_tag("batch-1").await;
    println!("After cancel_tag(\"batch-1\"):");
    println!("  {} is_cancelled = {}", ha.id(), ha.is_cancelled());
    println!("  {} is_cancelled = {}", hb.id(), hb.is_cancelled());

    // Cancel everything that's left.
    dm.cancel_all();
    println!("cancel_all() called");

    Ok(())
}
