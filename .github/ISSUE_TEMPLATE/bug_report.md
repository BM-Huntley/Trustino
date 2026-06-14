---
name: Bug report
about: Report incorrect behavior (wrong types, errors, crashes)
title: ""
labels: bug
assignees: ""
---

## Summary

A clear, one-sentence description of the bug.

## Reproduction

```python
import trustino

df = trustino.read_database_uri(
    query="...",
    uri="trino+https://user:pass@host:port/catalog?verify=false",
)
```

If the issue is type-related, include the **Trino column type(s)** involved
(e.g. `timestamp(6) with time zone`, `decimal(38,9)`, `array(row(...))`) and the
**Polars/Arrow dtype** you got vs. expected.

## Expected behavior

What you expected to happen.

## Actual behavior

What actually happened. Paste the full error message and traceback (redact
credentials in URIs).

## Environment

- `trustino` version:
- `polars` version:
- Python version:
- OS:
- Trino / Starburst server version:
- Table format (e.g. Iceberg):
