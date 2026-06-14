"""Type stubs for the compiled ``trustino._trustino`` extension module.

Keep these signatures in lock-step with the ``#[pyfunction]`` definitions in
``crates/trustino-py/src/lib.rs``. A signature change without a matching stub
change is a review-blocking defect.
"""

from typing import Any

__version__: str

def read_database_uri(
    query: str,
    uri: str,
    *,
    batch_size: int = ...,
    bearer_token: str | None = ...,
    verify: bool | None = ...,
) -> Any: ...
def connect(
    uri: str,
    *,
    bearer_token: str | None = ...,
    verify: bool | None = ...,
) -> Any: ...
