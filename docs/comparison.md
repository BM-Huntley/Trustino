# vs ConnectorX — the bug Trustino fixes

## The symptom

Reading from a Trino source through ConnectorX intermittently fails with:

```
RuntimeError: Cannot infer type from null for Trino
```

The error occurs **even when the result set contains no null values**, and even for a single
row. The same query through the official `trino` Python client returns a correctly typed result
every time. A broad `LIMIT 500` scan often succeeds while a selective `LIMIT 1` fails, and
re-running can flip the outcome — a timing- and shape-dependent failure.

## The root cause

ConnectorX's Trino source infers column types from **streamed values** instead of trusting
Trino's authoritative `columns[].type` metadata, and its internal type table is incomplete (no
`timestamp with time zone`, `decimal`, `varbinary`, or nested types). Two mechanisms — neither
related to nulls in the final data — produce the failure:

1. **Empty early pages.** Trino returns results as a sequence of HTTP pages; early pages can
   carry `data: null` while the query is `QUEUED`/`RUNNING`. Inferring a type from a page with
   no rows has nothing to infer from, so it raises.
2. **Unmapped types fall back to value inference.** For a type the source doesn't map directly
   to Arrow (`timestamp with time zone` is the prime suspect), it falls back to guessing from
   values — which is then vulnerable to (1) and to any sampled null.

## How Trustino avoids it

Trustino's design makes the failure structurally impossible:

1. **Schema from metadata.** The Arrow schema is parsed once, up front, from `columns[].type`
   (or the structured `typeSignature`). Values are never used for type discovery.
2. **A complete type map.** `timestamp(p) with time zone` → `Timestamp(unit, Some(tz))`,
   `decimal(p, s)` → `Decimal128`, and so on. An unmapped type yields a named
   `UnsupportedTypeError`, never the generic message. See [Type support](type-support.md).
3. **Empty pages are skipped.** A `null`/absent `data` page is "no rows in this page" — fetch
   the next page; never a type-inference input.
4. **Typed all-null columns.** A column that is entirely null produces a typed, all-null Arrow
   array of its declared type rather than failing.

These are pinned by regression tests under `tests/data/` and
`crates/trustino-core/tests/`.
