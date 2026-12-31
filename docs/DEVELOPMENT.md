# DEVELOPMENT — splatmaker-mcp

## Layout

- `src/splatmaker_mcp/server.py` — FastMCP tools, `SplatBackend` (ns-process-data → ns-train splatfacto → ns-export gaussian-splat), SQLite job store.
- `src/splatmaker_mcp/__main__.py` - dual transport + Starlette REST (`/api/*`, `/mcp`).
- `src/splatmaker_mcp/security.py` - allowed browser origins and the check that answers 403 to all others.
- `run_server.py` - PyInstaller/Tauri sidecar. HTTP by default, because the Tauri app expects a bound port; stdio only with `MCP_TRANSPORT=stdio`, which the installer sets when it registers the exe in AI tools.
- `webapp/` — Vite React dashboard (:11092). Same-origin `/api` via proxy; Tauri gate in `src/lib/api.ts`.
- `src-tauri/` - Tauri shell (NSIS target). `Cargo.toml` and `tauri.conf.json` carry the package version.

## Run from source

`uv sync`, then `uv run splatmaker-mcp` (stdio) or `uv run splatmaker-mcp --http` (HTTP on :11091). Full steps, including the engine: [INSTALL.md](../INSTALL.md).

## Commands

```powershell
just serve        # HTTP backend on :11091
just test         # uv run --extra dev pytest -v
just lint         # ruff check src tests
just fmt          # ruff format src tests
```

Webapp: `bun install` once, then `bun run dev` (in `webapp/`). Typecheck: `bun x tsc --noEmit -p webapp`.

## Engine verification history

Moved here from the README on 2026-12-31.

- `ns-train --help` exits 0 (nerfstudio 1.1.4, verified 2026-11-01; earlier that day the CLI was broken by missing deps and the status check lied - now the server proves it with a cached `--help` probe).
- `uv sync --extra engine` installs torch+CUDA/nerfstudio/gsplat (verified on Goliath 2026-07-13: torch 2.6.0+cu124, CUDA true, RTX 4090 detected, gsplat 1.0.0).
- Mechanical CLI/pipeline verification was done first: flags checked against real `--help` output, executables confirmed present, control flow unit-tested (8/8 passing at that time).
- Full run on generated images 2026-11-01, job `0fb0758f`: 24 views, 10 registered by COLMAP, 15000 iterations, 41 MB `.ply` with 174,024 Gaussians.
- Still pending: a run against real capture data. Nerfstudio's own Google Drive-hosted demo datasets were blocked by an external permission/quota issue on Google's end (not our code, tried two different capture names, same failure both times). That was always the plan anyway: it needs Sandra's own real photos/video, same "get real reference material before writing the wrapper" discipline as vcv-rack-mcp's reference patches and Boomy's Leash's ARKit survey.

## Conventions (fleet)

- No `print()` in `src/` (ruff T20). Logging via module `logger`; `logger.exception` inside `except`.
- Tool returns are dialogic: `success` + `message` always; `error` key kept on failures for compat.
- Docstrings need `## Return Format` + `## Examples` (fleet docstring standard).
- CORS: explicit origins in `security.py`, plus `OriginGuard` (403 for foreign origins, covers `/mcp`). No host-name regex. Never `allow_origins=["*"]`.
- Routes via `app.add_route(...)` — never `app.routes.append(...)` (silent 404s on this Starlette version).
- `mcp.http_app(path="/mcp")` is served directly — never re-mount under `/mcp`, never `run_http_async`.
