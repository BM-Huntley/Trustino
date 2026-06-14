"""Regression tests for the ConnectorX "Cannot infer type from null" failure class.

These pin Trustino's headline guarantee: because the Arrow schema is derived from
Trino's ``columns[].type`` metadata, empty early pages, genuinely empty results,
and all-null columns never raise a type-inference error. They are skipped until
the Phase 1 client lands (the scaffold raises ``NotImplementedError``); remove the
skip marker and wire each test to the matching fixture in ``tests/data`` then.
"""

import pytest

pytestmark = pytest.mark.skip(reason="Phase 1: client not implemented yet")


def test_single_row_timestamp_with_time_zone_is_typed() -> None:
    # Fixture: tests/data/single_row_tz.json
    # Expect a typed DataFrame (tz-aware Datetime, Decimal, Utf8) — never an error.
    ...


def test_empty_early_pages_use_column_metadata() -> None:
    # Fixture: tests/data/empty_early_pages.json
    # Page 1 has columns but data=null (query RUNNING); rows arrive in page 2.
    # Schema must come from page 1's columns, not from any sampled value.
    ...


def test_genuinely_empty_result_has_schema() -> None:
    # Fixture: tests/data/genuinely_empty.json
    # LIMIT 0 / WHERE false: an empty DataFrame with the correct schema, not an error.
    ...


def test_all_null_column_is_typed() -> None:
    # Fixture: tests/data/all_null_column.json
    # A column null across all rows becomes a typed all-null array.
    ...


def test_unsupported_type_raises_named_error() -> None:
    # Fixture: tests/data/unsupported_type.json
    # An unmapped Trino type raises a clear UnsupportedTypeError, never the
    # generic "Cannot infer type from null".
    ...
