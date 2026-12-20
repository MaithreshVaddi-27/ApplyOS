# Technology Stack Evaluation & Benchmark Strategy

> **Installed Local Baseline (`2026-12-20`, macOS ARM64):** `rustc 1.100.1`, `cargo 1.100.1`, `bun 1.4.5`, `node v26.15.1`, `Python 3.13.18`, `lualatex` / `xelatex` / `pdflatex`, `gh`.  
> **Guiding Rule:** Choose each technology by measured requirements — **never adopt Rust blindly where another tool is better, and never claim performance wins without reproducible benchmarks.**

---

## 1. Existing Verified Baseline (`docs/v2/BENCHMARKS.md`)

Measured on macOS ARM64 (`applyos-rs/target/release/applyos-rs`, `opt-level = "s"`, `lto = "thin"`, `codegen-units = 1`, `strip = true`):

| Metric | Measured Today | Notes |
|---|---:|---|
| Stripped release binary | **6.1 MB** | Down from 10 MB unstripped; zero runtime deps |
| `applyos-rs --version` wall time / peak footprint | **0.01 s** / **~2.38 MB** | RSS ~5.53 MB |
| `applyos-rs doctor` wall time / peak footprint | **0.15 s** / **~2.81 MB** | SQLite + LaTeX + 6 runtimes + AI status; RSS ~17.52 MB |
| Test / lint baseline | `83 passed, 0 failed, 1 ignored` | `clippy --all-targets -- -D warnings` clean |

> **Honest caveat:** No throughput benchmarks yet exist for concurrent HTTP ingestion, HTML/JSON-LD parsing, 10k/100k-row deduplication, FTS5 ranking latency, or PDF verification. Section 4 defines the reproducible benchmark suite to run *before* locking contested crate choices.

---

## 2. Deep Evaluation by Subsystem

### 2.1 Async Runtime & Concurrency (`tokio`)
- **Decision:** Keep **`tokio`** (`rt-multi-thread`, `macros`, `process`, `time`, `net`, `sync`, `fs` only as needed).
- **Why:** De facto ecosystem standard; pairs directly with `reqwest`, `axum`, and `tracing`. Already in `applyos-rs/Cargo.toml` (`1.42`).
- **Discipline:** Use **`tokio::sync::Semaphore`** for bounded global & per-host concurrency, strict connect/read/total timeouts, and `spawn_blocking` for CPU-heavy SQLite/HTML/PDF operations so async workers never stall.
- **Alternative rejected:** `async-std` / `smol` (smaller ecosystem for HTTP/Axum/SQLx integrations).

### 2.2 HTTP Client & Egress (`reqwest` + `rustls`)
- **Decision:** Keep **`reqwest 0.12`** with `default-features = false`, `rustls-tls`, `json` (plus optional `gzip`/`brotli` evaluated via binary-size check).
- **Why:** Zero OpenSSL system dependency across macOS/Linux/Windows; supports `Policy::none()` redirects and custom DNS resolvers (`resolve()`) needed for IP-pinned SSRF defense.
- **Required fix:** Share pooled `Client` instances instead of constructing a new `Client` per AI request (current `applyos-ai` bug).

### 2.3 HTML & Structured-Data Extraction
- **Options compared:**
  - `scraper` (html5ever CSS selectors): accurate DOM, heavier memory/binary size.
  - `lol_html` (streaming HTML rewriter/extractor): tiny memory footprint on huge pages, streaming-safe, slightly less ergonomic for complex tree traversal.
  - `quick-xml` (RSS/Atom/Sitemap XML feeds): fast zero-copy streaming parser.
- **Recommendation:** Benchmark `lol_html` vs `scraper` on 50 real-world saved job postings (10 KB–2 MB HTML) during P1. Keep **streaming/bounded size caps** (e.g., max 4 MB body) to avoid memory spikes on hostile pages. Use `serde_json` + schema.org JSON-LD parsing first (cheapest, highest accuracy) before falling back to HTML extraction.

### 2.4 Database (`rusqlite` vs `sqlx` SQLite vs PostgreSQL)
- **Local-first default:** Keep **`rusqlite` (`bundled`, WAL + FTS5)** for P0–P3.
  - *Why over `sqlx` for SQLite?* Synchronous, zero async runtime overhead, rock-solid FTS5 + bundled SQLite build control, simpler migrations, smaller binary & compile time. Wrap behind a narrow synchronous/blocking repository boundary (`spawn_blocking` only when called from Axum/async handlers).
  - *Why NOT PostgreSQL by default?* Asking students and freshers to install/run Postgres destroys 5-minute offline onboarding. Keep PostgreSQL as a **P4+ opt-in adapter** only if multi-user self-hosted team deployments materialize.

### 2.5 Serialization, Validation & Observability
- **`serde` + `serde_json`:** Standard, fast, zero surprises.
- **`jsonschema` (or compile-time typed `serde` + targeted schema checks):** Validate structured AI outputs & plugin responses before accepting them.
- **`tracing` + `tracing-subscriber`:** Replace ad-hoc `eprintln!` diagnostics with structured, level-filtered, **secret-redacting** logging (JSON mode for CI/MCP logs, human mode for CLI).
- **`clap 4.5`:** Already used; strong derive ergonomics and shell completions.
- **`thiserror` in library crates, `anyhow` only in binaries (`cli`, `api`):** Better structured error handling so UI/MCP surfaces map errors cleanly to actionable codes.
- **`zeroize` + custom `SecretString`:** Prevent accidental `Debug`/log leakage and zero secret buffers on drop.

### 2.6 Localhost Backend API (`axum`, P3)
- **Decision:** **`axum`** (only compiled into optional feature/binary or subcommand `serve`).
- **Why:** First-party Tokio project, minimal boilerplate, clean tower middleware (`Origin`/`Host` CSRF guards, CSP headers, timeouts, body-size limits, SSE streaming).
- **Binary size note:** Feature-gate `api` behind Cargo feature `server` (off or verified <+1.5 MB delta) so CLI-only users keep a lean binary.

### 2.7 Frontend & UI (`ratatui` + Accessible Web UI)
- **CLI & TUI (P0–P2):** Keep **`ratatui` + `crossterm`** — verified ultra-low RAM, native keyboard UX, great for power users.
- **Web UI (P3) — Honest Comparison:**
  - *Next.js (`career-ops`'s choice):* Heavy SSR/RSC complexity, upgrade churn (`#3269`), overkill for a **local single-user desktop/localhost app** talking to a Rust API. **Rejected.**
  - *Vite + React + TypeScript SPA (served statically by Axum or embedded via `rust-embed`):* Clean, fast builds, huge WCAG/ARIA component ecosystem (Radix / React Aria), zero Node runtime needed by end users! **Recommended.**
  - *Tauri v2 wrapper (optional P4):* Reuses the exact same Vite SPA + Rust `app` crate inside a native ~10–15 MB desktop shell on macOS/Linux/Windows. Zero Electron bloat.
  - *Design system:* Tailwind CSS (or clean CSS variables + semantic design tokens) + keyboard-first primitives (`React Aria` or `Radix`) tested with `axe`.

### 2.8 Document Rendering (LaTeX vs Typst vs HTML→PDF)
- **LaTeX (`lualatex`/`xelatex`):** Already proven, zero-cost ATS-safe templates, full PDF text-layer verification (`verify_pdf.py`). **Downside:** Huge local install (~100 MB–4 GB MacTeX/TeX Live).
- **Typst (strong P2 evaluation candidate!):** Single tiny native binary/library, sub-second compilation, clean markup, deterministic PDF output, growing ATS template ecosystem, MIT/Apache-2.0. **Recommended to prototype & benchmark in P2** alongside LaTeX (do not drop LaTeX until Typst PDF text-layer ATS recall ≥98% is verified across fixtures).
- **Playwright HTML→PDF (`career-ops`'s primary):** Best arbitrary CSS visual design, **but** forces a ~200–400 MB Chromium download and 150–400 MB RAM spike. **Rejected as default**; keep only as an optional fallback plugin if a user specifically wants CSS-designed templates.

### 2.9 PDF Text-Layer Extraction (for Post-Render ATS Check)
- *Current:* Shells out to `pdftotext` (Poppler) or Python `pypdf`.
- *Rust evaluation candidates (P2):* `pdf-extract`, `lopdf`, or `pdfium-render` (dynamic lib caveat). Benchmark accuracy against **Poppler `pdftotext`** and **`pypdf`** on our `evals/ats_pdf/` corpus (including ligatures, CJK, two-column, and ToUnicode edge cases). Prefer accuracy over pure-Rust purity!

### 2.10 AI Orchestration & JS-Rendered Job Pages
- **AI Orchestration:** Native Rust `crates/ai` (zero Python sidecar required!) — lightweight, typed, predictable memory, offline-default. Delegate deep conversational multi-step reasoning to the user's host agent (Claude Code, Codex, OpenCode, etc.) via **MCP**, rather than re-inventing a heavy LangChain/Python graph runtime inside the core.
- **JS-Rendered Fallback & Legacy Portal Connectors:** Keep **optional external connector plugins** (e.g., Bun zero-dep CLIs or user-installed headless browser plugin) strictly outside the core binary so users who don't need them pay **0 MB** overhead.

---

## 3. Technology Decision Matrix

| Layer | Chosen Option | Alternatives Considered | Why Chosen | Key Trade-off / Revisit Trigger | Status |
|---|---|---|---|---|---|
| **Core Engine & CLI** | Rust (`edition 2021`, `clap`) | Node/TS, Go, Python | Single 6.1 MB binary, ~2.8 MB peak RAM, strict typing, 3-OS native | Slower initial compile; revisit modular crate splits to keep rebuilds fast | **Verified (Measured)** |
| **Async & HTTP** | `tokio` + `reqwest` (`rustls`) | `async-std`, `ureq`, `hyper` | Ecosystem standard, TLS without OpenSSL, custom DNS IP-pinning | Async complexity; bound blocking work via `spawn_blocking` | **Active (Needs client pooling)** |
| **Local Database** | `rusqlite` (`bundled`, WAL + FTS5) | `sqlx` SQLite, Markdown-only, Postgres | Zero setup, rock-solid FTS5, crash-safe atomic txns, small binary | Single-writer local focus; add Postgres adapter only if P4 team mode needed | **Active** |
| **HTML / XML Parsing** | `serde_json` (JSON-LD) + `quick-xml` + benchmark `lol_html` vs `scraper` | Regex parsing, headless Chromium | Fast, bounded memory, safe against regex catastrophic backtracking | Benchmark `lol_html` vs `scraper` on 50 real JDs before locking | **Pending Benchmark (P1)** |
| **Structured Errors / Logs** | `thiserror` + `anyhow` (bin) + `tracing` | `anyhow` everywhere + `eprintln!` | Clean typed error mapping for MCP/API + structured secret-safe logs | Small migration effort across existing crates | **Planned (P0/P1)** |
| **AI Runtime** | **Harness-only via MCP (`OpenCode`, `Claude Code`, `Codex`, `Antigravity`, `Factory Droid`)** + lean `crates/ai` safety/fence layer | Paid per-token API keys in core, small local Ollama models, Python LangChain | Zero API keys/billing for users (free/included harness tiers), stronger reasoning, smaller binary, zero outbound LLM HTTP | Users without a coding harness get the full deterministic offline core; optional future plugin outside core | **Active (`applyos-rs mcp`, 9 tools)** |
| **Localhost API (P3)** | `axum` (feature-gated, `127.0.0.1` only) | `actix-web`, FastAPI sidecar | Same binary/process, tower CSRF/Origin/CSP middleware | Adds compile weight; feature-gate behind `server` | **Planned (P3)** |
| **Terminal UI** | `ratatui` + `crossterm` | Go Bubble Tea (`career-ops`), Ink | Reuses Rust `app` crate directly, tiny footprint | Terminal-only UX — complemented by Web UI in P3 | **Active** |
| **Web UI (P3)** | Vite + React + TS + accessible primitives (served static) | Next.js, SvelteKit, Electron | No Node runtime for end users, simple SPA over localhost API, rich a11y libs | Build-time Node/Bun tooling only; verify `axe` WCAG 2.2 AA | **Planned (P3)** |
| **Desktop Shell (P4 opt.)** | Tauri v2 (optional) | Electron | Reuses Rust core + Vite SPA in ~10–15 MB | OS WebView differences require 3-OS QA | **Deferred (P4)** |
| **CV Rendering** | LaTeX (`lualatex`/`xelatex`) + P2 Typst prototype | Playwright HTML→PDF (primary) | Crisp ATS-safe PDFs, zero Chromium bloat; Typst removes multi-GB TeX install | Confirm Typst PDF text-layer ATS parity ≥98% before promoting | **Active / Eval (P2)** |
| **PDF Text-Layer Check** | `pdftotext` / `pypdf` baseline vs Rust extractor benchmark | Pre-render HTML check only (`career-ops`) | Catches real post-render PDF bugs (ligatures, ToUnicode, column scramble) | Keep external fallback if pure-Rust crate fails edge-case PDFs | **Pending Benchmark (P2)** |
| **Portable Agent Layer** | `SKILL.md` + JSON-RPC 2.0 MCP (`stdio`) | Proprietary harness lock-in | Works across Claude Code, Codex, OpenCode, Antigravity, Droid & standalone | Maintain slim specs (<20 KB each) with CI checks | **Active** |
| **System Package Manager (macOS & Linux)** | **Homebrew (`brew`)** when available (`scripts/bootstrap.sh` + tap/formula in P4) | Manual tarballs only, apt/dnf-only | Single consistent package manager across macOS & Linux for both dev deps (`python`, `bun`, `poppler`, `typst`) and end-user binary install | Fallback gracefully to `cargo install` / release tarballs when `brew` is absent; Windows uses Winget/Scoop | **Active (Bootstrap) / Planned (Tap)** |

---

## 4. Reproducible Performance & Memory Benchmark Strategy

**Rules:** Never invent numbers. Every benchmark runs against `--release` on documented hardware/OS/Rust versions, saves raw JSON/markdown outputs, and records **median + p95 across ≥5 runs**.

| Benchmark ID | Workload | Tooling | Target Budget (to validate, NOT yet measured) |
|---|---|---|---|
| **B1 — Binary & Cold Start** | `--version`, `doctor`, `rank` cold start + binary size (CLI-only vs `+server`) | `hyperfine`, `/usr/bin/time -l` (macOS), `/usr/bin/time -v` (Linux), `Measure-Command` (Win) | Binary <10 MB (CLI); `--version` <30 ms; `doctor` <200 ms |
| **B2 — Concurrent Discovery** | Mock local HTTP server serving 100 boards × 50 jobs with realistic latency & 429 retries | `tokio` harness + mock `axum` server | Bounded RSS <50 MB; respects per-host rate cap with 0 leaks |
| **B3 — HTML/JSON-LD Extraction** | 50 real anonymized saved JDs (10 KB–2 MB HTML): compare `lol_html` vs `scraper` vs baseline regex | `criterion` | <5 ms/posting p95; bounded heap growth on 2 MB adversarial page |
| **B4 — Normalization & Dedup** | 10,000 and 100,000 synthetic postings (canonical URL, req-id, repost hash) | `criterion` | 10k <500 ms; 100k <6 s; RSS <120 MB at 100k |
| **B5 — SQLite FTS5 Search & Scoring** | Query + 9-gate/v2 scoring across 10k & 50k indexed postings | `criterion` + `EXPLAIN QUERY PLAN` | Search p95 <50 ms; batch rank 10k <1 s |
| **B6 — Security Scanner & Fence** | Adversarial 100 KB posting w/ Unicode bidi/confusables/HTML + UTF-8 fuzz strings | `criterion` + `proptest` | <2 ms/posting; **0 panics** across 10,000 fuzz inputs |
| **B7 — Prompt Token Footprint** | Full evaluation payload serialized for LLM vs `career-ops` `oferta.md` (`99.6 KB`) | Deterministic byte/token counter | <25% of `oferta.md` size |
| **B8 — CV Render & PDF ATS Check** | LaTeX vs Typst compile + text-layer extraction latency & token recall | `hyperfine` + `evals/ats_pdf/` | Typst <500 ms; LaTeX <5 s; token recall ≥98% |
