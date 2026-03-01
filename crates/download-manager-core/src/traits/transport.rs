//! Transport trait for pluggable protocol support.
//!
//! Implement [`Transport`] to add support for a new protocol (e.g., FTP, S3).
//! The download manager selects a transport based on the URL scheme.

use core::future::Future;
use core::pin::Pin;

use crate::types::byte_range::ByteRange;

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;
#[cfg(feature = "alloc")]
use crate::types::request::DownloadRequest;

/// Metadata returned by a transport alongside the data stream.
#[cfg(feature = "alloc")]
#[derive(Debug, Clone)]
pub struct TransportMeta {
    /// Total content length, if known.
    pub content_length: Option<u64>,
    /// Suggested filename from the server (e.g. Content-Disposition).
    pub suggested_filename: Option<alloc::string::String>,
    /// Content type (e.g. "application/octet-stream").
    pub content_type: Option<alloc::string::String>,
}

/// A pluggable download transport (HTTP, FTP, S3, etc.).
///
/// Transport implementations handle fetching data from a specific protocol.
/// Each transport declares which URL schemes it supports and whether it can
/// handle byte-range requests (needed for chunked/resumable downloads).
///
/// The `Stream` associated type represents the byte stream returned by `fetch`.
/// Concrete types (e.g., `Pin<Box<dyn Stream<Item = Result<Bytes, E>>>>`) are
/// defined by each transport implementation.
pub trait Transport: Send + Sync {
    /// The error type returned by this transport.
    type Error: core::fmt::Display + Send + Sync + 'static;

    /// The byte stream type returned by [`fetch`](Self::fetch).
    type Stream: Send;

    /// Which URL schemes this transport handles (e.g., `["http", "https"]`).
    fn supported_schemes(&self) -> &[&str];

    /// Whether this transport supports byte-range requests.
    ///
    /// Chunked and resumable downloads require this capability.
    fn supports_range_requests(&self) -> bool;

    /// Fetch data for the given request, optionally for a specific byte range.
    ///
    /// Returns transport metadata and a byte stream.
    #[cfg(feature = "alloc")]
    fn fetch(
        &self,
        request: &DownloadRequest,
        range: Option<ByteRange>,
    ) -> Pin<Box<dyn Future<Output = Result<(TransportMeta, Self::Stream), Self::Error>> + Send + '_>>;

    /// Query the total content length of the resource without downloading it.
    #[cfg(feature = "alloc")]
    fn content_length(
        &self,
        request: &DownloadRequest,
    ) -> Pin<Box<dyn Future<Output = Result<Option<u64>, Self::Error>> + Send + '_>>;
}
