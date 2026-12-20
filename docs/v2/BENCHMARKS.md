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
| `applyos-rs --version` | `0.01 s` | `5,799,936 bytes` (~5.53 MB) | `2,490,728 bytes` (~2.38 MB) |
| `applyos-rs doctor` (SQLite + LaTeX + 6 runtimes + AI status) | `0.15 s` | `18,366,464 bytes` (~17.52 MB) | `2,949,480 bytes` (~2.81 MB) |

## Smoke Verification (Release Binary)

- `applyos-rs ai-status` -> reports `provider: "offline"`, `offline_fallback: true`, `api_key_configured: false` (zero secrets printed).
- `applyos-rs guard` -> detected `role-delimiter` and `instruction-shaped` signals on synthetic injection input.
- `applyos-rs provenance` -> flagged unmarked `40%` claim as `DerivedUnverified`.
- `applyos-rs pii scrub` / `restore` -> round-tripped email (`[EMAIL_1]`) and phone (`[PHONE_1]`) cleanly via atomic map file.
- `applyos-rs ics` -> emitted valid CRLF RFC-5545 `VCALENDAR` / `VEVENT` with `DTSTART`/`DTEND`.

## Test & Lint Gate Summary

- `cargo test --workspace`: **83 passed, 0 failed, 1 ignored** (`applyos-ai`: 4, `applyos-cli`: 16, `applyos-core`: 26 + 9 parity, `applyos-docgen`: 3 + 1 parity, `applyos-providers`: 24 + 1 ignored, `applyos-tui`: 1).
- `cargo clippy --workspace --all-targets -- -D warnings`: **0 warnings, 0 errors**.
- `cargo build --release --bin applyos-rs`: **success (6.1 MB stripped LTO binary)**.
