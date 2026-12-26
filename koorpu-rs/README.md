# Koorpu Rust Workspace (`koorpu-rs`)

Native cross-platform Rust implementation alongside `koorpu/`, designed for low memory, fast cold start, and zero API-key lock-in:

- Single stripped native binary (`6.1 MB`, `<10 ms` cold start, zero JS/Python runtime prerequisite for core CLI/TUI/MCP)
- Embedded **SQLite WAL + FTS5** store (`koorpu-core`) with deterministic `export-seen` / `import-seen` bridging `workspace/seen_jobs.json`, CSV import, and formula-safe 14-column CSV export (`tracker export`)
- Auditable SHA-256 **`eligibility`** evidence records, local zero-telemetry **`analytics`**, prompt-injection **`guard`**, claim **`provenance`**, and reversible **`pii`** scrubbing
- Native async **16/16 ATS/board providers** (`koorpu-providers`) with DNS-gated IP-pinned SSRF protection, bounded `robots.txt` cache, and live posting `detail` hydration
- Existing-LaTeX auto-detection (`lualatex`, `xelatex`, `pdflatex`) with `moderncv` / standalone `article` templates and `pdftotext` ATS check (`koorpu-docgen`)
- Harness-only AI detection & untrusted-text fencing (`koorpu-ai`) — zero API keys required
- Split-pane **interactive keyboard TUI** powered by `ratatui` with live `/` FTS5 search and `f` status filters (`koorpu-tui`)
- Native **MCP `2025-11-25` stdio server** with **10 annotated read-only tools** (`koorpu mcp`) + full `--global` & `--project` CLI (`koorpu-cli`)

## Crates

| Crate | Responsibility |
|---|---|
| `crates/core` | Cross-platform paths, AI runtime targets, SQLite WAL + FTS5 storage, `framework/scoring.json` evaluator, `analytics`, `eligibility`, `integrity`, `provenance`, `pii`, `deadlines`/`ics` |
| `crates/ai` | Harness detection, zero-key status, untrusted-text fencing |
| `crates/providers` | 16 native ATS/board fetchers (`ats`, `boards`, `enterprise`), `fetch_posting_detail`, bounded `robots.txt` gate, SSRF IP-pinned redirects |
| `crates/docgen` | Profile schema (incl. `working_languages`), claim traceability, LaTeX escaping, templates, `pdftotext` ATS verification |
| `crates/tui` | Interactive `ratatui` pipeline + shortlist UI |
| `crates/cli` | Single `koorpu` binary (CLI, `analytics`, `eligibility`, `export-seen`, `import-seen`, `ops`, wizard, 10-tool MCP server) |

## Building & Installing

```bash
cd koorpu-rs
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --release -p koorpu-cli
cargo install --locked --path crates/cli
```
