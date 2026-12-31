# splatmaker-mcp (MCPB Bundle)

Self-hosted, zero-marginal-cost Gaussian-splat generation. FOSS alternative
to paid splat APIs - point at a video or images, get a navigable 3D world,
computed on local hardware (Nerfstudio/Splatfacto).

## Usage

Add to `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "splatmaker-mcp": {
      "command": "uv",
      "args": ["run", "--project", "<BUNDLE_DIR>", "python", "-m", "splatmaker_mcp"],
      "env": {
        "PYTHONPATH": "<BUNDLE_DIR>/src",
        "PYTHONUNBUFFERED": "1"
      }
    }
  }
}
```

(replace `<BUNDLE_DIR>` with the unpacked bundle directory)

No API keys. Real generation needs Nerfstudio, COLMAP and ffmpeg, which are
not in this bundle; without them the server reports `verified: missing`. The
bundle finds `ns-train` and `ns-process-data` on the `PATH`. Setup steps:
https://github.com/sandraschi/splatmaker-mcp/blob/main/INSTALL.md
