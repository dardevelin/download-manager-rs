//! Configuration for the HTTP transport

use std::time::Duration;

/// Default HTTP request timeout
///
/// 30 seconds balances responsiveness with tolerance for
/// slow servers and large initial TLS handshakes.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Configuration options for [`HttpTransport`](crate::HttpTransport)
///
/// # Examples
///
/// ```
/// use download_manager_transport_http::HttpTransportConfig;
/// use std::time::Duration;
///
/// let mut config = HttpTransportConfig::default();
/// config.timeout = Some(Duration::from_secs(60));
/// config.user_agent = Some("my-app/1.0".to_string());
/// config.follow_redirects = false;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct HttpTransportConfig {
    /// Request timeout, defaults to 30 seconds
    pub timeout: Option<Duration>,
    /// Custom User-Agent header
    pub user_agent: Option<String>,
    /// Whether to follow HTTP redirects, defaults to `true`
    pub follow_redirects: bool,
}

impl HttpTransportConfig {
    /// Create a config with default values
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Default for HttpTransportConfig {
    fn default() -> Self {
        Self {
            timeout: Some(DEFAULT_TIMEOUT),
            user_agent: None,
            follow_redirects: true,
        }
    }
}
