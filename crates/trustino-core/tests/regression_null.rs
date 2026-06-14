//! Regression tests for the ConnectorX "Cannot infer type from null" failure class.
//!
//! These pin Trustino's headline guarantee: the Arrow schema is derived from
//! Trino's `columns[].type` metadata, so empty early pages, genuinely empty
//! results, and all-null columns never raise a type-inference error.
//!
//! They are `#[ignore]`d because the scaffold's functions return
//! `NotImplemented`; remove the `ignore` attributes when the Phase 1 parser and
//! type mapping land. Run with `cargo test -- --ignored` to see them fail until
//! then.

#![allow(clippy::unwrap_used)]

use trustino_core::types::TrinoType;

#[test]
#[ignore = "Phase 1: TrinoType::parse_str not implemented yet"]
fn parses_timestamp_with_time_zone() {
    let parsed = TrinoType::parse_str("timestamp(6) with time zone").unwrap();
    assert_eq!(parsed, TrinoType::TimestampWithTimeZone { precision: 6 });
}

#[test]
#[ignore = "Phase 1: TrinoType::parse_str not implemented yet"]
fn parses_decimal_with_precision_and_scale() {
    let parsed = TrinoType::parse_str("decimal(38,9)").unwrap();
    assert_eq!(
        parsed,
        TrinoType::Decimal {
            precision: 38,
            scale: 9
        }
    );
}

#[test]
#[ignore = "Phase 1: TrinoType::parse_str not implemented yet"]
fn parses_bounded_varchar() {
    let parsed = TrinoType::parse_str("varchar(255)").unwrap();
    assert_eq!(parsed, TrinoType::Varchar(Some(255)));
}
