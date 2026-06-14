"""Exception hierarchy for Trustino.

These mirror the Rust ``TrinoError`` variants in ``trustino-core`` and are raised
by the compiled extension. Catch :class:`TrinoError` to handle any Trustino error.

Note: :class:`ConnectionError` intentionally shadows the builtin of the same name
within this package's namespace, matching the convention of other database
clients (access it as ``trustino.ConnectionError``).
"""


class TrinoError(Exception):
    """Base class for every Trustino error."""


class UriError(TrinoError):
    """The connection URI could not be parsed."""


class ConnectionError(TrinoError):
    """A transport or network failure while talking to Trino."""


class AuthenticationError(TrinoError):
    """Trino rejected the supplied credentials."""


class QueryError(TrinoError):
    """Trino returned an error for the submitted query."""


class UnsupportedTypeError(TrinoError):
    """A Trino column type has no Arrow mapping in Trustino."""


class ValueParseError(TrinoError):
    """A streamed value did not match its column's declared type."""


class ProtocolError(TrinoError):
    """The Trino REST response did not match the expected protocol shape."""
