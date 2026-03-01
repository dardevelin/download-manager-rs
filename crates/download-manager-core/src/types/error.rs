//! Canonical error type for the download manager.

use core::fmt;

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;
#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::string::String;

/// Inner type for transport errors.
#[cfg(all(feature = "alloc", feature = "std"))]
type TransportErrorInner = Box<dyn std::error::Error + Send + Sync>;
#[cfg(all(feature = "alloc", not(feature = "std")))]
type TransportErrorInner = Box<dyn fmt::Display + Send + Sync>;

/// The canonical error type for all download manager operations.
///
/// This is an opaque struct — callers inspect errors via `is_*()` methods
/// rather than matching on variants directly.  This preserves semver
/// compatibility when new failure modes are added internally.
#[cfg(feature = "alloc")]
pub struct DownloadError {
    kind: ErrorKind,
    #[cfg(feature = "std")]
    backtrace: std::backtrace::Backtrace,
}

/// Private error kinds — not part of the public API.
#[cfg(feature = "alloc")]
enum ErrorKind {
    UnsupportedScheme(String),
    Transport(TransportErrorInner),
    Write(String),
    Cancelled,
    ExecutorDropped,
    Config(String),
    IntegrityMismatch,
    RetriesExhausted { attempts: u32, last_error: Box<DownloadError> },
    Skipped(String),
    QueueFull,
    QueueClosed,
}

#[cfg(feature = "alloc")]
impl DownloadError {
    // ── Constructors (crate-visible) ──

    fn new(kind: ErrorKind) -> Self {
        Self {
            kind,
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    /// Create an "unsupported scheme" error.
    pub fn unsupported_scheme(scheme: impl Into<String>) -> Self {
        Self::new(ErrorKind::UnsupportedScheme(scheme.into()))
    }

    /// Create a transport error.
    pub fn transport(err: impl Into<TransportErrorInner>) -> Self {
        Self::new(ErrorKind::Transport(err.into()))
    }

    /// Create a write error.
    pub fn write(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Write(msg.into()))
    }

    /// Create a cancellation error.
    pub fn cancelled() -> Self {
        Self::new(ErrorKind::Cancelled)
    }

    /// Create a configuration error.
    pub fn config(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Config(msg.into()))
    }

    /// Create an integrity mismatch error.
    pub fn integrity_mismatch() -> Self {
        Self::new(ErrorKind::IntegrityMismatch)
    }

    /// Create a retries-exhausted error.
    pub fn retries_exhausted(attempts: u32, last_error: DownloadError) -> Self {
        Self::new(ErrorKind::RetriesExhausted {
            attempts,
            last_error: Box::new(last_error),
        })
    }

    /// Create a "skipped" error.
    pub fn skipped(reason: impl Into<String>) -> Self {
        Self::new(ErrorKind::Skipped(reason.into()))
    }

    /// Create a "queue full" error.
    pub fn queue_full() -> Self {
        Self::new(ErrorKind::QueueFull)
    }

    /// Create a "queue closed" error.
    pub fn queue_closed() -> Self {
        Self::new(ErrorKind::QueueClosed)
    }

    /// Create an "executor dropped" error.
    ///
    /// Returned when the executor (or its result sender) is dropped before
    /// the download completes — distinct from explicit cancellation.
    pub fn executor_dropped() -> Self {
        Self::new(ErrorKind::ExecutorDropped)
    }

    // ── Query methods ──

    /// Returns `true` if no transport supports the URL scheme.
    pub fn is_unsupported_scheme(&self) -> bool {
        matches!(self.kind, ErrorKind::UnsupportedScheme(_))
    }

    /// Returns `true` if the underlying transport reported an error.
    pub fn is_transport(&self) -> bool {
        matches!(self.kind, ErrorKind::Transport(_))
    }

    /// Returns `true` if writing to the output destination failed.
    pub fn is_write(&self) -> bool {
        matches!(self.kind, ErrorKind::Write(_))
    }

    /// Returns `true` if the download was cancelled.
    pub fn is_cancelled(&self) -> bool {
        matches!(self.kind, ErrorKind::Cancelled)
    }

    /// Returns `true` if the error is a configuration problem.
    pub fn is_config(&self) -> bool {
        matches!(self.kind, ErrorKind::Config(_))
    }

    /// Returns `true` if integrity verification failed.
    pub fn is_integrity_mismatch(&self) -> bool {
        matches!(self.kind, ErrorKind::IntegrityMismatch)
    }

    /// Returns `true` if all retry attempts were exhausted.
    pub fn is_retries_exhausted(&self) -> bool {
        matches!(self.kind, ErrorKind::RetriesExhausted { .. })
    }

    /// Returns `true` if the download was skipped (e.g. conflict resolution).
    pub fn is_skipped(&self) -> bool {
        matches!(self.kind, ErrorKind::Skipped(_))
    }

    /// Returns `true` if the download queue is full.
    pub fn is_queue_full(&self) -> bool {
        matches!(self.kind, ErrorKind::QueueFull)
    }

    /// Returns `true` if the download queue has been closed.
    pub fn is_queue_closed(&self) -> bool {
        matches!(self.kind, ErrorKind::QueueClosed)
    }

    /// Returns `true` if the executor was dropped before completion.
    pub fn is_executor_dropped(&self) -> bool {
        matches!(self.kind, ErrorKind::ExecutorDropped)
    }

    /// If this is a retries-exhausted error, return the attempt count.
    pub fn retry_attempts(&self) -> Option<u32> {
        match &self.kind {
            ErrorKind::RetriesExhausted { attempts, .. } => Some(*attempts),
            _ => None,
        }
    }

    /// Returns the captured backtrace, if available.
    #[cfg(feature = "std")]
    pub fn backtrace(&self) -> &std::backtrace::Backtrace {
        &self.backtrace
    }
}

#[cfg(feature = "alloc")]
impl fmt::Debug for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("DownloadError");
        match &self.kind {
            ErrorKind::UnsupportedScheme(v) => { s.field("kind", &"UnsupportedScheme").field("scheme", v); }
            ErrorKind::Transport(e) => { s.field("kind", &"Transport").field("error", &format_args!("{e}")); }
            ErrorKind::Write(e) => { s.field("kind", &"Write").field("error", e); }
            ErrorKind::Cancelled => { s.field("kind", &"Cancelled"); }
            ErrorKind::ExecutorDropped => { s.field("kind", &"ExecutorDropped"); }
            ErrorKind::Config(v) => { s.field("kind", &"Config").field("detail", v); }
            ErrorKind::IntegrityMismatch => { s.field("kind", &"IntegrityMismatch"); }
            ErrorKind::RetriesExhausted { attempts, last_error } => {
                s.field("kind", &"RetriesExhausted").field("attempts", attempts).field("last_error", last_error);
            }
            ErrorKind::Skipped(v) => { s.field("kind", &"Skipped").field("reason", v); }
            ErrorKind::QueueFull => { s.field("kind", &"QueueFull"); }
            ErrorKind::QueueClosed => { s.field("kind", &"QueueClosed"); }
        }
        s.finish()
    }
}

#[cfg(feature = "alloc")]
impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::UnsupportedScheme(s) => write!(f, "no transport for scheme: {s}")?,
            ErrorKind::Transport(e) => write!(f, "transport error: {e}")?,
            ErrorKind::Write(e) => write!(f, "write error: {e}")?,
            ErrorKind::Cancelled => write!(f, "download cancelled")?,
            ErrorKind::ExecutorDropped => write!(f, "executor dropped before completion")?,
            ErrorKind::Config(s) => write!(f, "config error: {s}")?,
            ErrorKind::IntegrityMismatch => write!(f, "integrity verification failed")?,
            ErrorKind::RetriesExhausted { attempts, last_error } => {
                write!(f, "all {attempts} retry attempts exhausted: {last_error}")?;
            }
            ErrorKind::Skipped(s) => write!(f, "download skipped: {s}")?,
            ErrorKind::QueueFull => write!(f, "download queue is full")?,
            ErrorKind::QueueClosed => write!(f, "download queue is closed")?,
        }
        Ok(())
    }
}

#[cfg(all(feature = "alloc", feature = "std"))]
impl std::error::Error for DownloadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::Transport(e) => Some(e.as_ref()),
            ErrorKind::RetriesExhausted { last_error, .. } => Some(last_error.as_ref()),
            _ => None,
        }
    }
}

#[cfg(feature = "alloc")]
impl Clone for DownloadError {
    fn clone(&self) -> Self {
        Self {
            kind: match &self.kind {
                ErrorKind::UnsupportedScheme(s) => ErrorKind::UnsupportedScheme(s.clone()),
                ErrorKind::Transport(e) => {
                    ErrorKind::Transport(alloc::format!("{e}").into())
                }
                ErrorKind::Write(s) => ErrorKind::Write(s.clone()),
                ErrorKind::Cancelled => ErrorKind::Cancelled,
                ErrorKind::ExecutorDropped => ErrorKind::ExecutorDropped,
                ErrorKind::Config(s) => ErrorKind::Config(s.clone()),
                ErrorKind::IntegrityMismatch => ErrorKind::IntegrityMismatch,
                ErrorKind::RetriesExhausted { attempts, last_error } => {
                    ErrorKind::RetriesExhausted {
                        attempts: *attempts,
                        last_error: last_error.clone(),
                    }
                }
                ErrorKind::Skipped(s) => ErrorKind::Skipped(s.clone()),
                ErrorKind::QueueFull => ErrorKind::QueueFull,
                ErrorKind::QueueClosed => ErrorKind::QueueClosed,
            },
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::disabled(),
        }
    }
}

/// Convenience type alias.
#[cfg(feature = "alloc")]
pub type DownloadResult<T> = Result<T, DownloadError>;
