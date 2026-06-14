//! Parsing of `trino+https://user:pass@host:port/catalog[/schema]?verify=false`
//! connection URIs.
//!
//! Trustino accepts the same URI scheme as `pl.read_database_uri`, so switching
//! from ConnectorX is a one-line import change.

use crate::error::{Result, TrinoError};
use crate::http::{AuthMethod, TlsVerification};

/// A parsed Trino connection configuration.
#[derive(Debug, Clone)]
pub struct ConnectionConfig {
    /// Host name of the Trino coordinator.
    pub host: String,
    /// Port (defaults to 8080 for `http`, 443 for `https`).
    pub port: u16,
    /// Whether to connect over HTTPS.
    pub use_https: bool,
    /// Default catalog parsed from the URI path, if any.
    pub catalog: Option<String>,
    /// Default schema parsed from the URI path, if any.
    pub schema: Option<String>,
    /// How to authenticate.
    pub auth: AuthMethod,
    /// TLS verification behavior.
    pub tls: TlsVerification,
}

/// Parse a Trustino connection URI into a [`ConnectionConfig`].
///
/// # Errors
///
/// Returns [`TrinoError::Uri`] if the URI is malformed or uses an unsupported
/// scheme. (The scaffold returns [`TrinoError::NotImplemented`].)
pub fn parse_uri(_uri: &str) -> Result<ConnectionConfig> {
    Err(TrinoError::NotImplemented("uri::parse_uri"))
}
