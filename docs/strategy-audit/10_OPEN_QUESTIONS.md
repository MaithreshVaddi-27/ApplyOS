# 10 — Open Questions Requiring Your Input

> These are the questions whose answers **change what gets built**, not generic
> preferences. Each states: why it matters, options with the auditor's
> recommendation first, and what blocks until answered. Reply with Q-IDs
> (e.g. "Q-A: A, Q-B: answer-pack only…") and implementation planning locks.

---

## Q-A — Distribution: how should a new user get ApplyOS? **[DECISION — blocks Phase 2]**

Today: clone + bootstrap (13× `bun install` loop, Bun pin WARN, doctor FAIL until
`/setup` — all verified live). career-ops wins this with `npx @santifer/career-ops init`.
Your Q6 (2026-11-26) chose "publish nothing" for lack of demand evidence.

- **A. GitHub Releases of the Rust binary (Recommended).** Single 9.3 MB arm64 binary
  (already built/tested here), checksums, no npm lifecycle. Pairs with Phase 0.5/2.2
  isolated CI smoke. Reach without versioning obligations.
- **B. Publish TS SDK only** (`@applyos/provider`). Smallest surface; do early only if
  external contributors actually appear.
- **C. npm `init` CLI (career-ops parity).** Best first-run, worst obligations
  (lifecycle, support, identity). Not recommended until demand is proven.
- **D. Stay clone-only.** Then Phase 2 shrinks to bootstrap polish; accept the reach gap.

*Also tell us:* is external adoption a goal at all, or is this edition primarily
for your household/private use with public code as a side effect?

## Q-B — Last-mile boundary: how far may ApplyOS go toward filling forms? **[DECISION — blocks Phase 1]**

Today: guidance prose only; you transcribe answers into ATS forms yourself.
OfferOS fills via Chrome extension (per-field evidence, never submits) but stores
API keys plaintext and needs `<all_urls>`. career-ops fills locally, stops pre-Submit.

- **A. Answer pack only (Recommended).** Deterministic, evidence-quoted suggestions +
  refusal categories in the archive; you paste. No browser, no extension, no new
  trust surface, works in every runtime. Captures most of the time saving.
- **B. Browser-assisted fill (never submit).** Maximum saving; requires choosing a
  surface (extension vs Playwright vs runtime browser tools), a key-handling story,
  and a fresh threat model. Explicitly *not* recommended on 8 GiB + this repo's
  no-server posture without a separate security design review.
- **C. Guidance only (status quo).** Accept transcription cost; spend effort elsewhere.

*Sub-question:* may answer packs include salary/notice/work-auth questions as
user-confirmed saved answers, or must those always stay manual (OfferOS refuses them)?

## Q-C — Cover letters: stay removed, or return as an option? **[DECISION — blocks Phase 3.1]**

Removed in `9eefe04` (English-only, fixed-font documents; tracker column kept empty).
Both benchmarks ship cover letters; upstream governs a strict 1-page LaTeX letter.

- **A. Optional mode, default-off (Recommended if returning).** Same grounding/ATS
  pipeline; suggested ON for experienced/global-remote, OFF for India mass/student flows.
- **B. Stay removed.** Reflection/answer-pack (Q-B) covers free-text needs; keep the
  cleaner pipeline and the honest "we deliberately don't" story.
- **C. Always-on.** Maximises benchmark parity; contradicts the recorded removal rationale — needs new reasons.

*Tell us:* which market/stage actually asks you for cover letters today?

## Q-D — Runtime neutrality: keep all 7, or prune an adapter? **[DECISION — shapes drift cost]**

Each runtime costs pointer files + routing rows + parity surface (39 skills, 14 commands…).
Adapters: Claude Code, OpenCode, Factory Droid, FreeBuff, Codex, Antigravity, ZCode (+standalone).

- **A. Keep all (Recommended unless one is unused).** Thin-pointer cost is real but
  bounded; neutrality is the stated identity. Prune only with usage evidence.
- **B. Prune **[name the runtime(s)]**. Frees maintenance; breaks that runtime's users.
- **C. Tier them:** Tier-1 (CI-tested pointers: Claude/OpenCode) vs Tier-2 (routing-table only).

*Tell us:* which runtimes do you actually run? Any with zero usage in 90 days?

## Q-E — Scoring semantics: renormalize or require-4? **[DECISION — blocks Phase 0.1]**

The spec (reference, ADR-0009) requires 4 dimensions; engines renormalize over 2
because no caller passes judgment. One must become the truth (§01 §2.1, §07 packet 0.1a).

- **A. Spec wins (Recommended).** Wire judgment input through CLI callers; Python/Markdown
  unchanged; engines stop dropping weight silently. Cost: CLI needs a judgment source
  (agent-supplied JSON — the protocol already exists in `score.ts`).
- **B. Engine wins.** Amend spec + Python to renormalized 2-factor-with-explanation;
  behavioural/career become advisory text, not score. Cost: spec-layer `/rank` scores change.
- **C. Two labelled modes** (`--score-mode full|fast`) with the mode printed in every
  explanation. Honest, but permanent complexity.

*Also:* Rust's seniority-FAIL inside eligibility — spec it (as a named gate) or delete it?

## Q-F — Privacy vs convenience: any red lines beyond the current ones? **[DECISION — constrains Phase 1]**

Current: nothing leaves the machine except board queries + model-provider context;
Notion filenames-only; Gmail proposes-only.

- Confirm/deny each candidate relaxation: (1) Notion sync of answer packs?
  (2) Gmail auto-apply of *high-confidence* status updates without per-batch approval?
  (3) Any hosted component (sync/backup) — auditor recommends **none**.
- Is `output/research/*.md` staying tracked (shareable notes) still intended?

## Q-G — Local inference: document-only, or ship a command? **[DECISION — Phase 3.3]**

M2/8 GiB can run a ≤4 GB quantised model for gate pre-screening. career-ops ships
standalone Ollama/Gemini/OpenAI evaluators + budget guides.

- **A. Document the pattern only (Recommended).** External-plugin runner already
  accepts `--format json` plugins; publish a recipe, no bundled model/server.
- **B. Ship `applyos-rs eval-local` command** against OpenAI-compatible endpoints.
- **C. Nothing.** Agent-runtime models only.

*Tell us:* do you have a local model (Ollama/LM Studio) in your workflow today? Which?

## Q-H — Priorities & appetite: confirm the Phase 0→1→2 order? **[DECISION]**

Auditor's order: correctness (0) → liveness/answer-pack (1) → distribution (2) → breadth (3).

- If only **one** Phase-1 item ships this quarter, which: liveness (1.3), answer pack (1.1),
  question memory (1.2), or pattern reporting (1.4)?
- Hard deadline or budget (tokens/time) constraints for implementation sessions?
- May Phase 0 land as one PR per packet (repo norm) — yes/no?

---

## Smaller items (answer inline if you have a preference; defaults exist)

| # | Default if unanswered |
|---|---|
| Q-I CLI surface: TS-only `snapshot/profile/eval` vs Rust-only `detail/upskill/interview/search/ui/mcp` — converge to one union surface? |Union surface, additive only (Phase 10 freeze respected) |
| Q-J Eval corpus growth: who labels, target n? | Maintainer-labelled, target gates n≥60, documents n≥20 before tolerance loosening |
| Q-K Browser UA in 6 portal CLIs: align to honest UA or per-board documented exception? | Per-board documented exception where board requires it |
| Q-L Portal lockfiles tracked + audit jobs? | Yes (S-effort, §03 S7) |

---

## Answers received 2026-12-10

| Q | Answer | Recorded in |
|---|---|---|
| Q-A | Career-ops-like reach, fast + accurate → interpreted as binary-releases-first (flagged for correction) | §09 |
| Q-B | Answer pack only | §09 |
| Q-E | Spec wins: require 4 dimensions | §09 |
| Q-C | Optional cover-letter mode, default-off | §09 |
| Q-D, Q-F, Q-G, Q-H, Q-I–Q-L | Not yet answered — §10 defaults apply; answer in text when ready | — |

**STOP remains in force for implementation** until you approve starting Phase 0
(packets 0.2–0.5 need no further product decision; 0.1 direction is now locked by Q-E).

**Update 2026-12-10:** Q-A/B/C/E answered (above). Target architecture +
product spec finalised in `11_TARGET_ARCHITECTURE.md` / `12_PRODUCT_SPECIFICATION.md`,
which raise decision set **D-A1…D-A13** (distribution exact shape, Rust cutover
gates, CLI-only portal surfaces, Rust robots, MCP growth, state duality, skill
mirrors, judgement mirroring, cover governance, local-model posture, runtime
tiers, answer-pack refusals, eval labelling). Phase 0 TS slice is in-tree
uncommitted; everything else waits for approval of §11/§12 + D-A answers.
