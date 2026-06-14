# Trustino

> A Trino-specific, type-correct reader that streams query results into **Polars** via **Apache Arrow** — Rust performance, a Python API.

[![CI](https://github.com/BM-Huntley/Trustino/actions/workflows/ci.yml/badge.svg)](https://github.com/BM-Huntley/Trustino/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue)](#license)

Trustino is a focused alternative to ConnectorX, targeted at **Trino** and **Iceberg**. It
reads a query into a Polars `DataFrame` and is correct on the hard types — `timestamp with time
zone`, `decimal`, `varbinary`, and nested `array`/`map`/`row` — because it derives the Arrow
schema from Trino's authoritative `columns[].type` metadata, **never** by inferring types from
streamed values.

> [!WARNING]
> **Pre-alpha scaffold (v0.0.1).** The project structure, type model, CI/CD, and docs are in
> place, but the query path is **not implemented yet** — `read_database_uri` raises
> `NotImplementedError`. This release exists to lock the architecture and tooling. See the
> [roadmap](#roadmap).

## Why Trustino exists

ConnectorX intermittently raises `RuntimeError: Cannot infer type from null for Trino` even on
fully-populated, null-free result sets, because its Trino source infers column types from
streamed values (and its type table is incomplete). Trustino makes that failure structurally
impossible: the schema is parsed once from `columns[].type`, empty result pages are skipped, and
all-null columns become typed all-null Arrow arrays. Details: [docs/comparison.md](docs/comparison.md).

## Install

```bash
pip install trustino      # or: uv add trustino
```

## Quickstart

```python
import trustino

df = trustino.read_database_uri(
    query="SELECT * FROM tpch.sf1.orders LIMIT 100",
    uri="trino+https://user:pass@trino.example.com:443/tpch/sf1?verify=false",
)
```

`read_database_uri` mirrors `polars.read_database_uri` (same signature, same `trino+https://`
URI), so migrating from ConnectorX is a one-line import change. (Polars has no third-party engine
hook, so Trustino ships its own function rather than registering `engine="trustino"`.)

## Architecture

| Crate / package | Role |
|---|---|
| `crates/trustino-core` | Pure-Rust core: Trino REST protocol, type parsing, Trino → Arrow mapping, record-batch builders |
| `crates/trustino-py` | Thin PyO3 binding → the `trustino._trustino` extension module |
| `python/trustino` | Public Python API, exceptions, and type stubs |

Built with [maturin](https://www.maturin.rs) (abi3 wheels, Python 3.9+).

## Development

Python tooling runs in a [uv](https://docs.astral.sh/uv/)-managed virtual environment.

```bash
uv venv
uv sync --group dev
uv run maturin develop          # build the Rust extension into the venv

# gates
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test -p trustino-core
uv run ruff check . && uv run ruff format --check .
uv run mypy python tests
uv run pytest
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and the engineering manual [CLAUDE.md](CLAUDE.md).

## Roadmap

- **Phase 1** — scalar + temporal types (incl. `timestamp with time zone`), the type-inference
  fix, basic/bearer auth, TLS `verify=false`, `read_database_uri` + `Client`, end-to-end against
  a Dockerized Trino.
- **Phase 2** — nested `array`/`map`/`row`, streaming `iter_batches()`, mkdocstrings API docs.
- **Phase 3** — spooled/segmented parallel download, Kerberos/OAuth2, optional ADBC driver.

## License

Dual-licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at your option.

## Acknowledgements

Inspired by [prusto](https://github.com/nooberfsh/prusto) (Rust Presto/Trino client),
[connector-x](https://github.com/sfu-db/connector-x), and the official
[trino-python-client](https://github.com/trinodb/trino-python-client).
