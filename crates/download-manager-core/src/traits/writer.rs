//! Writer trait for pluggable output destinations.
//!
//! Implement [`DownloadWriter`] to control where bytes land — a file, an
//! in-memory buffer, a network socket, or any custom sink.

/// Output sink for downloaded data
///
/// Implementations control where downloaded bytes are written — to a file,
/// in-memory buffer, network socket, or any custom destination
///
/// # Examples
///
/// ```
/// use download_manager_core::traits::writer::DownloadWriter;
/// use std::io;
///
/// struct MemoryWriter {
///     data: Vec<u8>,
/// }
///
/// impl DownloadWriter for MemoryWriter {
///     type Error = io::Error;
///
///     fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), Self::Error> {
///         let offset = offset as usize;
///         if offset + data.len() > self.data.len() {
///             self.data.resize(offset + data.len(), 0);
///         }
///         self.data[offset..offset + data.len()].copy_from_slice(data);
///         Ok(())
///     }
///
///     fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
///         self.data.extend_from_slice(data);
///         Ok(())
///     }
///
///     fn flush(&mut self) -> Result<(), Self::Error> {
///         Ok(())
///     }
///
///     fn finalize(&mut self) -> Result<(), Self::Error> {
///         Ok(())
///     }
///
///     fn current_size(&self) -> Result<u64, Self::Error> {
///         Ok(self.data.len() as u64)
///     }
/// }
/// ```
pub trait DownloadWriter: Send {
    /// The error type returned by writer operations.
    type Error: core::fmt::Display + Send + 'static;

    /// Write a chunk of data at a specific byte offset
    ///
    /// Use this method for parallel/chunked downloads where each chunk is
    /// written to a known position. The implementation must support
    /// random-access writes (e.g., seek + write on a file).
    ///
    /// # Errors
    ///
    /// Returns `Self::Error` if seeking to the offset or writing the data fails.
    fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), Self::Error>;

    /// Append data sequentially to the end of the output
    ///
    /// Use this method for simple, single-stream downloads where data
    /// arrives in order. Implementations may simply forward to an
    /// underlying `Write` implementation.
    ///
    /// # Errors
    ///
    /// Returns `Self::Error` if writing the data to the underlying destination fails.
    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error>;

    /// Flush any buffered data to the underlying destination
    ///
    /// # Errors
    ///
    /// Returns `Self::Error` if flushing buffered data to the destination fails.
    fn flush(&mut self) -> Result<(), Self::Error>;

    /// Finalize the output (close file handles, seal buffers, etc.)
    ///
    /// # Errors
    ///
    /// Returns `Self::Error` if closing or finalizing the output destination fails.
    fn finalize(&mut self) -> Result<(), Self::Error>;

    /// Current size of data written so far (for resume support)
    ///
    /// # Errors
    ///
    /// Returns `Self::Error` if querying the current written size fails.
    fn current_size(&self) -> Result<u64, Self::Error>;
}
