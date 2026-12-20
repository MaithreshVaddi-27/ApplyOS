# ApplyOS v2 — Architecture & Decision Records (ADRs)

## ADR-2001: Base `v2` on `MaithreshVaddi-27/ApplyOS` `main`
- **Context:** `ApplyOS` v1.0.0 already ships a native Rust workspace (`applyos-rs/`), TS/Bun reference engine (`applyos/`), Python CI guards, MIT license + `NOTICE`, and 3-OS release binaries. `career-ops` is a large flat-root Node/Playwright repository.
- **Decision:** Branch `v2` from `ApplyOS` `main` (`984078a`), preserve full `.git` history and default branch, and selectively engineer high-ROI features in Rust with MIT attribution in `NOTICE`.
- **Consequences:** Zero history loss, clean repo structure, no bloated Node/Next.js/Go duplication.

## ADR-2002: Rust-First Single Binary for Low RAM & Fast Cold Start
- **Context:** Target users include students, freshers, and professionals on modest laptops across macOS, Linux, and Windows.
- **Decision:** Make `applyos-rs` the primary runtime (single static-ish binary, zero Node/Chromium runtime required for core discovery, scoring, integrity checks, provenance, PII scrubbing, deadlines, ICS export, and TUI). Keep `applyos/` (TS) only as the canonical parity reference.
- **Consequences:** Single-digit MB RAM footprint and millisecond startup (measured in `docs/v2/BENCHMARKS.md`).

## ADR-2003: Harness-Only AI + Untrusted-Content Safety Layer (`crates/ai`)
- **Context:** Many students and developers use free/included coding-agent harnesses (such as OpenCode, Claude Code, Codex CLI, Antigravity CLI, or Factory Droid), while paid per-token API keys add cost barriers and small local Ollama models are slow and unreliable on typical laptops.
- **Decision:** Keep AI reasoning **harness-only** via `applyos-rs mcp` (`initialize` instructions + 9 typed read-only/pure tools), `AGENTS.md`, and `.agents/skills/`. Remove paid API-key HTTP billing code and Ollama defaults from the CLI; keep `crates/ai` lean for `harness_status()`, `detect_harnesses()`, case-insensitive `fence_untrusted_text()`, and `parse_structured_json()`.
- **Consequences:** Zero API keys, zero billing risk, smaller codebase, and stronger reasoning across all major coding harnesses. Deterministic core works 100% offline with no harness at all.

## ADR-2004: Zero-Trust External Content & Claim Provenance
- **Context:** Job postings can contain prompt injection, hidden HTML, bidi Trojan-source chars, or homoglyphs; AI-written prep notes can drift into fabricated numbers.
- **Decision:** Upgrade `integrity.rs` (bidi controls, role delimiters, mixed-script confusables, additional instruction patterns) and add `provenance.rs` (explicit 4-state markers: `source-backed`, `user-stated`, `derived-unverified`, `user-cannot-confirm`).
- **Consequences:** Hard defense-in-depth against both prompt injection and CV metric hallucination.

## ADR-2005: Canonical Human-Readable Files + Derived SQLite/FTS5
- **Context:** Users expect git-diffable files and instant search.
- **Decision:** Keep canonical state in human-readable files (`workspace/seen_jobs.json`, tracker CSV, markdown archives); use SQLite/FTS5 for fast indexing and crash-safe atomic writes (`atomic_write`: sibling temp file + `sync_all` + `rename`).
