# Type support

Trustino maps every Trino type to a fixed Arrow type, derived from the column metadata — never
from sampled values. Below is the target mapping (implemented across Phases 1–2).

## Scalars

| Trino type | Arrow `DataType` | Polars dtype |
|---|---|---|
| `boolean` | `Boolean` | `Boolean` |
| `tinyint` | `Int8` | `Int8` |
| `smallint` | `Int16` | `Int16` |
| `integer` | `Int32` | `Int32` |
| `bigint` | `Int64` | `Int64` |
| `real` | `Float32` | `Float32` |
| `double` | `Float64` | `Float64` |
| `decimal(p, s)` | `Decimal128(p, s)` | `Decimal(p, s)` |
| `varchar` / `varchar(n)` | `Utf8` | `String` |
| `char(n)` | `Utf8` | `String` |
| `varbinary` | `Binary` | `Binary` |
| `json` | `Utf8` | `String` |
| `uuid` | `Utf8` | `String` |
| `ipaddress` | `Utf8` | `String` |

## Temporal

The fractional-second precision `p` selects the Arrow time unit: `0` → seconds, `1–3` →
milliseconds, `4–6` → microseconds, `7–9` → nanoseconds. Values beyond nanoseconds are rounded
to nanoseconds (Arrow's maximum resolution) with a one-time warning.

| Trino type | Arrow `DataType` | Polars dtype |
|---|---|---|
| `date` | `Date32` | `Date` |
| `time(p)` | `Time64(unit)` | `Time` |
| `time(p) with time zone` | `Time64(unit)` (normalized to UTC time-of-day) | `Time` |
| `timestamp(p)` | `Timestamp(unit, None)` | `Datetime(unit)` |
| `timestamp(p) with time zone` | `Timestamp(unit, Some(tz))` | `Datetime(unit, tz)` |
| `interval year to month` | `Interval(YearMonth)` | `Int32` months (interim) |
| `interval day to second` | `Duration(Milli)` | `Duration` |

`timestamp(p) with time zone` → `Timestamp(unit, Some(tz))` is exactly the mapping ConnectorX
lacks; see [vs ConnectorX](comparison.md).

## Nested (Phase 2)

| Trino type | Arrow `DataType` | Polars dtype |
|---|---|---|
| `array(T)` | `List(T)` | `List` |
| `map(K, V)` | `Map(struct{key, value})` | `List(Struct)` |
| `row(...)` | `Struct(fields)` | `Struct` |

## Unsupported types

A Trino type with no mapping raises a clear `UnsupportedTypeError` naming the column and type at
schema-build time — never the generic "Cannot infer type from null".
