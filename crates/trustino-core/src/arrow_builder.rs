//! Build Arrow [`RecordBatch`]es from decoded Trino result pages.
//!
//! The schema is fixed up front from the query's column metadata, so a column
//! that is entirely null — or whose rows only arrive in later pages — still
//! produces a typed, all-null Arrow array rather than a type-inference error.

use arrow_array::RecordBatch;
use arrow_schema::SchemaRef;

use crate::error::{Result, TrinoError};
use crate::protocol::QueryResults;

/// The default number of rows per emitted [`RecordBatch`].
pub const DEFAULT_BATCH_SIZE: usize = 8192;

/// Accumulates decoded Trino pages into Arrow record batches of a fixed schema.
#[derive(Debug)]
pub struct RecordBatchBuilder {
    schema: SchemaRef,
    batch_size: usize,
}

impl RecordBatchBuilder {
    /// Create a builder for the given Arrow schema and target batch size.
    #[must_use]
    pub fn new(schema: SchemaRef, batch_size: usize) -> Self {
        Self { schema, batch_size }
    }

    /// The Arrow schema all produced batches share.
    #[must_use]
    pub fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }

    /// The target number of rows per emitted batch.
    #[must_use]
    pub fn batch_size(&self) -> usize {
        self.batch_size
    }

    /// Append one decoded page of rows, decoding each cell against the declared
    /// column type. Pages with no `data` are a no-op.
    ///
    /// # Errors
    ///
    /// Returns [`TrinoError::ValueParse`] if a cell does not match its declared
    /// type. (The scaffold returns [`TrinoError::NotImplemented`].)
    pub fn push_page(&mut self, _page: &QueryResults) -> Result<()> {
        Err(TrinoError::NotImplemented("RecordBatchBuilder::push_page"))
    }

    /// Finish, returning all accumulated record batches in order.
    ///
    /// # Errors
    ///
    /// Returns [`TrinoError::NotImplemented`] until value decoding lands.
    pub fn finish(self) -> Result<Vec<RecordBatch>> {
        Err(TrinoError::NotImplemented("RecordBatchBuilder::finish"))
    }
}
