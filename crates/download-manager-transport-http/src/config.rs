//! Configuration for the HTTP transport.

use std::time::Duration;

/// Configuration options for [`HttpTransport`](crate::HttpTransport).
#[derive(Debug, Clone)]
pub struct HttpTransportConfig {
    /// Request timeout. Defaults to 30 seconds.
    pub timeout: Option<Duration>,
    /// Custom User-Agent header.
    pub user_agent: Option<String>,
    /// Whether to follow HTTP redirects. Defaults to `true`.
    pub follow_redirects: bool,
}

impl Default for HttpTransportConfig {
    fn default() -> Self {
        Self {
            timeout: Some(Duration::from_secs(30)),
            user_agent: None,
            follow_redirects: true,
        }
    }
}
