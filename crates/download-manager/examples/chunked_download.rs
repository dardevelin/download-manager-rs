//! Configuring chunked (multi-connection) downloads.
//!
//! `ChunkConfig` splits a known file size into byte ranges that can be
//! fetched in parallel. The `.chunks(n)` builder method tells the manager
//! how many chunks to use.

use download_manager::{ByteSize, ChunkConfig, DownloadManager};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Demonstrate ChunkConfig splitting a 100 MB file into 4 chunks.
    let config = ChunkConfig {
        chunk_count: 4,
        min_chunk_size: ByteSize::mib(1),
    };

    let file_size = 100 * 1024 * 1024; // 100 MB
    if let Some(chunks) = config.split(Some(file_size)) {
        println!("Split {file_size} bytes into {} chunks:", chunks.len());
        for chunk in &chunks {
            println!("  chunk {}: {}", chunk.index, chunk.range);
        }
    }

    // When submitting through the manager, use `.chunks(n)` on the builder.
    let dm = DownloadManager::new();

    let builder = dm
        .download("https://example.com/large-archive.tar.gz")
        .to("/tmp/large-archive.tar.gz")
        .chunks(4)
        .resumable(true);

    let handle = dm.submit(builder).await?;
    println!("\nSubmitted chunked download: {}", handle.id());

    Ok(())
}
