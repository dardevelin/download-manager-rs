//! HTTP transport implementation for download-manager-rs

pub mod config;
pub mod range;

use std::future::Future;
use std::pin::Pin;

use bytes::Bytes;
use futures_core::Stream;
use reqwest::Client;

use download_manager_core::traits::transport::{Transport, TransportMeta};
use download_manager_core::types::byte_range::ByteRange;
use download_manager_core::types::request::DownloadRequest;

#[doc(inline)]
pub use config::HttpTransportConfig;

/// Errors produced by [`HttpTransport`]
///
/// This is an opaque struct — callers inspect errors via `is_*()` methods
/// rather than matching on variants directly. This preserves semver
/// compatibility when new failure modes are added internally.
#[non_exhaustive]
pub struct HttpTransportError {
    kind: HttpTransportErrorKind,
    backtrace: std::backtrace::Backtrace,
}

enum HttpTransportErrorKind {
    Reqwest(reqwest::Error),
    Status(reqwest::StatusCode),
}

impl HttpTransportError {
    /// Create an error from an HTTP status code
    pub(crate) fn status(code: reqwest::StatusCode) -> Self {
        Self {
            kind: HttpTransportErrorKind::Status(code),
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    /// Returns `true` if the error originated from the `reqwest` client
    #[must_use]
    pub fn is_reqwest(&self) -> bool {
        matches!(self.kind, HttpTransportErrorKind::Reqwest(_))
    }

    /// Returns `true` if the server returned a non-success HTTP status
    #[must_use]
    pub fn is_status(&self) -> bool {
        matches!(self.kind, HttpTransportErrorKind::Status(_))
    }

    /// If this is a status error, return the HTTP status code
    #[must_use]
    pub fn status_code(&self) -> Option<u16> {
        match &self.kind {
            HttpTransportErrorKind::Status(code) => Some(code.as_u16()),
            HttpTransportErrorKind::Reqwest(_) => None,
        }
    }

    /// Returns the backtrace captured when this error was created
    pub fn backtrace(&self) -> &std::backtrace::Backtrace {
        &self.backtrace
    }
}

impl std::fmt::Debug for HttpTransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("HttpTransportError");
        match &self.kind {
            HttpTransportErrorKind::Reqwest(e) => {
                s.field("kind", &"Reqwest")
                    .field("error", &format_args!("{e}"));
            }
            HttpTransportErrorKind::Status(code) => {
                s.field("kind", &"Status").field("code", code);
            }
        }
        s.finish_non_exhaustive()
    }
}

impl std::fmt::Display for HttpTransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            HttpTransportErrorKind::Reqwest(e) => write!(f, "HTTP transport error: {e}"),
            HttpTransportErrorKind::Status(code) => write!(f, "HTTP status error: {code}"),
        }
    }
}

impl std::error::Error for HttpTransportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            HttpTransportErrorKind::Reqwest(e) => Some(e),
            HttpTransportErrorKind::Status(_) => None,
        }
    }
}

impl From<reqwest::Error> for HttpTransportError {
    fn from(err: reqwest::Error) -> Self {
        Self {
            kind: HttpTransportErrorKind::Reqwest(err),
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }
}

/// Lossy clone: `Reqwest` errors are converted to status errors
impl Clone for HttpTransportError {
    fn clone(&self) -> Self {
        Self {
            kind: match &self.kind {
                HttpTransportErrorKind::Reqwest(e) => HttpTransportErrorKind::Status(
                    e.status()
                        .unwrap_or(reqwest::StatusCode::INTERNAL_SERVER_ERROR),
                ),
                HttpTransportErrorKind::Status(code) => HttpTransportErrorKind::Status(*code),
            },
            backtrace: std::backtrace::Backtrace::disabled(),
        }
    }
}

/// Discriminant-based comparison; variant payloads are not compared
impl PartialEq for HttpTransportError {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(&self.kind) == core::mem::discriminant(&other.kind)
    }
}

/// HTTP(S) transport backed by [`reqwest`]
///
/// **Note:** `Default` is intentionally not implemented for this type because
/// constructing a [`reqwest::Client`] is fallible (it may fail due to TLS
/// backend initialization errors), and `Default::default()` cannot return a
/// `Result`. Use [`HttpTransport::new()`] instead.
///
/// # Clone
///
/// Cloning is cheap — the underlying connection pool is shared via
/// reference counting.
#[derive(Debug, Clone)]
pub struct HttpTransport {
    client: Client,
}

impl HttpTransport {
    /// Create a new `HttpTransport` with default settings
    ///
    /// # Errors
    ///
    /// Returns [`HttpTransportError`] if the underlying HTTP client cannot be
    /// constructed (e.g., TLS backend initialization failure)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use download_manager_transport_http::HttpTransport;
    ///
    /// let transport = HttpTransport::new().expect("failed to build HTTP client");
    /// ```
    pub fn new() -> Result<Self, HttpTransportError> {
        Self::with_config(HttpTransportConfig::default())
    }

    /// Create a new `HttpTransport` from the given configuration
    ///
    /// # Errors
    ///
    /// Returns [`HttpTransportError`] if the HTTP client cannot be built with
    /// the given configuration
    #[expect(
        clippy::needless_pass_by_value,
        reason = "config is consumed during client construction"
    )]
    pub fn with_config(config: HttpTransportConfig) -> Result<Self, HttpTransportError> {
        let mut builder = Client::builder().redirect(if config.follow_redirects {
            reqwest::redirect::Policy::default()
        } else {
            reqwest::redirect::Policy::none()
        });

        if let Some(timeout) = config.timeout {
            builder = builder.timeout(timeout);
        }

        if let Some(ref ua) = config.user_agent {
            builder = builder.user_agent(ua);
        }

        let client = builder.build()?;
        Ok(Self { client })
    }

    /// Create a new `HttpTransport` wrapping an existing [`reqwest::Client`]
    #[must_use]
    pub fn with_client(client: Client) -> Self {
        Self { client }
    }
}

impl Transport for HttpTransport {
    type Error = HttpTransportError;
    type Stream = Pin<Box<dyn Stream<Item = Result<Vec<u8>, HttpTransportError>> + Send>>;

    fn supported_schemes(&self) -> &[&str] {
        &["http", "https"]
    }

    fn supports_range_requests(&self) -> bool {
        true
    }

    fn fetch(
        &self,
        request: &DownloadRequest,
        range: Option<ByteRange>,
    ) -> Pin<Box<dyn Future<Output = Result<(TransportMeta, Self::Stream), Self::Error>> + Send + '_>>
    {
        let url = request.url().to_owned();
        let headers = request.headers().clone();

        Box::pin(async move {
            let mut req = self.client.get(&url);

            for (key, value) in &headers {
                req = req.header(key.as_str(), value.as_str());
            }

            if let Some(ref r) = range {
                req = req.header(reqwest::header::RANGE, range::range_header_value(r));
            }

            let response = req.send().await?;

            if !response.status().is_success() {
                return Err(HttpTransportError::status(response.status()));
            }

            let content_length = response.content_length();

            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(std::string::ToString::to_string);

            let suggested_filename = response
                .headers()
                .get(reqwest::header::CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok())
                .and_then(range::parse_content_disposition_filename);

            let meta = TransportMeta::new(content_length, suggested_filename, content_type);

            let byte_stream = response.bytes_stream();
            let mapped: Pin<Box<dyn Stream<Item = Result<Vec<u8>, HttpTransportError>> + Send>> =
                Box::pin(ByteStreamAdapter {
                    inner: Box::pin(byte_stream),
                });

            Ok((meta, mapped))
        })
    }

    fn content_length(
        &self,
        request: &DownloadRequest,
    ) -> Pin<Box<dyn Future<Output = Result<Option<u64>, Self::Error>> + Send + '_>> {
        let url = request.url().to_owned();
        let headers = request.headers().clone();

        Box::pin(async move {
            let mut req = self.client.head(&url);

            for (key, value) in &headers {
                req = req.header(key.as_str(), value.as_str());
            }

            let response = req.send().await?;

            if !response.status().is_success() {
                return Err(HttpTransportError::status(response.status()));
            }

            Ok(response.content_length())
        })
    }
}

use std::task::{Context, Poll};

/// Adapter that maps a `reqwest` byte stream to `Result<Vec<u8>, HttpTransportError>`
///
/// Each incoming `Bytes` chunk is copied into a `Vec<u8>` via `.to_vec()`.
/// This is an unavoidable allocation+copy as long as the `Transport` trait's
/// `Stream` item type is `Vec<u8>`.  A future optimization should change the
/// trait's associated `Stream` item to use `Bytes` directly, eliminating the
/// copy.
struct ByteStreamAdapter {
    inner: Pin<Box<dyn Stream<Item = Result<Bytes, reqwest::Error>> + Send>>,
}

impl std::fmt::Debug for ByteStreamAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ByteStreamAdapter").finish_non_exhaustive()
    }
}

impl Stream for ByteStreamAdapter {
    type Item = Result<Vec<u8>, HttpTransportError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.inner.as_mut().poll_next(cx).map(|opt| {
            // PERF: Bytes->Vec<u8> copy; remove when Transport trait uses Bytes directly.
            opt.map(|res| res.map(|b| b.to_vec()).map_err(HttpTransportError::from))
        })
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<HttpTransport>();
    assert_send_sync::<HttpTransportError>();
};
