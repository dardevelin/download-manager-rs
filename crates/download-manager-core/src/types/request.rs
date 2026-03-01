//! Download request types.

use core::fmt;

#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;
#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::string::String;

// ── UrlValidationError ──────────────────────────────────────────────

/// Error returned when a URL fails structural validation
///
/// This is an opaque struct — callers inspect errors via `is_*()` methods
/// rather than matching on variants directly.  This preserves semver
/// compatibility when new validation checks are added internally.
#[non_exhaustive]
pub struct UrlValidationError {
    kind: UrlValidationErrorKind,
    #[cfg(feature = "std")]
    backtrace: std::backtrace::Backtrace,
}

/// Private validation error kinds — not part of the public API
#[derive(Clone)]
enum UrlValidationErrorKind {
    Empty,
    MissingScheme,
    EmptyScheme,
    EmptyAuthority,
}

impl UrlValidationError {
    // ── Constructors (crate-visible) ──

    /// Create an "empty URL" error
    pub(crate) fn empty() -> Self {
        Self {
            kind: UrlValidationErrorKind::Empty,
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    /// Create a "missing scheme" error
    pub(crate) fn missing_scheme() -> Self {
        Self {
            kind: UrlValidationErrorKind::MissingScheme,
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    /// Create an "empty scheme" error
    pub(crate) fn empty_scheme() -> Self {
        Self {
            kind: UrlValidationErrorKind::EmptyScheme,
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    /// Create an "empty authority" error
    pub(crate) fn empty_authority() -> Self {
        Self {
            kind: UrlValidationErrorKind::EmptyAuthority,
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    // ── Query methods ──

    /// Returns `true` if the URL was empty
    #[must_use]
    pub fn is_empty(&self) -> bool {
        matches!(self.kind, UrlValidationErrorKind::Empty)
    }

    /// Returns `true` if the URL had no `://` scheme separator
    #[must_use]
    pub fn is_missing_scheme(&self) -> bool {
        matches!(self.kind, UrlValidationErrorKind::MissingScheme)
    }

    /// Returns `true` if the scheme portion was empty (e.g. `"://host"`)
    #[must_use]
    pub fn is_empty_scheme(&self) -> bool {
        matches!(self.kind, UrlValidationErrorKind::EmptyScheme)
    }

    /// Returns `true` if the authority portion was empty (e.g. `"http://"`)
    #[must_use]
    pub fn is_empty_authority(&self) -> bool {
        matches!(self.kind, UrlValidationErrorKind::EmptyAuthority)
    }

    /// Returns the captured backtrace, if available
    #[cfg(feature = "std")]
    pub fn backtrace(&self) -> &std::backtrace::Backtrace {
        &self.backtrace
    }
}

impl fmt::Debug for UrlValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("UrlValidationError");
        match &self.kind {
            UrlValidationErrorKind::Empty => {
                s.field("kind", &"Empty");
            }
            UrlValidationErrorKind::MissingScheme => {
                s.field("kind", &"MissingScheme");
            }
            UrlValidationErrorKind::EmptyScheme => {
                s.field("kind", &"EmptyScheme");
            }
            UrlValidationErrorKind::EmptyAuthority => {
                s.field("kind", &"EmptyAuthority");
            }
        }
        s.finish_non_exhaustive()
    }
}

impl fmt::Display for UrlValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            UrlValidationErrorKind::Empty => write!(f, "URL is empty"),
            UrlValidationErrorKind::MissingScheme => {
                write!(f, "URL has no scheme separator (\"://\")")
            }
            UrlValidationErrorKind::EmptyScheme => write!(f, "URL has an empty scheme"),
            UrlValidationErrorKind::EmptyAuthority => write!(f, "URL has an empty authority"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for UrlValidationError {}

impl PartialEq for UrlValidationError {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(&self.kind) == core::mem::discriminant(&other.kind)
    }
}

impl Eq for UrlValidationError {}

impl Clone for UrlValidationError {
    fn clone(&self) -> Self {
        Self {
            kind: self.kind.clone(),
            #[cfg(feature = "std")]
            backtrace: std::backtrace::Backtrace::disabled(),
        }
    }
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<UrlValidationError>();
};

// ── DownloadRequest ─────────────────────────────────────────────────

/// A download request describing what to fetch
#[non_exhaustive]
#[derive(Debug, Clone)]
#[cfg(feature = "alloc")]
pub struct DownloadRequest {
    uri: String,
    headers: BTreeMap<String, String>,
}

#[cfg(feature = "alloc")]
impl DownloadRequest {
    /// Create a new request for the given URI
    ///
    /// # Errors
    ///
    /// Returns [`UrlValidationError`] if the URL is empty, missing a scheme
    /// separator (`://`), has an empty scheme, or has an empty authority.
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_core::types::request::DownloadRequest;
    ///
    /// let req = DownloadRequest::new("https://example.com/file.zip").unwrap();
    /// assert_eq!(req.url(), "https://example.com/file.zip");
    /// assert_eq!(req.scheme(), Some("https"));
    /// ```
    pub fn new(uri: impl Into<String>) -> Result<Self, UrlValidationError> {
        let uri = uri.into();
        if uri.is_empty() {
            return Err(UrlValidationError::empty());
        }
        let (scheme, authority) = uri
            .split_once("://")
            .ok_or_else(UrlValidationError::missing_scheme)?;
        if scheme.is_empty() {
            return Err(UrlValidationError::empty_scheme());
        }
        if authority.is_empty() {
            return Err(UrlValidationError::empty_authority());
        }
        Ok(Self {
            uri,
            headers: BTreeMap::new(),
        })
    }

    /// Return the full URL string
    #[must_use]
    pub fn url(&self) -> &str {
        &self.uri
    }

    /// Return the URL scheme (e.g., `"http"`, `"https"`, `"ftp"`), or `None`
    /// if the URI does not contain a `://` separator.
    #[must_use]
    pub fn scheme(&self) -> Option<&str> {
        self.uri.split_once("://").map(|(s, _)| s)
    }

    /// Add a header to the request (builder-style)
    #[must_use]
    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    /// Return the headers map
    #[must_use]
    pub fn headers(&self) -> &BTreeMap<String, String> {
        &self.headers
    }
}

// ── Send + Sync assertion for DownloadRequest ───────────────────────

#[cfg(feature = "alloc")]
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DownloadRequest>();
};
