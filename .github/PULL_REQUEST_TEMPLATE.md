## What this changes

A short description of the change and why.

## Checklist

- [ ] Tests added/updated and they fail without this change.
- [ ] `cargo fmt --all -- --check` passes.
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings` passes.
- [ ] `cargo test -p trustino-core` passes.
- [ ] `uv run ruff check .` and `uv run ruff format --check .` pass.
- [ ] `uv run mypy python tests` passes.
- [ ] `uv run pytest` passes.
- [ ] Public API changes keep the `.pyi` stubs in sync with the `#[pyfunction]` signatures.
- [ ] No new Trino type is resolved from sampled values — schema comes from `columns[].type`.

## Notes for reviewers

Anything tricky, deferred, or that you couldn't verify locally.
