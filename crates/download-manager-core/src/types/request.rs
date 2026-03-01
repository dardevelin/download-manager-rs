//! Download request types.

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;

/// A download request describing what to fetch.
#[derive(Debug, Clone)]
#[cfg(feature = "alloc")]
pub struct DownloadRequest {
    uri: String,
    headers: BTreeMap<String, String>,
}

#[cfg(feature = "alloc")]
impl DownloadRequest {
    /// Create a new request for the given URI.
    pub fn new(uri: impl Into<String>) -> Self {
        Self {
            uri: uri.into(),
            headers: BTreeMap::new(),
        }
    }

    /// Return the full URL string.
    pub fn url(&self) -> &str {
        &self.uri
    }

    /// Return the URL scheme (e.g., `"http"`, `"https"`, `"ftp"`), or `None`
    /// if the URI does not contain a `://` separator.
    pub fn scheme(&self) -> Option<&str> {
        self.uri.split_once("://").map(|(s, _)| s)
    }

    /// Add a header to the request (builder-style).
    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    /// Return the headers map.
    pub fn headers(&self) -> &BTreeMap<String, String> {
        &self.headers
    }
}
