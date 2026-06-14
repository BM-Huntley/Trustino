"""Trustino: a Trino-specific, type-correct reader for Polars via Apache Arrow.

The public API mirrors :func:`polars.read_database_uri` so switching from
ConnectorX is a one-line import change. Unlike value-inference based readers,
Trustino derives the Arrow schema from Trino's ``columns[].type`` metadata, so it
never raises "Cannot infer type from null".

Example:
    >>> import trustino  # doctest: +SKIP
    >>> df = trustino.read_database_uri(  # doctest: +SKIP
    ...     "SELECT * FROM tpch.sf1.orders LIMIT 100",
    ...     "trino+https://user:pass@trino.example.com:443/tpch/sf1?verify=false",
    ... )
"""

from ._trustino import __version__, connect, read_database_uri
from .exceptions import (
    AuthenticationError,
    ConnectionError,
    ProtocolError,
    QueryError,
    TrinoError,
    UnsupportedTypeError,
    UriError,
    ValueParseError,
)

__all__ = [
    "AuthenticationError",
    "ConnectionError",
    "ProtocolError",
    "QueryError",
    "TrinoError",
    "UnsupportedTypeError",
    "UriError",
    "ValueParseError",
    "__version__",
    "connect",
    "read_database_uri",
]
