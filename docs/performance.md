# Performance

Trustino's performance comes from doing the work in Rust and handing Arrow data to Polars
without copying.

- **Streaming pages.** Result pages are drained from Trino's `nextUri` chain and decoded into
  Arrow record batches of `batch_size` rows, so memory stays bounded regardless of result size.
- **Type-specialized decoding.** Each column gets a decode function chosen once from its
  declared type; the hot loop has no per-cell type matching.
- **Zero-copy to Polars.** Arrow record batches are handed to Polars through the Arrow C Data
  Interface (PyCapsule), avoiding a serialization round-trip.
- **GIL released.** The network fetch and Arrow build run with the GIL released so other Python
  threads keep working.

!!! note
    Benchmarks (vs ConnectorX and the official `trino` client) are published here once the
    Phase 1 query path lands. The benchmark harness uses `criterion` (Rust) and
    `pytest-benchmark` (Python).
