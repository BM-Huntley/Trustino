//! The Trino type model and its parsers.
//!
//! [`TrinoType`] is the *complete* set of Trino types Trustino knows how to map to
//! Apache Arrow. Because Trustino resolves a query's schema from Trino's
//! authoritative `columns[].type` metadata (never by sampling values), this enum
//! is the single source of truth for type handling. Any Trino type that is not
//! representable here produces a named [`TrinoError::UnsupportedType`] at
//! schema-build time — never a silent guess and never a value-inference error.

use crate::error::{Result, TrinoError};
use crate::protocol::ClientTypeSignature;

/// A fully-resolved Trino column type.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrinoType {
    /// `boolean`.
    Boolean,
    /// `tinyint` — 8-bit signed integer.
    TinyInt,
    /// `smallint` — 16-bit signed integer.
    SmallInt,
    /// `integer` — 32-bit signed integer.
    Integer,
    /// `bigint` — 64-bit signed integer.
    BigInt,
    /// `real` — 32-bit IEEE-754 float.
    Real,
    /// `double` — 64-bit IEEE-754 float.
    Double,
    /// `decimal(precision, scale)` — fixed-point; `precision` is 1..=38.
    Decimal {
        /// Total number of significant digits (1..=38).
        precision: u8,
        /// Number of digits to the right of the decimal point.
        scale: u8,
    },
    /// `varchar` or `varchar(n)`; `None` length means unbounded.
    Varchar(Option<u32>),
    /// `char(n)` — fixed-length, space-padded text.
    Char(u32),
    /// `varbinary` — arbitrary bytes (base64-encoded on the wire).
    Varbinary,
    /// `json`.
    Json,
    /// `date`.
    Date,
    /// `time(p)` — time of day with fractional-second precision `p` (0..=12).
    Time {
        /// Fractional-second precision (0..=12).
        precision: u8,
    },
    /// `time(p) with time zone`.
    TimeWithTimeZone {
        /// Fractional-second precision (0..=12).
        precision: u8,
    },
    /// `timestamp(p)` — no time zone.
    Timestamp {
        /// Fractional-second precision (0..=12).
        precision: u8,
    },
    /// `timestamp(p) with time zone`.
    TimestampWithTimeZone {
        /// Fractional-second precision (0..=12).
        precision: u8,
    },
    /// `interval year to month`.
    IntervalYearToMonth,
    /// `interval day to second`.
    IntervalDayToSecond,
    /// `uuid`.
    Uuid,
    /// `ipaddress`.
    IpAddress,
    /// `array(element)`.
    Array(Box<TrinoType>),
    /// `map(key, value)`.
    Map(Box<TrinoType>, Box<TrinoType>),
    /// `row(field ...)`; each field carries an optional name.
    Row(Vec<RowField>),
}

/// A single field of a Trino `row(...)` type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowField {
    /// The field name, if Trino provided one.
    pub name: Option<String>,
    /// The field's type.
    pub ty: TrinoType,
}

impl TrinoType {
    /// Parse a Trino type from its human-readable `type` string, e.g.
    /// `"timestamp(6) with time zone"` or `"array(row(a integer, b varchar))"`.
    ///
    /// Prefer [`TrinoType::from_signature`] when a structured `typeSignature` is
    /// available; this string parser exists for the user-facing label, for error
    /// messages, and for the cases where only the string is present.
    ///
    /// # Errors
    ///
    /// Returns [`TrinoError::TypeParse`] if the string is not valid Trino type
    /// syntax, or [`TrinoError::UnsupportedType`] if the type has no mapping.
    pub fn parse_str(_type_string: &str) -> Result<Self> {
        // Implemented in a later phase as a recursive-descent parser over the
        // Trino type grammar (identifiers, parenthesized arguments, numeric
        // literals, and the multi-word `with time zone` suffix). See CLAUDE.md.
        Err(TrinoError::NotImplemented("TrinoType::parse_str"))
    }

    /// Resolve a Trino type from the structured `typeSignature` carried by each
    /// column of a `QueryResults` response. This is the preferred, unambiguous
    /// path — it avoids every string-parsing edge case (quoted field names,
    /// nested commas, and so on).
    ///
    /// # Errors
    ///
    /// Returns [`TrinoError::TypeParse`] or [`TrinoError::UnsupportedType`].
    pub fn from_signature(_signature: &ClientTypeSignature) -> Result<Self> {
        Err(TrinoError::NotImplemented("TrinoType::from_signature"))
    }
}
