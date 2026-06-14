# Quickstart

```python
import trustino

df = trustino.read_database_uri(
    query="SELECT * FROM tpch.sf1.orders LIMIT 100",
    uri="trino+https://user:pass@trino.example.com:443/tpch/sf1?verify=false",
)
print(df.schema)
```

`read_database_uri` returns a Polars `DataFrame`. The function mirrors the signature and URI
scheme of `polars.read_database_uri`, so migrating from ConnectorX is a one-line import change:

```python
# before
import polars as pl
df = pl.read_database_uri(query=QUERY, uri=URI, engine="connectorx")

# after
import trustino
df = trustino.read_database_uri(query=QUERY, uri=URI)
```

!!! note
    Polars has no third-party engine hook for `pl.read_database_uri`, so Trustino ships its own
    top-level function rather than registering `engine="trustino"`. The call site and URI are
    otherwise identical.

See [Usage](usage.md) for connection URIs, authentication, and query options.
