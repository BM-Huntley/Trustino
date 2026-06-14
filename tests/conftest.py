"""Shared pytest fixtures, including a lightweight mock Trino REST server.

The mock server replays captured ``QueryResults`` JSON pages so the client can be
exercised without a live Trino cluster. It is provided for the Phase 1
implementation tests; the current scaffold tests assert the not-yet-implemented
contract and do not need it.
"""

from __future__ import annotations

import json
import threading
from collections.abc import Iterator, Sequence
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, cast

import pytest

DATA_DIR = Path(__file__).parent / "data"


@pytest.fixture
def data_dir() -> Path:
    """Return the directory holding captured Trino REST JSON fixtures."""
    return DATA_DIR


class _ReplayServer(ThreadingHTTPServer):
    """An HTTP server that serves a fixed sequence of Trino result pages."""

    pages: list[dict[str, Any]]
    page_index: int = 0


class _ReplayHandler(BaseHTTPRequestHandler):
    """Serve the next queued page for each POST (submit) and GET (nextUri poll)."""

    def do_POST(self) -> None:
        """Answer the initial statement submission."""
        self._serve_next()

    def do_GET(self) -> None:
        """Answer a follow-up ``nextUri`` poll."""
        self._serve_next()

    def _serve_next(self) -> None:
        """Write the next queued page as the HTTP response body."""
        server = cast(_ReplayServer, self.server)
        page = server.pages[min(server.page_index, len(server.pages) - 1)]
        server.page_index += 1
        body = json.dumps(page).encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format: str, *args: Any) -> None:
        """Silence per-request logging."""


@pytest.fixture
def mock_trino(request: pytest.FixtureRequest) -> Iterator[str]:
    """Yield the base URL of a mock Trino server replaying ``request.param``."""
    pages = cast(Sequence[dict[str, Any]], getattr(request, "param", []))
    server = _ReplayServer(("127.0.0.1", 0), _ReplayHandler)
    server.pages = list(pages)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    port = int(server.socket.getsockname()[1])
    try:
        yield f"http://127.0.0.1:{port}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)
