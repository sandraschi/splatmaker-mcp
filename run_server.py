"""PyInstaller entrypoint for the splatmaker-mcp backend: HTTP by default, stdio on MCP_TRANSPORT=stdio."""

from __future__ import annotations

# Eager imports FIRST (before any tool code): freezes the mcp bootstrap and
# the lazy stdlib C extensions before fastmcp touches them — in a frozen
# onefile build these fail silently later (mcp.types AttributeError,
# _strptime ImportError). noqa'd: imported for side effect.
import _strptime  # noqa: F401
import os
import sys
from pathlib import Path

import mcp.types  # noqa: F401
import uvicorn

if getattr(sys, "frozen", False):
    base = Path(sys._MEIPASS)
else:
    base = Path(__file__).resolve().parent
if str(base / "src") not in sys.path:
    sys.path.insert(0, str(base / "src"))

os.environ.setdefault("MCP_TRANSPORT", "http")

if __name__ == "__main__":
    from splatmaker_mcp.__main__ import build_http_app, main

    # The installer registers this exe in AI apps with MCP_TRANSPORT=stdio; the
    # desktop app starts it without that variable and gets HTTP.
    if os.environ["MCP_TRANSPORT"].lower() == "stdio":
        main()
        sys.exit(0)

    host = os.environ.get("SPLATMAKER_HOST", "127.0.0.1")
    port = int(os.environ.get("SPLATMAKER_PORT", os.environ.get("MCP_PORT", "11091")))
    app = build_http_app(port)
    log_level = os.environ.get("SPLATMAKER_LOG_LEVEL", "info")
    uvicorn.run(app, host=host, port=port, log_level=log_level)
