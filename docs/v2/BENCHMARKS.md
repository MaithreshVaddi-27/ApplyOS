# ApplyOS v2 — Measured Benchmarks

All measurements recorded directly on this machine (macOS ARM64, `cargo 1.100.1`, `rustc 1.100.1`) using `/usr/bin/time -l` against the optimized release binary:

`applyos-rs/target/release/applyos-rs`

## Release Binary Footprint

| Metric | Measured Value |
|---|---|
| Single native binary size | **6.1 MB** (`opt-level = "s"`, `lto = "thin"`, `codegen-units = 1`, `strip = true`; down from 10 MB unstripped) |
| Runtime dependencies | Zero (no Node.js, Bun, Python, Go, or Chromium required for core CLI/TUI/MCP) |

## Memory & Latency Measurements

| Command | Wall Time | Maximum Resident Set Size | Peak Memory Footprint |
|---|---|---|---|
| `applyos-rs --version` *(latest `v2`, harness-only `applyos-ai`)* | `0.01 s` | `5,816,320 bytes` (~5.55 MB) | *(re-measure with heap profiler after P1)* |
| `applyos-rs doctor` *(prior baseline)* | `0.15 s` | `18,366,464 bytes` (~17.52 MB) | `2,949,480 bytes` (~2.81 MB) |

## Smoke Verification (Release Binary)

- `applyos-rs ai-status` -> reports `mode: "harness"`, `api_key_required: false`, `offline_core: true`, `mcp_command: "applyos-rs mcp"`, and detected harnesses (`opencode`, `claude-code`, `codex`, `antigravity`, `factory-droid`).
- `applyos-rs guard` -> detected `role-delimiter` and `instruction-shaped` signals on synthetic injection input; multi-byte / Turkish `İ` case-expansion regression tested.
- `applyos-rs provenance` -> detects `40%`, `18 LPA`, `50K`, `1.2M`, `3 years` and verifies local `source: <path>` file existence.
- `applyos-rs pii scrub` / `restore` -> collision-free round-trip avoiding literal `[EMAIL_1]` collisions and skipping ISO dates/timestamps.
- `applyos-rs ics` -> emitted valid CRLF RFC-5545 `VCALENDAR` / `VEVENT` with `DTSTART`/`DTEND`.

## Test & Lint Gate Summary

- `cargo test --locked -p applyos-ai -p applyos-core -p applyos-docgen -p applyos-tui -p applyos-cli`: **64 passed, 0 failed** (`applyos-ai`: 4, `applyos-cli`: 16, `applyos-core`: 30 + 9 parity, `applyos-docgen`: 3 + 1 parity, `applyos-tui`: 1).
- `applyos-providers`: **24 passed, 0 failed, 1 ignored** (prior non-loopback-restricted run `task-151`; untouched since).
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: **0 warnings, 0 errors**.
- `cargo build --release --locked --bin applyos-rs`: **success (6.1 MB stripped LTO binary)**.
- `python3 tools/spec_parity.py`: **OK** (0 known differences).
- `python3 tools/check_links.py`: **OK** (0 broken links, down from 78).
- `python3 tools/security_guards.py`: **OK**.
