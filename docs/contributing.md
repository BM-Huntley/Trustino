# Contributing

See `CONTRIBUTING.md` in the repository root for the full guide. In short:

## Set up

```bash
uv venv
uv sync --group dev
uv run maturin develop
```

## Gates (all must pass)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test -p trustino-core
uv run ruff check .
uv run ruff format --check .
uv run mypy python tests
uv run pytest
```

## Ground rules

- Every behavior change ships with a test that fails without the change.
- Public API changes keep the `.pyi` stubs in sync with the Rust `#[pyfunction]` signatures.
- **Never** resolve a Trino column type from a sampled value — the Arrow schema comes from
  `columns[].type` metadata. This is the project's defining invariant.
- The `arrow-*` crate versions must match the version `pyo3-arrow` re-exports.

The engineering manual for this repository is `CLAUDE.md`.
