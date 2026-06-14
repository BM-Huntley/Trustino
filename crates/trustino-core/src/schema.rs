//! Mapping from [`TrinoType`] to Apache Arrow data types.
//!
//! The mapping is fixed and derived purely from the Trino type — never from data
//! values. The full table (including timestamp precision → Arrow time unit and
//! `decimal(p, s)` → `Decimal128`) is documented in the type-support matrix in
//! the project docs.

use arrow_schema::{DataType, Field};

use crate::error::{Result, TrinoError};
use crate::types::TrinoType;

/// Map a resolved [`TrinoType`] to the Arrow [`DataType`] Trustino produces.
///
/// # Errors
///
/// Returns [`TrinoError::UnsupportedType`] for a Trino type without a mapping.
/// (The scaffold returns [`TrinoError::NotImplemented`] until the table lands.)
pub fn arrow_data_type(_ty: &TrinoType) -> Result<DataType> {
    Err(TrinoError::NotImplemented("schema::arrow_data_type"))
}

/// Build a nullable Arrow [`Field`] (name + data type) for a Trino column.
///
/// All Trustino columns are nullable: Trino results can contain nulls in any
/// column, and an all-null column is produced as a typed all-null array.
///
/// # Errors
///
/// Propagates any error from [`arrow_data_type`].
pub fn arrow_field(_name: &str, _ty: &TrinoType) -> Result<Field> {
    Err(TrinoError::NotImplemented("schema::arrow_field"))
}
