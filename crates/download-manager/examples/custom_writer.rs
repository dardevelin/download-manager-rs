//! Implementing `DownloadWriter` for an in-memory buffer.
//!
//! This shows how to plug a custom output destination into the download
//! pipeline. The manager doesn't use the writer directly yet (executors are
//! stubs), but the trait implementation is fully functional.

use download_manager::DownloadWriter;
use std::fmt;

/// A simple in-memory writer that collects downloaded bytes into a `Vec<u8>`.
struct MemoryWriter {
    buf: Vec<u8>,
}

impl MemoryWriter {
    fn new() -> Self {
        Self { buf: Vec::new() }
    }

    fn data(&self) -> &[u8] {
        &self.buf
    }
}

#[derive(Debug)]
struct MemoryWriterError(String);

impl fmt::Display for MemoryWriterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MemoryWriterError: {}", self.0)
    }
}

impl DownloadWriter for MemoryWriter {
    type Error = MemoryWriterError;

    #[expect(
        clippy::cast_possible_truncation,
        reason = "example code targeting 64-bit; offset fits in usize"
    )]
    fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), Self::Error> {
        let end = offset as usize + data.len();
        if self.buf.len() < end {
            self.buf.resize(end, 0);
        }
        self.buf[offset as usize..end].copy_from_slice(data);
        Ok(())
    }

    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        self.buf.extend_from_slice(data);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        // No-op for in-memory buffer.
        Ok(())
    }

    fn finalize(&mut self) -> Result<(), Self::Error> {
        // No-op for in-memory buffer.
        Ok(())
    }

    fn current_size(&self) -> Result<u64, Self::Error> {
        Ok(self.buf.len() as u64)
    }
}

fn main() {
    let mut writer = MemoryWriter::new();

    // Simulate sequential writes.
    writer.write(b"Hello, ").unwrap();
    writer.write(b"world!").unwrap();

    // Simulate a random-access write (as used by chunked downloads).
    writer.write_at(7, b"Rust!!").unwrap();

    writer.flush().unwrap();
    writer.finalize().unwrap();

    println!("Buffer size: {} bytes", writer.current_size().unwrap());
    println!(
        "Contents: {:?}",
        std::str::from_utf8(writer.data()).unwrap()
    );
}
