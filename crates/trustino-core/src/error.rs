//! Error types shared across the Trustino core.

use thiserror::Error;

/// Errors produced by the Trustino core.
///
/// The variants map one-to-one onto the Python exception classes in
/// `python/trustino/exceptions.py`. Notably, there is **no** "could not infer
/// type" variant: types are always derived from Trino's column metadata, so a
/// missing value can only ever produce a typed null — never a type error.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TrinoError {
    /// A feature whose scaffold exists but whose implementation has not landed.
    ///
    /// Carries the name of the unfinished function for a precise message.
    #[error("not yet implemented: {0}")]
    NotImplemented(&'static str),

    /// The connection URI could not be parsed.
    #[error("invalid connection URI: {0}")]
    Uri(String),

    /// A Trino type string or `typeSignature` could not be parsed.
    #[error("could not parse Trino type: {0}")]
    TypeParse(String),

    /// A Trino type has no Arrow mapping in Trustino.
    ///
    /// Raised at schema-build time (before any data is read), so the failure is
    /// fast and names the offending column and type.
    #[error("unsupported Trino type '{raw}' for column '{column}'")]
    UnsupportedType {
        /// The column whose declared type is unsupported.
        column: String,
        /// The raw Trino type string, e.g. `geometry`.
        raw: String,
    },

    /// A streamed cell value did not match its column's declared type.
    #[error("could not parse value for column '{column}' as {expected}: {value}")]
    ValueParse {
        /// The column being decoded.
        column: String,
        /// The expected Trino type string.
        expected: String,
        /// The raw JSON value that failed to decode.
        value: String,
    },

    /// The Trino server returned an error for the submitted query.
    #[error("Trino query error [{name}]: {message}")]
    Query {
        /// The Trino `errorName` (e.g. `SYNTAX_ERROR`).
        name: String,
        /// The human-readable error message.
        message: String,
    },

    /// A transport or network failure while talking to Trino.
    #[error("connection error: {0}")]
    Connection(String),

    /// Trino rejected the supplied credentials.
    #[error("authentication failed: {0}")]
    Authentication(String),

    /// The server response did not match the expected protocol shape.
    #[error("protocol error: {0}")]
    Protocol(String),
}

/// Convenience alias for results produced by this crate.
pub type Result<T> = std::result::Result<T, TrinoError>;
