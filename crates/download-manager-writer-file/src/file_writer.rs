//! File system implementation of [`DownloadWriter`]

use std::fs::{File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use download_manager_core::traits::writer::DownloadWriter;

// ── FileWriterError ─────────────────────────────────────────────────────

/// Errors produced by [`FileWriter`] operations
///
/// This is an opaque struct — callers inspect errors via `is_*()` methods
/// rather than matching on variants directly.
#[non_exhaustive]
pub struct FileWriterError {
    kind: FileWriterErrorKind,
    backtrace: std::backtrace::Backtrace,
}

enum FileWriterErrorKind {
    Io(io::Error),
}

impl FileWriterError {
    fn new(kind: FileWriterErrorKind) -> Self {
        Self {
            kind,
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    /// Returns `true` if this is an I/O error
    #[must_use]
    pub fn is_io(&self) -> bool {
        matches!(self.kind, FileWriterErrorKind::Io(_))
    }

    /// If this is an I/O error, return a reference to the underlying [`io::Error`]
    #[must_use]
    pub fn io_error(&self) -> Option<&io::Error> {
        match &self.kind {
            FileWriterErrorKind::Io(e) => Some(e),
        }
    }

    /// Returns the backtrace captured when this error was created
    pub fn backtrace(&self) -> &std::backtrace::Backtrace {
        &self.backtrace
    }
}

impl std::fmt::Display for FileWriterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            FileWriterErrorKind::Io(e) => write!(f, "file writer I/O error: {e}"),
        }
    }
}

impl std::fmt::Debug for FileWriterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("FileWriterError");
        match &self.kind {
            FileWriterErrorKind::Io(e) => {
                s.field("kind", &"Io").field("error", &format_args!("{e}"));
            }
        }
        s.finish_non_exhaustive()
    }
}

impl std::error::Error for FileWriterError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            FileWriterErrorKind::Io(e) => Some(e),
        }
    }
}

impl From<io::Error> for FileWriterError {
    fn from(err: io::Error) -> Self {
        Self::new(FileWriterErrorKind::Io(err))
    }
}

/// Discriminant-based comparison; variant payloads are not compared
impl PartialEq for FileWriterError {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(&self.kind) == core::mem::discriminant(&other.kind)
    }
}

impl Eq for FileWriterError {}

/// Lossy clone: I/O error details may not be fully preserved
///
/// The cloned value carries a disabled backtrace and the underlying
/// [`io::Error`] is reconstructed from its `kind()` and `to_string()`
impl Clone for FileWriterError {
    fn clone(&self) -> Self {
        Self {
            kind: match &self.kind {
                FileWriterErrorKind::Io(e) => {
                    FileWriterErrorKind::Io(io::Error::new(e.kind(), e.to_string()))
                }
            },
            backtrace: std::backtrace::Backtrace::disabled(),
        }
    }
}

// ── FileWriter ──────────────────────────────────────────────────────────

/// Writes downloaded data to a file on disk
pub struct FileWriter {
    file: File,
    path: PathBuf,
}

impl FileWriter {
    /// Creates or truncates the file at `path` for writing
    ///
    /// # Errors
    ///
    /// Returns [`FileWriterError`] if the file cannot be created or opened.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use download_manager_writer_file::FileWriter;
    ///
    /// let writer = FileWriter::new("output.dat").expect("failed to create file");
    /// ```
    pub fn new(path: impl AsRef<Path>) -> Result<Self, FileWriterError> {
        let path = path.as_ref().to_path_buf();
        let file = File::create(&path)?;
        Ok(Self { file, path })
    }

    /// Opens the file at `path` for appending, supporting download resume
    ///
    /// The file is opened in read-write mode and the cursor is positioned
    /// at the end. Unlike `O_APPEND`, subsequent `write_at()` calls will
    /// correctly seek to the requested offset.
    ///
    /// # Errors
    ///
    /// Returns [`FileWriterError`] if the file cannot be opened for appending.
    pub fn open_append(path: impl AsRef<Path>) -> Result<Self, FileWriterError> {
        let path = path.as_ref().to_path_buf();
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)?;
        // Position at end for sequential writes, but without O_APPEND
        // so that write_at() can seek to arbitrary offsets.
        file.seek(SeekFrom::End(0))?;
        Ok(Self { file, path })
    }

    /// Returns the path of the underlying file
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl std::fmt::Debug for FileWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileWriter")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl DownloadWriter for FileWriter {
    type Error = FileWriterError;

    fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), Self::Error> {
        self.file.seek(SeekFrom::Start(offset))?;
        self.file.write_all(data)?;
        Ok(())
    }

    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        self.file.write_all(data)?;
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        std::io::Write::flush(&mut self.file)?;
        Ok(())
    }

    fn finalize(&mut self) -> Result<(), Self::Error> {
        std::io::Write::flush(&mut self.file)?;
        self.file.sync_data()?;
        Ok(())
    }

    fn current_size(&self) -> Result<u64, Self::Error> {
        Ok(self.file.metadata()?.len())
    }
}

// ── Static assertions ───────────────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<FileWriter>();
    assert_send_sync::<FileWriterError>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_empty_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        let writer = FileWriter::new(&path).unwrap();
        assert_eq!(writer.current_size().unwrap(), 0);
    }

    #[test]
    fn write_appends_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        let mut writer = FileWriter::new(&path).unwrap();
        writer.write(b"hello").unwrap();
        writer.write(b" world").unwrap();
        writer.flush().unwrap();

        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "hello world");
    }

    #[test]
    fn write_at_seeks_and_writes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        let mut writer = FileWriter::new(&path).unwrap();
        writer.write(b"AAAAAAAAAA").unwrap(); // 10 bytes of A
        writer.write_at(5, b"BBBBB").unwrap(); // overwrite last 5 with B
        writer.flush().unwrap();

        let contents = std::fs::read(&path).unwrap();
        assert_eq!(&contents, b"AAAAABBBBB");
    }

    #[test]
    fn open_append_preserves_existing_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        std::fs::write(&path, b"existing").unwrap();

        let mut writer = FileWriter::open_append(&path).unwrap();
        writer.write(b" appended").unwrap();
        writer.flush().unwrap();

        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "existing appended");
    }

    #[test]
    fn open_append_write_at_works() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        std::fs::write(&path, b"0123456789").unwrap();

        let mut writer = FileWriter::open_append(&path).unwrap();
        writer.write_at(5, b"XXXXX").unwrap();
        writer.flush().unwrap();

        let contents = std::fs::read(&path).unwrap();
        assert_eq!(&contents, b"01234XXXXX");
    }

    #[test]
    fn finalize_syncs_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        let mut writer = FileWriter::new(&path).unwrap();
        writer.write(b"data").unwrap();
        writer.finalize().unwrap();
        assert_eq!(writer.current_size().unwrap(), 4);
    }

    #[test]
    fn path_returns_correct_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.bin");
        let writer = FileWriter::new(&path).unwrap();
        assert_eq!(writer.path(), path);
    }

    #[test]
    fn new_fails_on_invalid_path() {
        FileWriter::new("/nonexistent/dir/file.bin").unwrap_err();
    }
}
