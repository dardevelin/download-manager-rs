//! Transport trait for pluggable protocol support.
//!
//! Implement [`Transport`] to add support for a new protocol (e.g., FTP, S3).
//! The download manager selects a transport based on the URL scheme.

#[cfg(feature = "alloc")]
use core::future::Future;
#[cfg(feature = "alloc")]
use core::pin::Pin;

use crate::types::byte_range::ByteRange;

#[cfg(feature = "alloc")]
use crate::types::request::DownloadRequest;
#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;

/// Metadata returned by a transport alongside the data stream.
#[non_exhaustive]
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransportMeta {
    /// Total content length, if known.
    pub content_length: Option<u64>,
    /// Suggested filename from the server (e.g. Content-Disposition).
    pub suggested_filename: Option<alloc::string::String>,
    /// Content type (e.g. "application/octet-stream").
    pub content_type: Option<alloc::string::String>,
}

#[cfg(feature = "alloc")]
impl core::fmt::Display for TransportMeta {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "TransportMeta {{ content_length: ")?;
        match self.content_length {
            Some(cl) => write!(f, "{cl}")?,
            None => f.write_str("none")?,
        }
        write!(f, ", suggested_filename: ")?;
        match self.suggested_filename.as_deref() {
            Some(name) => write!(f, "{name}")?,
            None => f.write_str("none")?,
        }
        write!(f, ", content_type: ")?;
        match self.content_type.as_deref() {
            Some(ct) => write!(f, "{ct}")?,
            None => f.write_str("none")?,
        }
        write!(f, " }}")
    }
}

#[cfg(feature = "alloc")]
impl TransportMeta {
    /// Creates new transport metadata
    #[must_use]
    pub fn new(
        content_length: Option<u64>,
        suggested_filename: Option<alloc::string::String>,
        content_type: Option<alloc::string::String>,
    ) -> Self {
        Self {
            content_length,
            suggested_filename,
            content_type,
        }
    }
}

/// A pluggable download transport (HTTP, FTP, S3, etc.)
///
/// Transport implementations handle fetching data from a specific protocol.
/// Each transport declares which URL schemes it supports and whether it can
/// handle byte-range requests (needed for chunked/resumable downloads).
///
/// The `Stream` associated type represents the byte stream returned by `fetch`.
/// Concrete types (e.g., `Pin<Box<dyn Stream<Item = Result<Bytes, E>>>>`) are
/// defined by each transport implementation.
///
/// # Object Safety
///
/// This trait is **not** object-safe due to associated types (`Error`, `Stream`).
/// Use static dispatch (generics) when composing transports.
///
/// # Examples
///
/// ```ignore
/// use download_manager_core::traits::transport::Transport;
/// // See the http transport crate for a full implementation
/// ```
pub trait Transport: Send + Sync {
    /// The error type returned by this transport.
    type Error: core::fmt::Display + Send + Sync + 'static;

    /// The byte stream type returned by [`fetch`](Self::fetch).
    type Stream: Send;

    /// Which URL schemes this transport handles (e.g., `["http", "https"]`)
    #[must_use]
    fn supported_schemes(&self) -> &[&str];

    /// Whether this transport supports byte-range requests
    ///
    /// Chunked and resumable downloads require this capability.
    #[must_use]
    fn supports_range_requests(&self) -> bool;

    /// Fetch data for the given request, optionally for a specific byte range
    ///
    /// Returns transport metadata and a byte stream.
    #[cfg(feature = "alloc")]
    #[expect(
        clippy::type_complexity,
        reason = "Pin<Box<dyn Future>> required for object-safe async at MSRV 1.75"
    )]
    fn fetch(
        &self,
        request: &DownloadRequest,
        range: Option<ByteRange>,
    ) -> Pin<Box<dyn Future<Output = Result<(TransportMeta, Self::Stream), Self::Error>> + Send + '_>>;

    /// Query the total content length of the resource without downloading it
    #[cfg(feature = "alloc")]
    #[expect(
        clippy::type_complexity,
        reason = "Pin<Box<dyn Future>> required for object-safe async at MSRV 1.75"
    )]
    fn content_length(
        &self,
        request: &DownloadRequest,
    ) -> Pin<Box<dyn Future<Output = Result<Option<u64>, Self::Error>> + Send + '_>>;
}

// ── Send + Sync assertion ───────────────────────────────────────────

#[cfg(feature = "alloc")]
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TransportMeta>();
};
