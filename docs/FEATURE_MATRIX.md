# Feature Matrix (verified 2026-12-11)

Every cell is a claim about shipped code in the tree at audit time, or a
benchmark's own published description (§02 sources, re-fetched 2026-12-11).
"—" means the product does not do this by design (§11 non-goals), not that
it is missing accidentally.

| Capability | ApplyOS | career-ops (87.9k★) | ai-job-search (75.4k★) | OfferOS (46★, pre-alpha) |
|---|---|---|---|---|
| Scoring model | 9 gates + 4 dims + 5 bands, published arithmetic, 4-carrier parity (spec/Python/TS/Rust) | 1–5, A–H blocks, per-requirement weight provenance (model-judged) | 4-dim agent judgement (spec) | Fit badge + 9 deterministic résumé rules |
| Score calibration vs outcomes | `applyos patterns` fit-band advance rates (n + small-n caveats) | `calibrate` mode (advisory) | — | — |
| Liveness / repost | Zero-token `open/closed/could-not-tell` + repost groups (`--liveness`) | Block G + repost/ghost detectors | Deadline handling in scrape | open/closed/could-not-tell via platform API |
| Posting integrity gate | Deterministic scan (hidden text, zero-width, instruction-shaped) on pack | Fence-as-data conventions | `posting_guard.py` deterministic gate | Scraped text fenced as data |
| Documents | LaTeX CV (2p) / resume (1p) + optional cover (1p, default-off); ATS text-layer + manifest cross-check; `contentSha256` provenance | HTML→Playwright PDF (CV + cover w/ angle prompts) | LaTeX CV + cover (xelatex, signature) | Workbench PDFs, diffs + version history |
| Form answers | Answer pack: verbatim-quote verified, refusal categories, human pastes | Fill assistant (Playwright), stops pre-Submit | Guidance only | Chrome panel fills real forms, per-field evidence, never submits |
| Answer/question memory | `question_memory.jsonl` + never-answered list (deterministic counting) | Story bank (STAR) | — | Answer gaps ordered by frequency (zero AI) |
| Discovery | 13 portal CLIs + 16 SDK boards (shared impl), 8 seeded companies, robots-gated engine scrape with named skips | 55+ provider modules, 180+ seeded companies | None shipped (community-portals, manual copy-in) | ATS form adapters (5 platforms) |
| Outcome learning | Per-channel/portal/sector/fit-band + per-gate advance rates (`patterns`) | Pattern analysis + funnel stats | Tracker + archives | "Which are stuck, and why" agent Q&A |
| Dashboard/UI | HTML report (offline), Rust TUI, read-only TS TUI, `snapshot` JSON | Go TUI (10 tabs) + alpha web UI | HTML report | Next.js web UI + Chrome extension |
| Distribution | Clone + source build, plus tag-gated binary releases **executed (v0.1.0: 3 OS + SHA256SUMS, verified)** | `npx … init`, npm global, 10+ CLI plugins | Clone/fork a release tag (weekly SemVer) | `npm install`, unpacked extension |
| State model | Files canonical (CSV/JSONL/archives); Rust SQLite derived *except* Rust-written tracker rows (sole copy — export before deleting DB) | Files canonical, SQLite derived | Files | SQLite primary (`~/.offeros`) |
| Privacy mechanics | CI guards (allowlists, gitignore depths, no lifecycle scripts, no server/ports/keys) | Stated local-first; sponsors firewalled from rankings | Local; private-fork warning | Localhost guard; keys plaintext at rest (stated) |
| Market focus | India × stage (batch/stipend/CTC/bond/notice) + global remote | Global, Spain-first author story | Country-agnostic (DK origin) | Global ATS forms |
| Runtimes | 7 agents + standalone binary, thin-pointer enforced by tests | 10+ CLIs via Agent Skills standard | Claude Code first, others via AGENTS.md | Web + Chrome only |

## Reading this honestly

- ApplyOS leads on **verifiable scoring parity, India×stage gates, and
  CI-enforced privacy** — measured, not asserted (§14/§15 evidence).
- career-ops leads on **reach** (one-command install, 180+ companies,
  dashboard depth, community size: 87.9k★ vs ApplyOS's unreleased status).
- ai-job-search leads on **simplicity of the core loop** and now matches
  ApplyOS's integrity gate; ApplyOS's divergence (engines, MCP, multi-runtime
  tests) is real but buys complexity that must be maintained.
- OfferOS leads on **last-mile fill** (real form filling with per-field
  evidence) — a surface ApplyOS deliberately does not enter (§11 non-goals).
- No row supports "ApplyOS is superior overall". The defensible claim is
  narrower: for an India-based or privacy-auditing candidate willing to
  build from source, ApplyOS offers mechanics the others do not ship.
