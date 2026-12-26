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

### Telugu-Rooted Shortlist (English Script, Non-Generic — 2026-12-26)

| Rank | Name | Telugu | Pronunciation | Meaning & Project Fit | Live Check (Web / GH / npm / crates.io) |
|---|---|---|---|---|---|
| **1 ★** | **`Koorpu`** | కూర్పు | `KOOR-poo` | Craft, well-assembled composition (verified CV, story & career path brought together) | **7/8 FREE** — GH user/org `404`, crates.io `404`, npm `404`, PyPI `404`, `.dev/.org/.app` `404` (only `.com` `200`) |
| **2** | **`Thova`** | తోవ | `THO-va` | Clear road / pathway (short 2-syllable, warm, globally effortless) | 5/8 free — GH `200`, `.com/.app` `200`, crates/npm/PyPI/`.dev/.org` `404` |
| **3** | **`Tarkam`** | తర్కం | `TAR-kam` | Reasoned logic, evidence-based judgment (nails deterministic explainable scoring) | 5/8 free — GH `200`, `.com/.org` `200`, crates/npm/PyPI/`.dev/.app` `404` |
| **4** | **`Merugu`** | మెరుగు | `meh-ROO-goo` | Polish, refine, sharpen (tailoring resumes, upskilling, career growth) | **Clean** — 0 products (only a contributor surname on GH; exact RDAP pending) |

**Exact-Handle Winner (2026-12-26):** **`Koorpu`** — the only finalist with GitHub org/user, crates.io, npm, PyPI, `.dev`, `.org`, and `.app` all returning `404` live. (Trademark portal search IP India / WIPO / USPTO Nice 9/35/42 still required before atomic rename.)

**Eliminated Telugu/Indian candidates (live collisions found 2026-12-26):** `Yogyam` (`yogyamai.in` AI mock-interview + global careers app), `Nijam` (`nijam.dev`), `Gurutu` (`gurutu.in` software firm), `Neru` (open-source desktop app), `Nija` (clipboard app + ERP firm), `Daari` (AI itinerary app), `Dharini` (ARTPARK platform), `Gamya` (assistive/logistics apps), `Cheyuta` (state pension schemes), `Kramam` (VCS repo), `Velugu` (`V6 Velugu` media), `Thelupu` (colour "white" / IME dict).

### Live Re-Check Addendum (2026-12-26) & Rename Blast Radius

Additional fresh candidates screened live via web search (2026-12-26):

| Candidate | Meaning | Live Web Result | Verdict |
|---|---|---|---|
| **Candimark** ★ | candidate + candid(truth) + mark(evidence) | 0 software/AI/career/GitHub collisions found (`.dev`/`.org`/`.app` free per prior RDAP check; `candimark.com` registered; Class-5 phonetic check open) | **#1 Winner** |
| **Candigraph** | candidate + candid + knowledge graph (`profile → roles → gaps → outcomes`) | 0 collisions found live | **#2 Strongest Backup** |
| **Candiledger** | candidate + candid + verifiable evidence ledger | 0 collisions found live | **#3 Backup (audit/truth angle)** |
| **Candiward** | candidate + guard/protection | 0 collisions found live | Viable (less clear on career growth) |
| **Candistead / Candiforge** | candidate + stead / forge | 0 collisions found live | Viable (weaker product clarity) |
| **Rejected live today** | `Candibrief` (`candibrief.com`), `Candikeep` (`candikeep.com`), `Vouchmark` (`vouchmark.com`), `GroundBrief` (`groundbrief.com.au`), `Veridocket` (`veridocketusa.com`), `FolioFact` (SEC API), `SkillDocket` (resume builder), `JobDocket`, `MeritSpec` (Rust crate), `Verifolio`, `Meritpath`, `RoleProof`/`Proofrole`, `Candiway`, `Truekeel`, `Faircourse`, `Candidock` (registered domain) | Direct or adjacent collisions found | **Reject** |

**Measured Rename Blast Radius (2026-12-26):** **515 files** reference `applyos` (excluding `.git`, `target`, `node_modules`): `docs/` 168 · `koorpu/` 101 · `tests/` 85 · `.agents/` 39 · `.claude/` 32 · `applyos-rs/` 28 · `tools/` 22 · `scripts/` 5 · `framework/` 3 · `.opencode`/`.github`/`.factory`/`.codex` 3 each · `examples/` 2 · `SETUP.md` 1.

**Safe Atomic Rename Checklist (execute ONLY after final name & counsel clearance):**
1. Formal trademark search: IP India, WIPO Global Brand DB, USPTO (Nice Classes 9, 35, 42; + Class 5 phonetic check for `Candi-`).
2. Reserve GitHub repo/org name + registrar domain (e.g. `.dev` / `.org` / `.app`) + crates.io / npm / PyPI names.
3. One atomic rename commit on branch: binary/crate names (`Cargo.toml`), MCP server name (`.mcp.json`, `opencode.json`, `.agents/mcp.json`, `mcp.rs`), CLI alias (keep `applyos-rs` compat shim for 1 release), `AGENTS.md`, `README.md`, `NOTICE` (preserve upstream credits verbatim!).
4. Run full verification: Python 693 tests, TS 929 tests, Rust workspace `cargo test` + `clippy -D warnings`, `security_guards.py`, `spec_parity.py`, `check_links.py`.
5. Rename GitHub repo last (GitHub automatically redirects old clone URLs) and update local `git remote set-url origin ...`.

### Final Decision (2026-12-26, Owner-Approved): **`Koorpu`**

- **Selected brand:** **`Koorpu`** (`KOOR-poo`, Telugu: కూర్పు — *craft, well-assembled composition*).
- **Why `Koorpu` beat `Candimark` (prior working pick):**
  1. **7/8 exact-handle availability** live (GitHub org/user, crates.io, npm, PyPI, `.dev`, `.org`, `.app` all 404; only `.com` taken).
  2. **Lower phonetic/trademark risk** — avoids the crowded `Candi-`/`Candid`/`Kandid` stem (Class 5 + HR/ATS adjacency).
  3. **Stronger product fit & CLI feel** — candidate-owned craft (not an HR grading tool), crisp 6-char verb prefix (`koorpu rank`, `koorpu mcp`), already renamed across `koorpu-rs/`, `koorpu/`, binary, and MCP tools.
- **Pair abstract name with clear positioning everywhere:** *"Koorpu — local-first, evidence-verified career intelligence."*
- **Historical note:** `Candimark` remains documented in the comparison tables above and in [BRAND-NAMING-AUDIT.md](../strategy/BRAND-NAMING-AUDIT.md) for decision provenance.
- **Formal check still open:** IP India + WIPO Global Brand DB + USPTO searches in Nice Classes 9/35/42.
