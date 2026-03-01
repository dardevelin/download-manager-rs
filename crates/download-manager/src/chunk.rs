//! Chunked download configuration and splitting logic

use download_manager_core::types::byte_range::ByteRange;
use download_manager_core::types::byte_size::ByteSize;

/// Configuration for chunked (multi-part) downloads
///
/// # Defaults
///
/// - `chunk_count`: 4 parallel chunks
/// - `min_chunk_size`: 1 MiB — files smaller than `chunk_count × min_chunk_size`
///   are downloaded in a single request.
///
/// # Notes
///
/// `chunk_count` of 0 will cause `split()` to return `None` for all inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ChunkConfig {
    /// Number of parallel chunks.
    pub chunk_count: u32,
    /// Minimum chunk size (won't split below this).
    pub min_chunk_size: ByteSize,
}

impl Default for ChunkConfig {
    fn default() -> Self {
        Self {
            chunk_count: 4,
            min_chunk_size: ByteSize::mib(1),
        }
    }
}

/// A chunk of a download to be fetched independently
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DownloadChunk {
    pub index: u32,
    pub range: ByteRange,
}

impl DownloadChunk {
    /// Creates a new download chunk
    #[must_use]
    pub fn new(index: u32, range: ByteRange) -> Self {
        Self { index, range }
    }
}

impl ChunkConfig {
    /// Create a new `ChunkConfig` with the given chunk count and minimum chunk size
    #[must_use]
    pub fn new(chunk_count: u32, min_chunk_size: ByteSize) -> Self {
        Self {
            chunk_count,
            min_chunk_size,
        }
    }

    /// Split a total file size into download chunks
    /// Returns `None` if the file is too small to chunk or size is unknown.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "index bounded by chunk_count which is u32"
    )]
    pub fn split(&self, total_size: Option<u64>) -> Option<Vec<DownloadChunk>> {
        let total = total_size?;
        let min = self.min_chunk_size.as_bytes();
        if total < min * u64::from(self.chunk_count) {
            return None;
        }
        Some(
            ByteRange::split(total, self.chunk_count)
                .enumerate()
                .map(|(i, range)| DownloadChunk {
                    index: i as u32,
                    range,
                })
                .collect(),
        )
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ChunkConfig>();
    assert_send_sync::<DownloadChunk>();
};
