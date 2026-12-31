# INSTALL

## Windows desktop app

1. Download `splatmaker-mcp-0.4.0-setup.exe` from
   [Releases](https://github.com/sandraschi/splatmaker-mcp/releases/latest) and run it.
2. The installer is unsigned, so Windows SmartScreen may warn you: click **More info**, then **Run anyway**.
3. One page has a checkbox (on by default) that registers the server in the AI tools it finds: Claude Desktop,
   Cursor, Antigravity, Windsurf, OpenCode and Claude Code. Restart the AI tool afterwards.
   For a silent install without this: `splatmaker-mcp-0.4.0-setup.exe /S /NOMCP`.
4. Set up the engine, see [below](#engine-setup-nerfstudio-decided-2026-07-13).

## Claude Desktop bundle

Install [uv](https://docs.astral.sh/uv/) (`winget install astral-sh.uv`), download `splatmaker-mcp-0.4.0.mcpb`
from the same page and drag it onto Claude. Then set up the engine, see below.

## From source: requirements

- Python 3.12+
- [`uv`](https://github.com/astral-sh/uv) — `winget install astral-sh.uv` if missing
- Windows: PowerShell 7+ recommended (`start.ps1` works on 5.1 too)

## Naked-PC install

```powershell
git clone https://github.com/sandraschi/splatmaker-mcp.git
cd splatmaker-mcp
uv sync
.\start.ps1
```

`start.ps1` auto-installs `uv` via winget if missing (`Require-Command` pattern, per `NAKED_PC_INSTALL_STANDARD.md`), then starts the HTTP transport on port 11091.

## Claude Desktop / Cursor (stdio)

Add to your MCP client config:

```json
{
  "mcpServers": {
    "splatmaker-mcp": {
      "command": "uv",
      "args": ["run", "--directory", "C:\\path\\to\\splatmaker-mcp", "splatmaker-mcp"]
    }
  }
}
```

## Verify

```powershell
uv sync --extra dev
uv run --extra dev pytest
```

All tests should pass. Note: plain `uv run pytest` (without `--extra dev`) will fail with "program not found" - `uv run` auto-resyncs to the base dependency set on every invocation, pruning the dev extras group. Always pass `--extra dev`, or use the `justfile` targets (`just test`, `just lint`) which do this correctly.

## Engine setup (Nerfstudio, decided 2026-07-13)

The engine is not part of the desktop app or the Claude Desktop bundle. It is installed in a source checkout:

```powershell
git clone https://github.com/sandraschi/splatmaker-mcp.git
cd splatmaker-mcp
uv sync --extra engine
```

COLMAP and ffmpeg are needed too, see [docs/CONFIGURATION.md](docs/CONFIGURATION.md).

A server started from that checkout finds the engine by itself. The desktop app and the bundle look for
`ns-train` and `ns-process-data` on the `PATH`: add the checkout's `.venv\Scripts` folder to your user `PATH`
(Windows Settings, "Edit environment variables for your account"), then restart the app or the AI tool. That
folder also contains a `python.exe`, so put it at the end of the list. The dashboard's Settings page shows
whether the engine was found.

Real, sizeable install (~276 packages: torch+CUDA, nerfstudio, gsplat). Verified working on Goliath: `torch 2.6.0+cu124`, CUDA available, RTX 4090 detected. Requires Python 3.12 specifically (`requires-python = ">=3.12,<3.13"` in pyproject.toml) - nerfstudio's `open3d` dependency has no Python 3.13 wheel as of 2026-07-13. If your venv is on 3.13, rebuild it: `uv venv --python 3.12` then `uv sync --extra engine`.

Verify:
```powershell
uv run --extra engine ns-train --help
uv run --extra engine python -c "import torch; print(torch.cuda.is_available())"
```
