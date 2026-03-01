//! Writer trait for pluggable output destinations.
//!
//! Implement [`DownloadWriter`] to control where bytes land — a file, an
//! in-memory buffer, a network socket, or any custom sink.

/// Output sink for downloaded data.
///
/// Implementations control where downloaded bytes are written — to a file,
/// in-memory buffer, network socket, or any custom destination.
pub trait DownloadWriter: Send {
    /// The error type returned by writer operations.
    type Error: core::fmt::Display + Send + 'static;

    /// Write a chunk of data at a specific byte offset.
    ///
    /// Use this method for parallel/chunked downloads where each chunk is
    /// written to a known position. The implementation must support
    /// random-access writes (e.g., seek + write on a file).
    fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), Self::Error>;

    /// Append data sequentially to the end of the output.
    ///
    /// Use this method for simple, single-stream downloads where data
    /// arrives in order. Implementations may simply forward to an
    /// underlying `Write` implementation.
    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error>;

    /// Flush any buffered data to the underlying destination.
    fn flush(&mut self) -> Result<(), Self::Error>;

    /// Finalize the output (close file handles, seal buffers, etc.).
    fn finalize(&mut self) -> Result<(), Self::Error>;

    /// Current size of data written so far (for resume support).
    fn current_size(&self) -> Result<u64, Self::Error>;
}
