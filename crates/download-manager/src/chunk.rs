use download_manager_core::types::byte_range::ByteRange;
use download_manager_core::types::byte_size::ByteSize;

/// Configuration for chunked (multi-part) downloads.
///
/// # Defaults
///
/// - `chunk_count`: 4 parallel chunks
/// - `min_chunk_size`: 1 MiB — files smaller than `chunk_count × min_chunk_size`
///   are downloaded in a single request.
///
/// # Panics
///
/// `chunk_count` of 0 will cause `split()` to return `None` for all inputs.
#[derive(Debug)]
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

/// A chunk of a download to be fetched independently.
#[derive(Debug, Clone)]
pub struct DownloadChunk {
    pub index: u32,
    pub range: ByteRange,
}

impl ChunkConfig {
    /// Split a total file size into download chunks.
    /// Returns `None` if the file is too small to chunk or size is unknown.
    pub fn split(&self, total_size: Option<u64>) -> Option<Vec<DownloadChunk>> {
        let total = total_size?;
        let min = self.min_chunk_size.as_bytes();
        if total < min * self.chunk_count as u64 {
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
