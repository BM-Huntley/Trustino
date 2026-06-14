//! HTTP transport configuration: authentication and TLS options.
//!
//! The `reqwest` client and the `nextUri` request loop are implemented in a later
//! phase; this module defines the configuration types they consume.

/// How Trustino authenticates to Trino.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum AuthMethod {
    /// No credentials; only the `X-Trino-User` header is sent.
    None {
        /// The Trino user name.
        user: String,
    },
    /// HTTP Basic authentication. Requires HTTPS — Trustino refuses to send a
    /// password over plaintext.
    Basic {
        /// The Trino user name.
        user: String,
        /// The password.
        password: String,
    },
    /// Bearer / JWT token, sent in the `Authorization` header.
    Bearer {
        /// The bearer token.
        token: String,
    },
}

/// TLS certificate-verification behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TlsVerification {
    /// Verify server certificates (the secure default).
    #[default]
    Enabled,
    /// Skip certificate verification (`verify=false` in the URI).
    ///
    /// Insecure — intended only for development against clusters with
    /// self-signed certificates. Enabling this should log a clear warning.
    Disabled,
}
