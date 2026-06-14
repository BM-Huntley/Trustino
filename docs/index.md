# Trustino

**Trustino** is a high-performance, Trino-specific client that reads query results into a
[Polars](https://pola.rs) `DataFrame` via [Apache Arrow](https://arrow.apache.org). It is a
focused alternative to ConnectorX, targeted at Trino and Iceberg, with a Rust core under a
syntax-friendly Python API.

!!! warning "Pre-alpha scaffold"
    This is an early scaffold. The public API is defined and documented, but the query path is
    not implemented yet — calling it raises `NotImplementedError`. See the
    [roadmap](#roadmap) and [vs ConnectorX](comparison.md).

## Why Trustino

Trustino derives a query's Arrow schema **strictly from Trino's authoritative `columns[].type`
metadata** — never by inferring types from streamed values. That single design choice is what
avoids ConnectorX's intermittent `Cannot infer type from null for Trino` failure on
fully-populated result sets. See [vs ConnectorX](comparison.md) for the details.

- **Correct on hard types** — `timestamp with time zone`, `decimal`, `varbinary`, and nested
  `array`/`map`/`row` map to the right Arrow type from metadata. See [Type support](type-support.md).
- **Fast** — Rust core, streaming pages into Arrow record batches, zero-copy into Polars.
- **Drop-in** — `trustino.read_database_uri(query, uri)` mirrors `polars.read_database_uri`.

## Install

```bash
pip install trustino   # or: uv add trustino
```

## Roadmap

- **Phase 1** — scalar + temporal types (incl. `timestamp with time zone`), the type-inference
  fix, basic/bearer auth, TLS `verify=false`, `read_database_uri` + a `Client`, end-to-end.
- **Phase 2** — nested `array`/`map`/`row`, streaming `iter_batches()`, full type-support docs.
- **Phase 3** — spooled/segmented parallel download, Kerberos/OAuth2, optional ADBC driver.
