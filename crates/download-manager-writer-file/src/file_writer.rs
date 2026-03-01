//! File system implementation of [`DownloadWriter`].

use std::fs::{File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use download_manager_core::traits::writer::DownloadWriter;

/// Writes downloaded data to a file on disk.
pub struct FileWriter {
    file: File,
    path: PathBuf,
}

impl FileWriter {
    /// Creates or truncates the file at `path` for writing.
    pub fn new(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = File::create(&path)?;
        Ok(Self { file, path })
    }

    /// Opens the file at `path` for appending, supporting download resume.
    pub fn open_append(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .append(true)
            .open(&path)?;
        Ok(Self { file, path })
    }

    /// Returns the path of the underlying file.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl std::fmt::Debug for FileWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileWriter")
            .field("path", &self.path)
            .finish()
    }
}

impl DownloadWriter for FileWriter {
    type Error = io::Error;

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
        std::io::Write::flush(&mut self.file)
    }

    fn finalize(&mut self) -> Result<(), Self::Error> {
        std::io::Write::flush(&mut self.file)?;
        self.file.sync_data()
    }

    fn current_size(&self) -> Result<u64, Self::Error> {
        Ok(self.file.metadata()?.len())
    }
}
