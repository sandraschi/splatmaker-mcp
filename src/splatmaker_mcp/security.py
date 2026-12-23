"""Keeps other websites from using this backend through the user's browser.

The backend has no login and can start jobs and shut itself down, so only its
own pages may call it. Explicit origins only: WEBAPP_SOTA_STANDARDS section VII.
"""

from __future__ import annotations

import os

from starlette.responses import JSONResponse
from starlette.types import ASGIApp, Receive, Scope, Send

FRONTEND_PORT = 11092


def allowed_origins(backend_port: int) -> list[str]:
    return [
        *(
            f"http://{host}:{port}"
            for host in ("127.0.0.1", "localhost")
            for port in (FRONTEND_PORT, backend_port)
        ),
        "tauri://localhost",
        "http://tauri.localhost",
        "https://tauri.localhost",
        # Opening the dashboard under another host name (LAN, Tailscale) is opt-in.
        *os.environ.get("SPLATMAKER_ALLOWED_ORIGINS", "").replace(",", " ").split(),
    ]


class OriginGuard:
    """Refuses requests that a page of another origin sent.

    CORS only hides the response: a simple cross-site POST still reaches the
    server and takes effect. Clients that are not browsers send no Origin header.
    """

    def __init__(self, app: ASGIApp, origins: list[str]) -> None:
        self.app = app
        self.origins = origins

    async def __call__(self, scope: Scope, receive: Receive, send: Send) -> None:
        if scope["type"] in ("http", "websocket"):
            origin = dict(scope["headers"]).get(b"origin")
            if origin is not None and origin.decode("latin-1") not in self.origins:
                response = JSONResponse({"error": "Origin not allowed"}, 403)
                await response(scope, receive, send)
                return
        await self.app(scope, receive, send)
