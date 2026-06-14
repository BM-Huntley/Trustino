"""Smoke tests: the package imports and the scaffold's v0 contract holds."""

import pytest

import trustino


def test_package_exposes_public_api() -> None:
    assert hasattr(trustino, "read_database_uri")
    assert hasattr(trustino, "connect")
    assert isinstance(trustino.__version__, str)


def test_read_database_uri_not_implemented_yet() -> None:
    with pytest.raises(NotImplementedError):
        trustino.read_database_uri(
            "SELECT 1",
            "trino+https://user:pass@localhost:443/tpch?verify=false",
        )


def test_connect_not_implemented_yet() -> None:
    with pytest.raises(NotImplementedError):
        trustino.connect("trino+https://user:pass@localhost:443/tpch?verify=false")


def test_exception_hierarchy() -> None:
    assert issubclass(trustino.QueryError, trustino.TrinoError)
    assert issubclass(trustino.UnsupportedTypeError, trustino.TrinoError)
    assert issubclass(trustino.ConnectionError, trustino.TrinoError)
