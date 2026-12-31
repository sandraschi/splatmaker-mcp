# CHANGELOG (latest release only - see git log for full history)

## 0.4.0 - 2026-12-31

First published release of 0.4.0. The engine work under "first real end-to-end splat" below (2026-11-01) is part of it.

- Changed: the installed app's backend port is now 11284 (was 11259). The fleet registry lost the `splatmaker-native` row on 2026-11-03 and later gave 11259 to devcraft, whose mobile companion listens there. Installed copies keep using 11259 until a new installer is built and installed.
- Security (BUG-120): any website could call the backend from the user's browser, including `/mcp` and `POST /api/shutdown`. The CORS regex matched every domain, and CORS does not stop a simple POST anyway. Only the server's own origins are accepted now (dashboard :11092, the backend's own port, the Tauri app); requests from other origins get 403. Clients that send no `Origin` header (MCP clients, curl) work as before.
- Changed: opening the dashboard under a LAN or Tailscale host name now needs that origin in `SPLATMAKER_ALLOWED_ORIGINS` (see `docs/CONFIGURATION.md`).
- Fixed: at start the installed app never stopped a leftover backend from an earlier run, and it reported the backend as healthy when another program held its port. It now stops its own leftover backend (by program name, never by port) and reports an error if the port is still taken.
- Fixed (BUG-136): closing the installed app left its backend server running. The app now stops the backend with all its child processes when it is closed.
- Fixed: the installer never registered the app in AI tools, because it called the registration script with a parameter that does not exist. It now shows a page with a checkbox (on by default) and registers the installed backend in Claude Desktop, Cursor, Antigravity, Windsurf, OpenCode and Claude Code, if they are installed. `/NOMCP` skips this. Uninstalling removes the entry. An existing `splatmaker-mcp` entry that starts another copy is neither changed nor removed.
- Fixed: the packaged backend ignored `MCP_TRANSPORT=stdio` and always started as an HTTP server, so AI tools could not have used it.
- Fixed: `show_status_card` failed in the Claude Desktop bundle with "No module named 'prefab_ui'", because the bundle did not list that package.
- Fixed: a system-wide `MCP_TRANSPORT=stdio` no longer reaches the backend of the installed app, which needs HTTP.
- Docs: the README starts with the downloads and says that the engine is a separate install.

### 2026-11-01 - first real end-to-end splat

- PROVEN: full pipeline `from_images` → COLMAP (10/24 synthetic views registered) → `ns-train splatfacto` 15000 iters on RTX 4090 → `ns-export gaussian-splat` → `export/splat.ply` (**41 MB, 174,024 Gaussians**) via live MCP `tools/call` against the real backend, job `0fb0758f` `done` in the real SQLite store. Result in depot: `~/.splatmaker-mcp/jobs/0fb0758f-*/export/splat.ply`.
- Engine self-sufficiency (all found missing during this e2e): portable COLMAP auto-PATH (`_colmap_bundled`), portable ffmpeg auto-PATH (`_ffmpeg_bundled`), UTF-8 pipes for engine children (cp1252 emoji crash), `TORCH_FORCE_NO_WEIGHTS_ONLY_LOAD` for ns-export (torch 2.6 rejects nerfstudio's own checkpoints), MSVC auto-setup via vcvars (`where cl` fails otherwise — gsplat JIT probes the compiler on every load). COLMAP 3.9.1 + ffmpeg 9.0 + gsplat CUDA extension verified working; gsplat JIT-built once with `CL=/Zc:preprocessor` (CUDA 13.3 CCCL requirement).
- Synthetic room generator (`scripts/gen-synthetic-room.py`): projective-correct textured cube + floor, Fibonacci hemisphere views — mock data that COLMAP can actually solve (documented dead ends: isoluminant textures, repetitive dots, single-plane turntables, mask-union compositing bug).
- README roadmap item 2 (real e2e) done for the synthetic case; real-capture run still needs Sandra's own photos.

## 0.3.0 — 2026-11-01

- Engine truth: `ns-train` CLI was broken (missing absl/appdirs after a plain `uv sync` pruned the engine extra) while `is_configured()` reported ready on exe presence alone. Repaired (`uv pip install nerfstudio` full tree; verified `ns-train --help` exit 0, nerfstudio 1.1.4). New cached background `ns-train --help` probe: `/api/status` + `splat_engine_status` now report `engine_verified` (pending/ok/broken/missing) + `engine_version` + `engine_error`. Dashboard shows a repair banner when not ok.
- `just sync-engine` recipe (the only correct engine install; plain sync strips it — documented in CONFIGURATION.md).
- New REST: `GET /api/skills`, `GET /api/logs` (500-line ring), `GET /api/llm/models` + `POST /api/llm/chat` (local Ollama passthrough, proven live with llama3.2:3b).
- Webapp catch-them-all: Tools, Skills, Help (incl. what-Nerfstudio-is + install/repair), Logs, Inbox (failed/in-flight jobs), Chat (local models, persisted history), plus real Gallery (finished jobs + .ply paths) and Settings (engine + env). Nav grew 5 → 11 entries.
- CSS gate (`scripts/gate-web-css.ps1`) wired into `just gates` + CI: built CSS < 5 kB or raw `@tailwind` fails loudly.

### Same day, morning pass (pyright, Prefab card, coverage, test isolation, CSS gate)

- Webapp: added `@tauri-apps/api ^2.2.0` dependency (checklist 1H gate — was the single HIGH blocking the native row; `bun install` + `tsc` + `biome:ci` re-proven green).
- Tests: SQLite job-store isolation — `SPLATMAKER_JOBS_DB` env override plus `tests/conftest.py` bootstrap and a per-test tmp fixture, so pytest no longer writes failed-job rows to the real `~/.splatmaker-mcp/jobs.db` (M36 closed; proven: real DB mtime untouched by a full run).
- Testing: `pytest-cov` in dev extras with `--cov-fail-under=40` enforced (51% measured, 8/8 passing).
- Error handling: shared `_error_response()` helper with `logger.exception` auto-logging (TOOL_DESIGN_STANDARDS.md §7.1 Pattern 3; M14 closed).
- justfile: `gates` aggregate (ruff + format-check + pytest + tsc + biome), `build-native` (Tauri NSIS via `src-tauri/build.ps1`), honest `mcpb-pack` guard (runs the fleet MCPB audit; fails loudly while issue #1 has no compliant manifest), `bootstrap` now also installs webapp deps (`bun install --frozen-lockfile`; L10 closed).

## 0.2.0 — 2026-07-13

Engine decided and implemented: Nerfstudio/Splatfacto (gsplat as rasterization backend). Real `SplatBackend`: `ns-process-data` → `ns-train splatfacto` → `ns-export gaussian-splat` subprocess pipeline, all flags verified against actual `--help` output (not guessed). Background async job execution — tool calls return immediately with a job_id rather than blocking on real multi-minute training runs; poll with `operation=status`.

Postshot scratched entirely as a candidate: its CLI (the only tier with real automation value) turned out to be a paid Studio-tier feature (~£40pcm) despite the app downloading free — a free-download/paid-CLI split that reads as bait-and-switch regardless of underlying business reasoning. gsplat ruled out earlier as bare-library/no-CLI/too-much-glue.

Installed and verified live on Goliath: `torch 2.6.0+cu124`, CUDA available, RTX 4090 detected, `gsplat 1.0.0` importable, real `ns-train`/`ns-process-data`/`ns-export` executables present and correct. 8/8 tests passing.

**Not yet done:** a full end-to-end training run against real capture data. Nerfstudio's own Google Drive-hosted demo datasets are currently blocked by an external Google permission/quota issue (tried two capture names, same failure both times — not our code). Mechanical pipeline verification (flags, executables, control flow) is complete; producing an actual photorealistic splat needs real photos/video, which was always the plan — same "get real reference material before writing the wrapper" discipline as vcv-rack-mcp's reference patches and Boomy's Leash's ARKit survey. No SQLite persistence yet (jobs are in-memory, lost on restart). Webapp is still a skeleton. No MCPB bundle.

## 0.1.0 — 2026-07-13 (initial scaffold)

Initial scaffold. FastMCP 3.2+ server shell, dual transport (stdio + HTTP), portmanteau `splat_generate` tool, `splat_engine_status` tool, in-memory job tracking, fleet health/registration contract (`/api/health`, hub registration on startup).

**Fixed during real verification (2026-07-13), not just written and assumed correct:**
- Hub registration silently logged "Registered" on any non-exception HTTP response, including a 404 - now checks status code and logs an honest warning instead.
- `--http` startup crashed on `app.router.on_startup.append(...)` - `AttributeError: 'Router' object has no attribute 'on_startup'` on this Starlette version. Registration moved out of the ASGI lifespan hook entirely (runs synchronously before uvicorn starts) rather than depending on a Starlette API that drifted.
- `/api/health` route silently 404'd - `app.routes.append(Route(...))` does not reliably back the live router table on FastMCP's `StarletteWithLifespan`; fixed with `app.add_route(...)`, the actual registration API.
- `pytest-asyncio` was missing from dev deps despite tests using `@pytest.mark.asyncio` - added, plus `asyncio_mode = "auto"` in `[tool.pytest.ini_options]`.
- `uv run pytest` (bare) fails because `uv run` resyncs to the base dependency group on every call, pruning `dev` extras - documented in INSTALL.md and fixed in the justfile (`uv run --extra dev pytest`).
- On this machine specifically: `http://localhost:PORT/...` returns a false 404 against a genuinely healthy server; `http://127.0.0.1:PORT/...` works. Filed as mcp-central-docs/standards/TRAPS_AND_PITFALLS.md #8.
