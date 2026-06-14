# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned (Phase 1)

- Scalar + temporal type mapping, including `timestamp(p) with time zone`.
- The type-inference fix: schema derived from `columns[].type`; empty pages skipped; typed
  all-null columns.
- HTTP Basic + bearer auth, TLS `verify=false`.
- `read_database_uri` and a `Client` returning Polars DataFrames.

## [0.0.1] - 2026-06-13

### Added

- Project scaffold: Cargo workspace with `trustino-core` (pure Rust) and `trustino-py` (PyO3),
  maturin mixed Rust/Python layout, and the public Python package `trustino`.
- Complete `TrinoType` type model and `TrinoError` hierarchy (implementations stubbed).
- Trino REST `QueryResults` wire model.
- CI/CD: lint/test, abi3 wheel build matrix (maturin-action), PyPI trusted publishing, docs, and
  security (cargo-deny + pip-audit) workflows.
- Tooling: rustfmt, clippy (`-D warnings`), cargo-deny, ruff, mypy, pre-commit.
- Docs skeleton (mkdocs-material) and the engineering manual `CLAUDE.md`.
- Regression fixtures pinning the ConnectorX "Cannot infer type from null" failure class.

### Note

This is a scaffold release: the query path raises `NotImplementedError`.

[Unreleased]: https://github.com/BM-Huntley/Trustino/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/BM-Huntley/Trustino/releases/tag/v0.0.1
