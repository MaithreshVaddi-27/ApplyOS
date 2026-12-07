# ApplyOS Global-First Architecture, File Structure & Roadmap

> **Purpose:** Blueprint for evolving ApplyOS into a global-first, runtime-agnostic career & application engineering suite backed by native Rust performance (`applyos-rs/`), open standards (`JSON Resume v1.0.0`, `AGENTS.md`, `agentskills.io`), multi-currency normalization, and regional ATS/board coverage across North America, Europe/UK, APAC, India, and Global-Remote. See [MULTI_AGENT_AND_FOLDER_ARCHITECTURE.md](MULTI_AGENT_AND_FOLDER_ARCHITECTURE.md) for the multi-agent parity design (`Claude Code`, `OpenCode`, `Factory Droid`, `FreeBuff`, `Codex CLI`, `Antigravity`), clean target directory layout, and `applyos mcp` roadmap.

---

## 1. Current Baseline & Why Global-First Changes Are Needed

ApplyOS began as an India + global-remote markdown framework. Our end-to-end sample checks (`Rohan Deshmukh` profile + Razorpay JD + [gates corpus](../../applyos/evals/corpus/gates.json)) and codebase audit exposed several structural bottlenecks to making it truly global:

| Area | Current Limitation | Global-First Fix Needed |
|---|---|---|
| **Country / Region Coupling** | `fetch_amazon` previously defaulted to `country=IND`; `registry.yaml` seeds prioritize India-centric companies alongside a handful of US/global boards. | Default to unfiltered global search unless `--market` / `--country` (`USA`, `GBR`, `DEU`, `CAN`, `AUS`, `IND`, etc.) is explicitly specified; support `api.eu.lever.co` alongside `api.lever.co`. |
| **Compensation Normalization** | `compensation_gate` originally assumed INR Lakhs (`LPA`) and converted `/yr` figures by `/ 100_000.0`. | Store raw amount + currency (`USD`, `EUR`, `GBP`, `CAD`, `AUD`, `INR`) + interval (`yearly`, `monthly`, `hourly`) and convert into candidate home currency (`2080h` for hourly, `12m` for monthly, cached FX table). |
| **Location & Timezone Parsing** | `"Bengaluru, India"` failed `"Bengaluru"` due to one-way `.contains()`; global remote tags (`"EMEA"`, `"US-only"`, `"CET +/- 2h"`, `"Async"`) need structured region/timezone mapping. | Normalize city, state/country codes, and remote region aliases (`EMEA`, `NAMER`, `APAC`, `LATAM`) bidirectionally. |
| **Resume Schema Lock-in** | Custom `profile.json` + Markdown skills (`01-candidate-profile.md`) lack direct interop with ecosystem tooling. | Add bidirectional `JSON Resume` (`schema.json` v1.0.0) import/export (`basics`, `work`, `education`, `skills`, `projects`) alongside `profile.json`. |
| **LaTeX / ATS Rendering** | `moderncv` + `XeLaTeX` duplicated `Experience` bullets inside `Relevant Highlights` and emitted broken `f`/`Ȳ`/`a` icon glyphs in `pdftotext`. | Adopt clean, single-column ATS-safe semantic sections (zero tables/icon fonts that break extractors), plus Typst / HTML-CSS-to-PDF or clean `article.cls` fallback. |
| **Repo Dual-Runtime Complexity** | Co-existing `.claude/` markdown specs, Python `tools/`, Bun monorepo (`applyos/`), `.agents/skills/*-search/`, and Rust (`applyos-rs/`) duplicate scraping and scoring. | Consolidate deterministic logic behind `applyos-rs` (`core`, `providers`, `docgen`, `tui`, `cli`), keeping `.claude/` / `.agents/` strictly as thin AI-agent orchestration overlays. |

---

## 2. Target Global File Structure

```text
ApplyOS/
├── AGENTS.md                        # Universal thin-pointer entrypoint for AI coding runtimes
├── .claude/ & .opencode/ & .codex/  # Optional AI workflow prompts & read-only review agents
├── .agents/skills/                  # Extensible portal CLI plugins (--format json contract)
├── framework/
│   ├── scoring.json                 # Canonical weights & bands
│   └── regions/                     # NEW: US, EU/UK, APAC, India, Remote-Global gate presets
├── applyos-rs/                      # Canonical native Rust engine (primary CLI/TUI runtime)
│   ├── Cargo.toml
│   └── crates/
│       ├── core/                    # Paths, SQLite+FTS5, FX table, JSON Resume, multi-currency scoring
│       ├── providers/               # Native ATS (Greenhouse, Lever US/EU, Ashby+comp, Workday, SmartRecruiters, Eightfold)
│       │                            # + Regional APIs (Adzuna, Reed.co.uk, USAJOBS, Arbeitnow, Remotive, RemoteOK, Unstop)
│       ├── docgen/                  # ATS single-column LaTeX/Typst/Markdown, Grounding Manifest, PDF/page auditor
│       ├── tui/                     # Stateful ratatui TUI (Pipeline, Shortlist, Analytics,FX toggle `$`)
│       └── cli/                     # `applyos` binary (`init`, `setup`, `scrape`, `rank`, `apply`, `detail`, `upskill`, `interview`, `tracker`, `ui`, `eval`)
├── docs/
│   ├── architecture/                # System architecture, ADR decisions, migration logs
│   └── design/                      # Public CLI JSON invocation contract
├── scripts/                         # Cross-platform bootstrap (`bootstrap.sh`, `bootstrap.ps1`)
└── tests/ & tools/                  # Repo-wide parity, link, security-guard, and spec conformance tests
```

---

## 3. Global Architecture Upgrades (Research-Backed)

### 3.1 Multi-Currency Compensation Engine
- **Data Persistence (`SQLite`):** Add `exchange_rates(currency_code, rate_to_usd, updated_at)` seeded offline cleanly and optionally refreshed from an open FX endpoint (Frankfurter / ECB) so offline ranking keeps working reliably.
- **Raw Preservation:** Never overwrite original job compensation text; parse `(min, max, currency, interval)` cleanly (`$140k - $170k/yr`, `€85,000`, `£75k`, `20 LPA`, `$65/hr` * `2080`).
- **Evaluation:** Compare annualized values in candidate's preferred currency against `candidate.comp_floor`.

### 3.2 Regional & Global Provider Expansion (`crates/providers`)
- **ATS Residency Support:**
  - **Lever EU & US:** Support `api.eu.lever.co` alongside `api.lever.co` (essential for GDPR-hosted European employers).
  - **Ashby Compensation Flag:** Append `?includeCompensation=true` to Ashby board queries where published.
- **Regional Board APIs (Opt-in Key / Unauthenticated Public Feeds):**
  - **Global / Multi-Country:** `Greenhouse`, `Lever`, `Ashby`, `Workday`, `SmartRecruiters`, `Amazon`, `Salesforce`, `Eightfold`, `RemoteOK`, `Remotive`, `WeWorkRemotely`.
  - **Europe & UK:** `Arbeitnow` (already native), `Reed.co.uk` (UK vacancy API), `Adzuna` (UK/DE/FR/NL/PL/AU/CA/US/IN/SG).
  - **United States:** `USAJOBS` API (federal remote/onsite technical postings), `HN Hiring` / YC `Work at a Startup` public feeds.
  - **India / APAC:** `Unstop`, `Freehire`, `Darwinbox`, `Keka`, plus `.agents/skills/*-search/` plugin bridge for browser/cookie-assisted portals.

### 3.3 ATS-Safe Document & Resume Architecture (`crates/docgen`)
- **JSON Resume v1.0.0 Parity:** Support `applyos setup --from-json-resume resume.json` and `applyos export --format json-resume` so users can bring existing developer resumes cleanly.
- **Single-Column Glyph-Clean Templates:**
  - Eliminate nested `\begin{itemize}` inside `\moderncv` `\cventry` blocks and FontAwesome glyphs that produce broken `f`/`Ȳ`/`a` characters in `pdftotext`.
  - Use clean, linear single-column typography with standard headings (`Summary`, `Experience`, `Skills`, `Education`) verified by both `pdfinfo` page count (`1 page` resume / `<= 2 pages` CV) AND substring verification of every `ClaimTrace` in extracted PDF text.
- **Skill Extraction Accuracy:** Distinguish technical skill tokens (`keyword_gaps` / `upskill`) from role nouns/stop-words (`backend`, `engineer`, `2026`, `apis`) so tailored interview prompts and gap reports stay actionable.

### 3.4 Configurable Regional Rule Presets (`framework/regions/`)
- Replace India-only soft assumptions (university graduation `"batch"` / `"passout"`, `"service bond"`, `"LPA"`) with pluggable `RuleSet` profiles selected by `candidate.region` / `stage`:
  - `global-remote`: timezone overlap (`UTC`/`EMEA`/`AMER`), async-first, visa/contractor eligibility, USD/EUR annualized comp.
  - `us` / `eu` / `uk`: work-authorization (`Sponsorship` / `Citizenship` / `EU Blue Card`), multi-currency base/equity ranges, GDPR-safe data residency.
  - `india`: batch/passout, notice period (`30/60/90d`), INR LPA / monthly internship stipend, service agreement check.

---

## 4. Phased Implementation Roadmap

1. **Immediate Fixes from Sample Run (`v0.2` — Next Coding Phase):**
   - Fix `location_gate` bidirectional city matching (`"Bengaluru, India"` <-> `"Bengaluru"`), wire `stale_gate` (`--max-age`) + `fresher` seniority guard (`5+/8+` years), fix `evaluate_posting` denominator (match JD-requested skills cleanly rather than penalizing broad profiles), and serialize `Band` names with spaces (`"Strong Fit"`).
   - Fix `moderncv` duplicate bullets + `pdftotext` broken icon glyphs, render `Summary` + `Experience` headers in `resume_markdown`, clean stop-words out of `keyword_gaps` (`apply` & `interview`), and add `--from-profile` / `--ctc-floor` / `--stipend-floor` to `setup`.
2. **Global Provider & Multi-Currency Core (`v0.3`):**
   - Add `Adzuna`, `Reed.co.uk`, `USAJOBS`, Ashby `?includeCompensation=true`, and Lever EU auto-fallback.
   - Implement offline-cached `exchange_rates` + multi-currency `compensation` parsing (`USD`, `EUR`, `GBP`, `CAD`, `AUD`, `INR`).
3. **JSON Resume Standard & PDF Grounding Verifier (`v0.4`):**
   - Add `JSON Resume v1.0.0` import/export and upgrade `verify_pdf_ats` to verify page budget (`pdfinfo`) + `ClaimTrace` coverage inside PDF text.
4. **Release Packaging & AI-Runtime Consolidation (`v1.0`):**
   - Publish signed GitHub Release static binaries (`darwin-arm64`, `darwin-x64`, `linux-x64`, `linux-arm64`, `windows-x64.exe`), Homebrew tap, Scoop manifest, and deprecate duplicated TypeScript scraping code paths once Rust covers 100% of CI evals (`applyos/evals`).
