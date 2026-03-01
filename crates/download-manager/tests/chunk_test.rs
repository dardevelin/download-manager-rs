use download_manager::{ByteSize, ChunkConfig};

#[test]
fn split_large_file_into_chunks() {
    let config = ChunkConfig {
        chunk_count: 4,
        min_chunk_size: ByteSize::from_bytes(100),
    };
    let chunks = config.split(Some(1000)).unwrap();
    assert_eq!(chunks.len(), 4);

    // Verify ranges cover the entire file
    assert_eq!(chunks[0].range.start, 0);
    assert_eq!(chunks[3].range.end, 999);

    // Verify contiguity
    for i in 1..chunks.len() {
        assert_eq!(chunks[i].range.start, chunks[i - 1].range.end + 1);
    }

    // Verify indices
    for (i, chunk) in chunks.iter().enumerate() {
        assert_eq!(chunk.index, i as u32);
    }
}

#[test]
fn split_returns_none_for_small_file() {
    let config = ChunkConfig {
        chunk_count: 4,
        min_chunk_size: ByteSize::mib(1),
    };
    // File smaller than min_chunk_size * chunk_count
    assert!(config.split(Some(100)).is_none());
}

#[test]
fn split_returns_none_for_unknown_size() {
    let config = ChunkConfig::default();
    assert!(config.split(None).is_none());
}

#[test]
fn default_chunk_config() {
    let config = ChunkConfig::default();
    assert_eq!(config.chunk_count, 4);
    assert_eq!(config.min_chunk_size, ByteSize::mib(1));
}

#[test]
fn split_exact_division() {
    let config = ChunkConfig {
        chunk_count: 4,
        min_chunk_size: ByteSize::from_bytes(1),
    };
    let chunks = config.split(Some(400)).unwrap();
    assert_eq!(chunks.len(), 4);
    // Each chunk should be exactly 100 bytes
    for chunk in &chunks {
        assert_eq!(chunk.range.len(), 100);
    }
}

#[test]
fn split_with_remainder() {
    let config = ChunkConfig {
        chunk_count: 3,
        min_chunk_size: ByteSize::from_bytes(1),
    };
    let chunks = config.split(Some(100)).unwrap();
    assert_eq!(chunks.len(), 3);
    // 100 / 3 = 33 per chunk, remainder distributed to first chunks
    assert_eq!(chunks[0].range.len(), 34); // gets extra byte
    assert_eq!(chunks[1].range.len(), 33);
    assert_eq!(chunks[2].range.len(), 33);
    // Total should be 100
    let total: u64 = chunks.iter().map(|c| c.range.len()).sum();
    assert_eq!(total, 100);
}

#[test]
fn split_single_chunk() {
    let config = ChunkConfig {
        chunk_count: 1,
        min_chunk_size: ByteSize::from_bytes(1),
    };
    let chunks = config.split(Some(1000)).unwrap();
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].range.start, 0);
    assert_eq!(chunks[0].range.end, 999);
}
