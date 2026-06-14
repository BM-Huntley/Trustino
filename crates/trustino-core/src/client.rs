//! The high-level Trino client.

use arrow_array::RecordBatch;
use arrow_schema::SchemaRef;

use crate::error::{Result, TrinoError};
use crate::uri::ConnectionConfig;

/// A configured Trino client.
///
/// Construct one from a [`ConnectionConfig`] (typically via
/// [`crate::uri::parse_uri`]), then call [`Client::query`].
#[derive(Debug, Clone)]
pub struct Client {
    config: ConnectionConfig,
}

impl Client {
    /// Create a client from a parsed [`ConnectionConfig`].
    #[must_use]
    pub fn new(config: ConnectionConfig) -> Self {
        Self { config }
    }

    /// The connection configuration this client uses.
    #[must_use]
    pub fn config(&self) -> &ConnectionConfig {
        &self.config
    }

    /// Execute `query` and collect the full result into Arrow record batches.
    ///
    /// The Arrow schema is derived from the result's column metadata before any
    /// rows are read.
    ///
    /// # Errors
    ///
    /// Returns [`TrinoError::Query`] for a server-side query failure, or other
    /// [`TrinoError`] variants for transport/decoding problems. (The scaffold
    /// returns [`TrinoError::NotImplemented`].)
    pub fn query(&self, _query: &str) -> Result<QueryResult> {
        Err(TrinoError::NotImplemented("Client::query"))
    }
}

/// The result of a query: a shared Arrow schema plus its record batches.
#[derive(Debug)]
pub struct QueryResult {
    /// The Arrow schema, derived from Trino's column metadata.
    pub schema: SchemaRef,
    /// The result, as a sequence of Arrow record batches.
    pub batches: Vec<RecordBatch>,
}
