//! # download-manager
//!
//! A flexible, extensible download manager for Rust.
//!
//! This crate is the public façade — it re-exports the core traits and types
//! from [`download_manager_core`] and layers on the manager, builder, queue,
//! and executor infrastructure.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use download_manager::DownloadManager;
//!
//! #[tokio::main]
//! async fn main() {
//!     let manager = DownloadManager::new();
//!
//!     let download = manager
//!         .download("https://example.com/file.zip")
//!         .to("/tmp/file.zip");
//!
//!     let handle = manager.submit(download).await.unwrap();
//!     let result = handle.wait().await.unwrap();
//!     println!("downloaded {} bytes", result.total_bytes);
//! }
//! ```
//!
//! ## Architecture
//!
//! | Crate | Role |
//! |---|---|
//! | **`download-manager`** | Façade — public API, builder, queue, executors |
//! | **`download-manager-core`** | Core traits and types (`no_std`-compatible) |
//! | **`download-manager-transport-http`** | HTTP/HTTPS transport |
//! | **`download-manager-writer-file`** | File-system writer |
//! | **`download-manager-buffer`** | Buffer allocation strategies |
//! | **`download-manager-throttle`** | Bandwidth throttling |
//! | **`download-manager-integrity`** | Checksum verification |
//! | **`download-manager-retry`** | Retry policy execution |
//! | **`download-manager-conflict`** | Conflict resolution |
//! | **`download-manager-progress`** | Progress aggregation |
//!
//! ## Feature Flags
//!
//! | Feature | Default | Description |
//! |---|---|---|
//! | `http` | ✅ | HTTP/HTTPS transport |
//! | `sha256` | ✅ | SHA-256 integrity verification |
//! | `file-writer` | ✅ | File-system download writer |
//! | `md5` | | MD5 integrity verification |
//! | `sha512` | | SHA-512 integrity verification |
//! | `pooled-buffer` | | Pre-allocated buffer pool |
//! | `ring-buffer` | | Ring buffer strategy |
//! | `full` | | Enable all optional features |

mod builder;
mod cancellation;
mod chunk;
mod download_builder;
mod handle;
mod manager;
mod queue;
mod runtime;

#[doc(inline)]
pub use builder::DownloadManagerBuilder;
#[doc(inline)]
pub use cancellation::CancellationToken;
#[doc(inline)]
pub use chunk::{ChunkConfig, DownloadChunk};
#[doc(inline)]
pub use download_builder::DownloadBuilder;
#[doc(inline)]
pub use handle::{DownloadComplete, DownloadHandle};
#[doc(inline)]
pub use manager::DownloadManager;
#[doc(inline)]
pub use queue::{DownloadQueue, PriorityScheduler};
#[doc(inline)]
pub use runtime::{AsyncExecutor, ParallelExecutor, SyncExecutor};

// Re-export core types for convenience.
#[doc(inline)]
pub use download_manager_core::strategy::Strategy;
#[doc(inline)]
pub use download_manager_core::traits::allocator::BufferAllocator;
#[doc(inline)]
pub use download_manager_core::traits::conflict::ConflictResolver;
#[doc(inline)]
pub use download_manager_core::traits::integrity::IntegrityVerifier;
#[doc(inline)]
pub use download_manager_core::traits::progress::ProgressObserver;
#[doc(inline)]
pub use download_manager_core::traits::scheduler::DownloadScheduler;
#[doc(inline)]
pub use download_manager_core::traits::throttle::BandwidthThrottle;
#[doc(inline)]
pub use download_manager_core::traits::transport::Transport;
#[doc(inline)]
pub use download_manager_core::traits::writer::DownloadWriter;
#[doc(inline)]
pub use download_manager_core::types::byte_range::ByteRange;
#[doc(inline)]
pub use download_manager_core::types::byte_size::ByteSize;
#[doc(inline)]
pub use download_manager_core::types::checksum::Checksum;
#[doc(inline)]
pub use download_manager_core::types::error::{DownloadError, DownloadResult};
#[doc(inline)]
pub use download_manager_core::types::id::DownloadId;
#[doc(inline)]
pub use download_manager_core::types::policy::{BufferStrategy, ConflictPolicy, RetryPolicy};
#[doc(inline)]
pub use download_manager_core::types::priority::Priority;
#[doc(inline)]
pub use download_manager_core::types::progress::{ChunkProgress, DownloadProgress, ProgressEvent};
#[doc(inline)]
pub use download_manager_core::types::request::DownloadRequest;
#[doc(inline)]
pub use download_manager_core::types::status::DownloadStatus;

#[cfg(feature = "file-writer")]
#[doc(inline)]
pub use download_manager_writer_file::FileWriterError;

#[cfg(any(feature = "md5", feature = "sha256", feature = "sha512"))]
#[doc(inline)]
pub use download_manager_integrity::HexDecodeError;
