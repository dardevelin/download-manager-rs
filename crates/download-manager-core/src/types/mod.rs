//! Core data types for the download manager.
//!
//! # Submodules
//!
//! - [`id`] — opaque [`DownloadId`](id::DownloadId) newtype used to identify downloads.
//! - [`byte_size`] — [`ByteSize`](byte_size::ByteSize) newtype for expressing data quantities.
//! - [`byte_range`] — byte range type for partial/chunked transfers.
//! - [`request`] — [`DownloadRequest`](request::DownloadRequest) builder for transport parameters.
//! - [`progress`] — progress snapshots and streaming events.
//! - [`status`] — [`DownloadStatus`](status::DownloadStatus) lifecycle states.
//! - [`priority`] — [`Priority`](priority::Priority) levels for queue scheduling.
//! - [`checksum`] — integrity verification algorithm descriptors.
//! - [`policy`] — retry, conflict, and buffer strategy policy types.
//! - [`error`] — canonical [`DownloadError`](error::DownloadError) and [`DownloadResult`](error::DownloadResult).

pub mod id;
pub mod byte_size;
pub mod byte_range;
pub mod request;
pub mod progress;
pub mod status;
pub mod priority;
pub mod checksum;
pub mod policy;
pub mod error;
