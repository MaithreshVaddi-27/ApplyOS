# External research & naming — 2026-12-26

Sources fetched live this session (`webfetch` on official docs + registry/
RDAP/GitHub APIs via curl). `websearch` was unavailable (HTTP 402 payment) —
competitor pricing/UX claims are therefore carried from the dated source-level
audit [`docs/strategy/COMPETITIVE-ANALYSIS.md`](../strategy/COMPETITIVE-ANALYSIS.md)
(2026-12-20) and marked as such; nothing below claims otherwise.

## 1. Competitor landscape (summary; detail in prior audit)

- **career-ops** (MIT code, CC BY 4.0 employers DB): 207 providers, Playwright
  fallback, holistic LLM scoring (drift-prone), ATS check on pre-render HTML —
  the exact weaknesses ApplyOS already counters (deterministic gates, final-PDF
  verification, robots-respecting fetch). Lesson kept: word-boundary matching
  (`Rust` ≠ `Zero Trust` — their open bug #3103 is precisely the bug the
  uncommitted patch fixes here).
- **ai-job-search / Resume-Matcher / Reactive-Resume / JobSpy** (MIT/Apache):
  strong single-purpose pieces (PDF-text ATS check, tailor+MCP, editor UX,
  board coverage); none combines discovery + explainable gates + verified
  documents + tracking, locally. AGPL/OpenResume excluded (copyleft).
- **Commercial** (Teal, Huntr, Simplify, Jobscan, Kickresume…): paywalled
  scores and spray-and-pray autofill are the documented user complaints;
  local-first, no-account, explainable scoring is the differentiator — keep.

## 2. Agent-interoperability standards (current, fetched)

- **Agent Skills** ([agentskills.io/specification](https://agentskills.io/specification)):
  `SKILL.md` frontmatter requires `name` (1–64, lowercase-hyphen,
  **must match parent directory**) + `description` (≤1024 chars, what + when);
  optional `license/compatibility/metadata/allowed-tools` (experimental).
  Progressive disclosure: metadata → body (<500 lines recommended) → resources.
  Validate with `skills-ref validate`.
- **MCP** ([2025-11-25 spec](https://modelcontextprotocol.io/specification/2025-11-25)):
  JSON-RPC 2.0, capability negotiation, tools/resources/prompts; hosts should
  get consent UX from tool **annotations**; `sampling/roots/elicitation` are
  client features. Current repo server answers `2024-11-05`, tools-only, no
  annotations (AUDIT F5) — upgrade path is additive.
- **Harness discovery** (each vendor's own docs, fetched 2026-12-26):

| Harness | Project skill path(s) | Notes that affect this repo |
|---|---|---|
| OpenCode | `.opencode/skills/`; compat `.claude/skills`, `.agents/skills` (project + `~/.agents/skills`) | ID is **path-derived**, case-sensitive; frontmatter `name` is display-only → `job-scraper` skill ID ≠ Claude's `/scrape` |
| Claude Code | `.claude/skills/<name>/SKILL.md` (commands merged into skills; legacy `.claude/commands/` still works) | folder loads per-directory upward to repo root; `name` field overrides command name |
| Codex (≥0.176) | `$CWD/.agents/skills` up to repo root; `~/.agents/skills` user | **name+location only** in initial list by default (2% context budget); explicit `$skill` mention needed for reliable triggering; optional `agents/openai.yaml` |
| Antigravity (App/CLI/IDE) | `.agents/skills/` workspace (legacy `.agent/skills`), `~/.agents/skills`, `~/.gemini/config/skills` (wins) | defaults to `.agents/skills` ✅ current layout fits; limits: 800 lines / 45 KiB per read, 24 KB preloaded body, 20k-token aggregate (names+descriptions) |

Takeaway: `.agents/skills/` as the single portable hub + thin `.claude/`,
`.opencode/`, `.codex/`, `.factory/`, `.antigravitycli/` pointers is the
correct shape for all four — already the repo's ADR-0002 design. Remaining
work is conformance (F4 name, F9 sizes, `skills-ref` in CI), not new adapters.

## 3. Naming evaluation (12 candidates, incl. Vettora)

Rubric 0–5 per axis (max 30): **Uniq** collision uniqueness ·
**Mem** memorability · **Pron** pronunciation/spelling · **Rel** candidate-first
career relevance · **Ext** extensibility (CLI verbs, sub-products) ·
**Avail** observed availability signal (GitHub repos/org, crates.io/npm/PyPI,
RDAP domains — checked 2026-12-26; 404 = not found there). Prior-round
collision evidence: [`docs/strategy/BRAND-NAMING-AUDIT.md`](../strategy/BRAND-NAMING-AUDIT.md) (45+ candidates screened 2026-12-20).

| Candidate | Meaning | Uniq | Mem | Pron | Rel | Ext | Avail | Total | Evidence |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| **Candimark** ★ | candidate + candid(truth) + mark(evidence) | 5 | 4 | 4 | 5 | 5 | 4 | **27** | GH `in:name` search = **0 repos**; org/user 404; crates/npm/PyPI 404; `candimark.com` registered, `.dev/.org/.app` RDAP 404 (available at audit). Watch: *Candid/Kandid* phonetics (Class 5) — counsel check still open |
| Faircourse | fair judgment + trajectory | 4 | 5 | 5 | 4 | 4 | 3 | 25 | GH 0 found in Round 1; `faircourse.com` aftermarket-listed |
| Helmway | helm + way | 4 | 4 | 4 | 3 | 4 | 4 | 23 | No tech collisions found Round 1; hospitality namesake only |
| Helmwright | helm + wright(craft) | 5 | 4 | 3 | 4 | 4 | 4 | 24 | Clean Round 1; `-lmwr-` cluster harder to spell |
| Truekeel | true + keel(grounded) | 4 | 4 | 4 | 4 | 4 | 4 | 24 | Adjacent `TrueCourse`/`Keelmark` exist, distinct compounds |
| Coursewright | course + wright | 4 | 5 | 3 | 4 | 4 | 3 | 23 | LMS adjacency (`coursemark.in`) — positioning risk |
| Kedgeway | kedge(anchor-warp) + way | 5 | 3 | 3 | 3 | 4 | 3 | 21 | `kedge` heavily used in AI/infra (root crowded) |
| Keelstead | keel + stead | 5 | 3 | 3 | 3 | 4 | 3 | 21 | Clean exact hits; several `-stead` neighbours |
| Candigraph | candi + graph(profile→roles→gaps) | 5 | 3 | 4 | 4 | 4 | 3 | 23 | Surviving Round-2 alternative; GH check rate-limited this session (unverified today) |
| Candidock | candi + dock(workspace) | 4 | 4 | 4 | 4 | 5 | 3 | 24 | Surviving Round-2 alternative; same GH caveat |
| Meritbook | verified merit record | 3 | 4 | 5 | 4 | 4 | 3 | 23 | Unrelated mindfulness repo + university page (Round 2) |
| **Vettora** | vetting + ora(voice/edge?) | 2 | 4 | 5 | 3 | 4 | 1 | **19 — REJECT** | GH `in:name` = **22 repos**, incl. *"Smart Resume Screener"* and an AI interview/proctoring app — direct career-tech collisions; RDAP: `.com/.dev/.org/.app` **all registered**; crates/npm/PyPI free (404) but that does not cure the above |

### Recommendation: **Candimark** (one winner)

- It was already user-selected 2026-12-20 as the working brand; today's
  independent checks strengthen it: zero GitHub name collisions, all three
  package registries free, `.dev/.org/.app` apparently available, and the
  strongest relevance/extensibility (`candimark discover|evaluate|prepare|track`).
- **Vettora is rejected on evidence**, not taste: direct same-category GitHub
  projects (resume screening, interview proctoring) plus every major TLD
  registered. Adopting it would buy SEO/trademark confusion in exactly the
  category the product competes in.
- **Honesty constraint:** web/registry checks cannot establish global
  uniqueness or registrability. Before any rename: IP India + WIPO Global
  Brand DB + USPTO searches in Nice Classes 9/35/42 (plus Class 5 phonetic
  check for *Candid/Kandid*), registrar purchase of `.dev` (pitch TLD) —
  `.com` is taken, price/aftermarket unknown — and trademark counsel review.
  Repo/crate/binary rename stays one atomic, separately-approved commit
  (existing policy in BRAND-NAMING-AUDIT §6).
