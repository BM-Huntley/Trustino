# Contributing to Trustino

Thanks for your interest! This guide covers local setup and the checks every change must pass.
The full engineering manual for this repo is [CLAUDE.md](CLAUDE.md).

## Prerequisites

- **Rust** (stable, MSRV 1.88) with `rustfmt` and `clippy` components.
- **Python** 3.9+ and **[uv](https://docs.astral.sh/uv/)**. All Python tooling runs inside a
  uv-managed virtual environment — never install into the system interpreter.

## Set up

```bash
uv venv                 # create .venv
uv sync --group dev     # install dev tooling (maturin, ruff, mypy, pytest) + deps
uv run maturin develop  # compile the Rust extension into python/trustino/
```

Optionally enable the git hooks:

```bash
uv run --no-project --with pre-commit pre-commit install
```

## The gates (all must pass before a PR merges)

```bash
# Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test -p trustino-core

# Python (in the uv venv)
uv run ruff check .
uv run ruff format --check .
uv run mypy python tests
uv run pytest

# Supply chain (optional locally; runs in CI)
cargo deny check
```

> The PyO3 extension is a `cdylib` that only links via maturin. Validate the binding crate in
> Rust with `cargo clippy`/`cargo check` (which stop before linking) and build/import it with
> `maturin develop`. On Linux/macOS `cargo test --workspace` also works; on Windows prefer
> `cargo test -p trustino-core`.

## Ground rules

- **Tests with code.** Every behavior change ships with a test that fails without the change.
  Bug fixes include a regression test in the same PR.
- **Keep the `.pyi` stubs in sync.** A change to a `#[pyfunction]` signature must update
  `python/trustino/_trustino.pyi` in the same change.
- **Schema from metadata — the defining invariant.** Never resolve a Trino column type from a
  sampled value. The Arrow schema is parsed from `columns[].type` / `typeSignature`. Code that
  infers types from data will not be accepted.
- **No `.unwrap()`/`.expect()`/`panic!` in library Rust** (allowed in tests). Return
  `Result<_, TrinoError>` and propagate with `?`. No `unsafe` in `trustino-core`.
- **Arrow version coupling.** The `arrow-*` crate versions in the workspace `Cargo.toml` must
  equal the Arrow version re-exported by `pyo3-arrow`. Bump them together, or the zero-copy
  Arrow → Polars bridge will not compile.

## Live-Trino integration tests (optional)

```bash
docker compose -f docker/docker-compose.trino.yml up -d
RUN_LIVE_TRINO=1 uv run pytest -m integration
```

## Commits & PRs

- Keep changes scoped; don't reformat or refactor unrelated code.
- Fill out the PR checklist. Note anything deferred or that you couldn't verify locally.
- CI must be green. Maintainers handle releases (tagging `vX.Y.Z` triggers the wheel build and
  PyPI trusted-publishing flow).
