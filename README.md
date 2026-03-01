# download-manager-rs

[![Crates.io](https://img.shields.io/crates/v/download-manager.svg)](https://crates.io/crates/download-manager)
[![docs.rs](https://docs.rs/download-manager/badge.svg)](https://docs.rs/download-manager)
[![CI](https://github.com/dardevelin/download-manager-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/dardevelin/download-manager-rs/actions)
[![License](https://img.shields.io/crates/l/download-manager.svg)](LICENSE)

A flexible, extensible download manager for Rust. Built around pluggable
transports, writers, and policies, it supports concurrent downloads with
priority scheduling, chunked transfers, integrity verification, bandwidth
throttling, and progress reporting — all behind a clean builder API.

## Features

- **Pluggable transports** — HTTP out of the box; bring your own FTP, S3, or
  custom protocol via the `Transport` trait.
- **Pluggable writers** — write to files, memory buffers, or any custom
  destination via the `DownloadWriter` trait.
- **Priority queue** — downloads are scheduled by priority with FIFO tie-breaking.
- **Concurrency control** — configurable maximum concurrent downloads.
- **Chunked / parallel downloads** — split large files into byte-range chunks.
- **Resumable downloads** — resume from where you left off after interruption.
- **Integrity verification** — MD5, SHA-256, SHA-512, or custom checksums.
- **Retry policies** — none, fixed delay, exponential backoff, or custom.
- **Conflict resolution** — skip, overwrite, rename, resume, error, or custom.
- **Bandwidth throttling** — global and per-download rate limits.
- **Progress reporting** — real-time progress snapshots with speed and ETA.
- **Cancellation** — cancel individual downloads, by tag, or all at once.
- **`no_std` core** — the `download-manager-core` crate compiles without `std`.

## Quick Start

```rust,no_run
use download_manager::DownloadManager;

#[tokio::main]
async fn main() {
    let manager = DownloadManager::new();

    let download = manager
        .download("https://example.com/file.zip")
        .to("/tmp/file.zip")
        .resumable(true);

    let handle = manager.submit(download).await.unwrap();

    // Poll progress
    println!("status: {:?}", handle.progress().status);

    // Wait for completion
    let result = handle.wait().await.unwrap();
    println!("downloaded {} bytes in {:?}", result.total_bytes, result.duration);
}
```

## Architecture

The workspace is organized into focused crates:

| Crate | Role |
|---|---|
| **`download-manager`** | Façade crate — public API, builder, queue, executors. |
| **`download-manager-core`** | Core traits (`Transport`, `DownloadWriter`, …) and types (`DownloadId`, `ByteSize`, …). `no_std`-compatible. |
| **`download-manager-transport-http`** | HTTP/HTTPS transport implementation. |
| **`download-manager-writer-file`** | File-system writer implementation. |
| **`download-manager-buffer`** | Buffer allocation strategies (fixed, pooled, ring). |
| **`download-manager-throttle`** | Bandwidth throttling. |
| **`download-manager-integrity`** | Checksum verification (MD5, SHA-256, SHA-512). |
| **`download-manager-retry`** | Retry policy execution. |
| **`download-manager-conflict`** | Conflict resolution logic. |
| **`download-manager-progress`** | Progress aggregation and reporting. |

## Configuration

Use the builder to configure the manager:

```rust,no_run
use download_manager::{
    DownloadManager, Strategy, RetryPolicy, ConflictPolicy,
    BufferStrategy, ByteSize,
};
use std::time::Duration;

let manager = DownloadManager::builder()
    .strategy(Strategy::Concurrent)
    .max_concurrent_downloads(8)
    .max_memory(ByteSize::mib(512))
    .global_bandwidth_limit(ByteSize::mib(10))
    .conflict_resolution(ConflictPolicy::Rename)
    .retry(RetryPolicy::exponential(3, Duration::from_secs(1)))
    .buffer_strategy(BufferStrategy::Pooled {
        chunk_size: 64 * 1024,
        pool_count: 32,
    })
    .build()
    .unwrap();
```

## Progress Reporting

Attach a progress callback to individual downloads:

```rust,no_run
use download_manager::DownloadManager;

# async fn example() {
let manager = DownloadManager::new();

let download = manager
    .download("https://example.com/large.bin")
    .to("/tmp/large.bin")
    .on_progress(|p| {
        if let Some(pct) = p.percentage() {
            println!("{:.1}% — {}", pct, p.speed_human_readable());
        }
    });

let handle = manager.submit(download).await.unwrap();
let _ = handle.wait().await;
# }
```

## Custom Transport

Implement the `Transport` trait to support new protocols:

```rust,ignore
use download_manager_core::traits::transport::{Transport, TransportMeta};
use download_manager_core::types::byte_range::ByteRange;
use download_manager_core::types::request::DownloadRequest;

struct FtpTransport;

impl Transport for FtpTransport {
    type Error = std::io::Error;
    type Stream = futures_core::stream::BoxStream<'static, Result<bytes::Bytes, Self::Error>>;

    fn supported_schemes(&self) -> &[&str] { &["ftp"] }
    fn supports_range_requests(&self) -> bool { false }

    async fn fetch(
        &self,
        request: &DownloadRequest,
        range: Option<ByteRange>,
    ) -> Result<(TransportMeta, Self::Stream), Self::Error> {
        todo!("FTP fetch implementation")
    }

    async fn content_length(
        &self,
        request: &DownloadRequest,
    ) -> Result<Option<u64>, Self::Error> {
        todo!("FTP content-length query")
    }
}
```

## Feature Flags

| Feature | Default | Description |
|---|---|---|
| `http` | ✅ | HTTP/HTTPS transport via `download-manager-transport-http` |
| `sha256` | ✅ | SHA-256 integrity verification |
| `file-writer` | ✅ | File-system download writer |
| `md5` | | MD5 integrity verification |
| `sha512` | | SHA-512 integrity verification |
| `pooled-buffer` | | Pre-allocated buffer pool strategy |
| `ring-buffer` | | Ring buffer strategy |
| `full` | | Enable all optional features |

## Minimum Supported Rust Version

Rust **1.75+** (edition 2021).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT License ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
