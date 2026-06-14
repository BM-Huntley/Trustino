# Usage

## Connection URIs

Trustino accepts the same URI scheme as `polars.read_database_uri`:

```
trino+https://user:pass@host:port/catalog[/schema][?verify=false]
```

- `trino+https://` connects over TLS; `trino+http://` (or `trino://`) is plaintext.
- `user:pass@` supplies HTTP Basic credentials. A password is only sent over HTTPS.
- `/catalog/schema` sets the default catalog and schema.
- `?verify=false` disables TLS certificate verification (development only — see below).

## Authentication

| Method | How |
|---|---|
| Basic | `user:pass@` in the URI (HTTPS required) |
| Bearer / JWT | `bearer_token="..."` keyword argument |
| Kerberos / OAuth2 | planned (Phase 3) |

```python
df = trustino.read_database_uri(query, uri, bearer_token="eyJhbGciOi...")
```

## TLS verification

!!! danger "`verify=false` is insecure"
    Disabling certificate verification exposes the connection to interception. Use it only for
    development against clusters with self-signed certificates. Trustino logs a warning when it
    is enabled.

## Query options

| Argument | Default | Meaning |
|---|---|---|
| `batch_size` | `8192` | rows per Arrow record batch |
| `bearer_token` | `None` | bearer/JWT token for `Authorization` |
| `verify` | from URI | override TLS verification |

## A richer client

```python
client = trustino.connect("trino+https://user:pass@host:443/tpch/sf1")
result = client.query("SELECT 1 AS a")
df = result.to_polars()        # Polars DataFrame
table = result.to_arrow()      # Arrow table (PyCapsule) for Arrow-native users
```
