# BUILD_LOG — splatmaker-mcp NSIS installer (running record)

## 2026-12-31 - v0.4.0 release candidate, built from 5726617

- `splatmaker-mcp-0.4.0-setup.exe`, sha256 `65a6253857cc5e9e5ce23c1812e9181ac33558c07d739e707af6be67d771d8ff`
- `splatmaker-mcp-0.4.0.mcpb` (= `splatmaker-mcp.mcpb`), sha256 `da3e5f45df994b6d4cc9a5dd0a27c7713bf1df61ee0ca3dc777c84cc63255f5c`

Replaces the test build below. No build failures. `check-release-gate.ps1 -Local` passes. The tag must point at 5726617.

- The bundle lacked `prefab-ui`: the launch check passed (4 tools listed), but calling `show_status_card` failed. A
  handshake does not prove that the tools work; the three read-only tools were called in the new bundle and the new exe.
- `mcpb-pack.ps1` refuses to pack while a `.bak` file lies in `mcpb/`, and leaves the old bundle in `dist/`.
- Installer window in Windows Sandbox: checkbox page seen, on by default. On: registered in Claude Desktop and Cursor,
  removed by the uninstaller. Off: nothing registered.
- Standard sandbox test: passed, 13/13 CUA phases, update from 0.3.0. The first run was cut off when its sandbox was
  closed from outside at 19:14 (Hyper-V log: "was turned off"); the repeat with the same file passed.

## 2026-12-31 - v0.4.0 test build with working AI client registration (not released)

`Splatmaker MCP_0.4.0_x64-setup.exe`, sha256 `89fab1d827b7034116becb52550caa8094681a25098b0de26e46221967f41ffc`.
Replaces the build of 2026-12-29. No build failures.

- Registration follows the fleet standard now (`tauri_nsis_building.md`, "MCP client registration"): shared
  `mcp-clients.nsh`, installer page through the patched Tauri template, shared `install-mcp-clients.ps1` with `-OwnedOnly`.
- The packaged backend always started as HTTP server; it now honours `MCP_TRANSPORT=stdio`. New build gate: stdio
  handshake with the frozen exe (4 tools).
- The hook's command lines were run against a temporary home folder: registers, keeps entries of other installs, removes
  its own entry again.
- The smoke test in `build.ps1` left a backend on port 11999 after each build (only the outer process was killed). Fixed.
- **Windows Sandbox test passed** (`test-installer.ps1`, update from 0.3.0): 0 backend processes after closing, also after
  a crash start; CUA smoke 13/13, all 11 pages.
- Registration checked in a second sandbox run with Claude Desktop and Cursor folders present, installed with `/S`: the
  Claude entry points to the installed exe with `MCP_TRANSPORT=stdio`, a foreign Cursor entry stays, uninstall removes only
  our entry, `/NOMCP` registers nothing. The same exe answers initialize, tools/list and a tool call over stdio.
- Not seen yet: the installer page with the checkbox (`/S` skips it), and a real AI client starting the server.
- A message that starts with a UTF-8 BOM gets "Internal Server Error" over stdio. Windows PowerShell 5.1 sends one; a test
  written in it must not.

## 2026-12-29 - v0.4.0 test build with the BUG-136 fix (not released)

Built with `src-tauri/build.ps1`; the app code is that of `231b7f6`. `Splatmaker MCP_0.4.0_x64-setup.exe`,
54.0 MB, sha256 `b247edf3ac4a60c24ea98bdead1bb938340e80f7ba80b06417ac3e5c74d9fa07`. No build failures.

- **Windows Sandbox test passed** (`mcp-central-docs/scripts/sandbox/test-installer.ps1`, update from the published
  0.3.0): after closing the window 0 backend processes are left within about 1 s. The published 0.3.0 left 2 in the same
  run. A start after a crash replaces the old server, on port 11284. CUA smoke test v30: 13/13, all 11 pages opened.
- Phase 1 audit A-J, read in the code: own port 11284 in shell, frontend and CSP; no relative API calls; hooks stop both
  programs; no `.env` in the installer; exit ends the backend tree on `Exit` and `ExitRequested`.
- BUG-139 does not apply: tauri-build 2.7.4 links the C runtime by default; the app exe does not import `vcruntime140.dll`.
- `cua-smoke.py` was v16, which could pass without opening every page (BUG-140); now v30. `bridge_ok_text` is now
  "engine not configured", which is what a PC without the GPU engine shows.
- Open: the POSTINSTALL hook calls `install-mcp-clients.ps1 -Interactive`. The script has no such parameter and needs
  `-Name`, so registration in Cursor / Claude Desktop does nothing. Found by reading the code.

## 2026-12-23 - operator port 11259 -> 11284 (source only, no installer built)

The fleet registry had reassigned 11259 to devcraft. New claim: `splatmaker-mcp-native`
11283/11284. The 11259 mentions further down are history. The next installer build needs a
CUA smoke run on 11284.

## 2026-11-01 — v0.4.0 FIRST REAL END-TO-END SPLAT (mock data, real pipeline)

Job `0fb0758f-af17-444f-abbd-1974187c84c8` via live MCP `tools/call`:
synthetic room (24 generated views, Fibonacci hemisphere) → COLMAP registered
10/24 → `ns-train splatfacto` full 15000 iters on RTX 4090 → `ns-export
gaussian-splat` → `export/splat.ply` (**41.16 MB, binary_little_endian,
174,024 vertices**) in `~/.splatmaker-mcp/jobs/0fb0758f-*/`. Job `done` in
the real SQLite store; `get_asset` returns ply/config/job_dir.

What the e2e forced (all fixed in this pass, all committed before release):
1. `is_configured()` now requires COLMAP (`shutil.which` + portable
   `%LOCALAPPDATA%\colmap` fallback that patches PATH) AND ffmpeg (same
   pattern) — the stage-1 binary was missing and the old check lied ready.
2. Engine children get `PYTHONUTF8`/`PYTHONIOENCODING=utf-8` (cp1252 emoji
   crash killed stage 1 with an empty stderr-tail mystery).
3. `TORCH_FORCE_NO_WEIGHTS_ONLY_LOAD=1` for ns-export (torch 2.6 rejects
   nerfstudio's own checkpoints; ours are minutes old and self-made).
4. MSVC auto-setup via vcvars `call` form (single-string form misparses;
   gsplat JIT probes `where cl` on EVERY load — needs cl discoverable
   even with a warm extension cache).
5. ns-process-data needs console UTF-8 (`chcp 65001`) when run by hand;
   server-driven runs are covered by (2).
6. COLMAP + ffmpeg documented as hard prerequisites in CONFIGURATION.md
   (with portable-install paths); request-log gained the `count` key the
   CUA receipt proof reads (was failing 11/12 on `data.get("count", 0)`).
7. Synthetic room generator (`scripts/gen-synthetic-room.py`): learned
   the hard way — luminance-variegated textures (SIFT is grayscale),
   no repetitive dots, no mask-union compositing (use painter paste),
   tilted cube + floor for multi-face views, Fibonacci hemisphere,
   Hartley-normalized DLT, per-corner near-plane clamping.

Remaining honest gap: 10/24 views registered (synthetic doppelgangers still
confuse the mapper on some pairs). Proof of pipeline, not of quality — the
real-capture run (Sandra's photos) is still the one that counts.

## 2026-11-01 — v0.3.0 NSIS build (in progress)

### Phase 1 audit (TAURI_PRODUCTION_PITFALLS.md A–J) before building

- [x] **A ports/naming.** Side-by-side violation FOUND and fixed: backend.rs, CSP, and Tauri `API_BASE` all pointed at the dev backend port 11091 (installed app would kill/fight the dev backend). Claimed `splatmaker-native` pair via `claim_ports.py --apply` (frontend 11258, operator backend **11259**); baked 11259 into backend.rs `BACKEND_PORT`, `api.ts` `IN_TAURI` URL, tauri.conf CSP. Bundle id `com.sandraschi.splatmaker-mcp` stable. Fleet-lock NEW error is pre-existing autohotkey drift, unrelated.
- [x] **B frontend prod API.** `API_BASE` absolute to 11259 in Tauri, same-origin (Vite proxy) in dev. No relative `fetch('/api/...')` — all calls go through the `API_BASE`-prefixed helper (audited). tauri.conf CSP includes 11259. Window label `main` matches capabilities/default.json. `dist/` has no proxy — verified via build Step 0 gate (new).
- [x] **C backend CORS.** Explicit origins (dev ports, Tauri schemes) + unconditional LAN/Tailscale regex (pre-existing, kept).
- [x] **D run_server.py.** Frozen-safe: no chdir, `sys._MEIPASS` path insert. Added eager `import mcp.types` + `import _strptime` (frozen-context bootstrap). Entry kept HTTP-only (stdio lives in `__main__`).
- [x] **E PyInstaller spec.** FIXED: `noarchive=False` → `True` (MANDATORY, was a bundle-breaker), `upx=True` → `False`, hiddenimports corrected (`splatmaker_mcp.server` + `__main__`; bogus `.api/.app/.main/.tools` removed; added joserfc×3, cachetools, key_value, beartype, websockets, sqlite3, jwt, jsonschema, _strptime, _datetime, mcp.types), `copy_metadata("fastapi")` removed (not installed — crashed the freeze), `rfc3987_syntax` data files collected + hiddenimports (frozen crash found by the new smoke gate), torch excluded (sidecar = control plane; GPU engine stays in the dev venv — documented limitation, dashboard warning links Help).
- [x] **F backend.rs.** Resolves bundled backend from resources (+flat fallback triage), `MCP_PORT`/`MCP_HOST` envs (matched to what `__main__`/`run_server.py` actually honor — template `PORT`/`HOST` would have been ignored → silent dev-port bind), CREATE_NO_WINDOW, piped stdio + watch threads, operator-port free (port-kill only, no native-image kill so no self-kill risk), TCP health-check loop (30×2s) emitting `backend-status`. Added: log/Ok strings use the const (were hardcoded 11091).
- [x] **G lifecycle.** `main.rs` spawns in setup, kills child on Exit (pre-existing; kept). ExitRequested path: not separately handled — same handler covers Exit; noted, not blocking.
- [x] **H build scripts.** build.ps1 hardened: NEW Step 0 (API_BASE + CSP operator-port gate), bun-first frontend (repo standard), CSS gate wired in, frozen-binary smoke test on :11999 with /api/health assertion (caught the rfc3987 crash), ≥5 MB size gate, .env.example + install-mcp-clients.ps1 vendored into resources/, stale `target/release` shadow cleanup. `just build-native` delegates; added `just cua-nsis-test`.
- [x] **I NSIS hooks.** hooks.nsh kills both exes pre-install/pre-uninstall (pre-existing, kept + verified names match). POSTINSTALL MCP-client registration guarded by installed-file check (script now vendored, so the check passes).
- [x] **J stdio vs Tauri.** `__main__.main()` now honors `MCP_TRANSPORT`/`MCP_PORT` env (added for the MCPB launch check); frozen sidecar runs `run_server.py` (HTTP-only). No isatty hijack in this codebase (no DevNullStdout shim).

### Gaps found and fixed in this pass (not pre-existing compliance)

1. Side-by-side port violation (would have shipped an installer that kills the dev backend).
2. Spec would not freeze at all (`fastapi` metadata crash) and would crash at runtime (`rfc3987_syntax` data, noarchive/upx, wrong hiddenimports).
3. backend.rs env names did not match the Python entry points (silent dev-port bind).
4. No smoke test, no size gate, no Step 0 (all added).

### Build record

- run 1: frontend OK + CSS gate PASS; PyInstaller failed on `copy_metadata("fastapi")` (not installed). Fixed spec.
- run 2: backend.exe 52.3 MB built; smoke harness itself failed (`Start-Process -Environment` is PS7-only, script runs 5.1). Fixed to env-inherit + restore.
- run 3: smoke test caught REAL frozen crash (`rfc3987_syntax/syntax_rfc3987.lark` missing in _MEIPASS). Fixed spec (collect_data_files + hiddenimports).
- run 4: detached wrapper reached PyInstaller PKG write, then the harness reaped the wrapper mid-EXE-assembly (no sentinel). Orphaned smoke-test backend from run 2 (alive 80+ min) locked dist exe — killed before rerun.
- run 5 (manual chunks): incremental PyInstaller OK → frozen smoke on :11999 PASS (health + status + request-log all 200, `verified: missing` honest without engine) → embedded → tauri build OK 54.00 MiB.
- run 6 (detached rebuild from clean tree): died fast on a bogus wrapper-artifact "FATAL" (manual `bun run build` passed immediately after). Abandoned detached wrappers for long builds in this environment (harness reaps redirected/detached powershell children unpredictably; direct children like vite/frozen exe survive).
- run 7 (foreground tauri only): 1m01s incremental, installer staged to dist/.
- CUA run 1: 10/12 (nav discovery 0 links — WebView2 UIA race; receipt auto-failed).
- CUA run 2: 11/12 all-nav-passed, receipt FAILED — root cause: my `/api/v1/request-log` returned `{"requests"}` without the `{"count"}` key the proof reads (`data.get("count", 0)` → always 0). Fixed server, committed, clean-rebuilt PyInstaller (incremental freeze had kept the stale shape — verified via curl showing `{"requests"` first key), re-embedded, tauri rebuilt.
- CUA runs 3–5: 11/12 with nav discovery flaking (pass, fail, fail) on the single-shot UIA scan. Probed directly: 13 Hyperlinks exist but report invisible/unnamed mid-layout. Fixed in the FLEET TEMPLATE (v16: retry scan 3x over 15s), copied to repo, committed both.
- CUA run 6: **12/12 ALL PHASES PASSED** (nav 11/11 + receipt proof OK). Screenshot evidence in cua-reports/ (gitignored): installed app renders dark theme, sidebar, backend ok, engine ready.
- Uploaded `Splatmaker MCP_0.3.0_x64-setup.exe` (54 MB) to the v0.3.0 GitHub release (`--clobber`).

### CUA smoke + release

- [x] `just cua-nsis-test` against the installed app (12/12), then uninstall (phase 12, exit 0).
- [x] `Splatmaker MCP_0.3.0_x64-setup.exe` attached to the v0.3.0 GitHub release.

### Known product limitation (documented, not a defect)

The frozen sidecar excludes torch/CUDA/nerfstudio (GBs, do not freeze sanely — same call the fleet standard makes). The installed app is the full monitor/control plane (jobs, gallery, chat, logs, skills, settings, Inbox) and reports `engine verified: missing` with install guidance when asked to train. Real training stays a dev-venv flow (`just sync-engine` + start.ps1). This is stated in Help, the dashboard banner, and the release notes.
