# Real-User Validation — Agent Walkthrough (No Human Participants)

**Honesty boundary:** no human participants were involved in this audit and
**no user feedback is claimed**. What follows is an agent-driven walkthrough
of the real binary in an isolated sandbox (`APPLYOS_HOME`/`APPLYOS_SCOPE`
temp dirs, `PATH` unrestricted), with verbatim outputs. Human validation
with Indian fresher/student participants remains **owed** (limitation L2 in
`00_RELEASE_READINESS.md`); nothing here substitutes for it. No resumes were
transmitted and no applications submitted; all profiles/postings below are
synthetic (`@example.com`, `example.com` URLs).

## 1. Guided profile creation

- **PTY wizard (macOS, driven via python `pty`):** `applyos-rs setup --project`
  in a terminal walks: name → email → phone (optional) → location → stage →
  graduation year → degree → school → year → skills → CTC → summary →
  experience entries. Stage validation re-prompts clearly:
  `Please answer student, fresher, experienced, or remote-global.`
  Completed end-to-end; wrote `.applyos/profile/profile.json` locally only.
  Finding: the degree→school→year sub-prompts are easy to misalign for a
  first-time user (scripted driver tripped once) — acceptable, watch in
  human testing.
- **Flag-based setup:** `--name/--email/--stage/--skills/--location/
  --grad-year/--ctc-floor` wrote a valid fresher profile in one command.
- **Error recovery:** missing email →
  `Error: setup: name and email are required — add --name/--email or complete guided setup…`
  exit 1, no partial/empty profile silently accepted. Good.

## 2. Discovery → eligibility → ranking (seeded store, offline)

Four synthetic postings scored for a fresher profile (Python/SQL/React,
Bengaluru, gradYear 2026, CTC floor ₹6,00,000):

| Posting | Score / verdict | Gates | Reading |
|---|---|---|---|
| Python Backend Engineer, "Freshers welcome" | 42 Weak Fit, pass | all PASS (compensation FLAG: not advertised) | Good match reads low because behavioral/career are *not evaluated* (0 contribution) — JSON explains; **table format does not** (`[42 · Weak Fit · pass=true verified=false]`) |
| Senior Python Engineer, "Minimum 5+ years required" | 25 Poor Fit, pass | PASS (seniority never vetoes, ADR-0012/0013) | User must learn `pass=true` ≠ recommended; band carries the signal |
| Python Engineer, "B.Tech CSE graduates only" | 18 Poor Fit, pass | PASS | Degree unevaluated (no scorer field); low score is incidental |
| Backend Engineer, "Must be a citizen of India" | 12 Poor Fit, **fail** | eligibility **FAIL** with quoted note | Correct hard stop; **no CV pack built**, `--compile` also skipped |

- **Quoted evidence:** gate FAIL notes quote the posting sentence
  (`eligibility requirement: "Must be a citizen of India…"`); dimension
  evidence quotes posting/skills verbatim. Unevaluated dimensions are
  labelled with the exact reason (`no judgment input or no quoted evidence;
  canonical weights applied, missing dimensions contribute 0`).
- **Verification honesty:** every evaluation carries
  `verified=false`, `liveness=not-checked`, `evidence_source=provided` —
  nothing claims live verification that did not happen.

## 3. Document generation

- `apply --batch` built `.md` + `.tex` + pitch + manifest per non-vetoed
  posting; manifest `claims: []`, `ungrounded: []`, page budget 1/1.
  Markdown fallback is honestly sparse for a thin profile
  (`(No matching bullets in profile)`) — no fabricated experience.
- `--compile` produced PDFs via XeLaTeX on this machine (doctor reports
  LuaLaTeX/moderncv/pdftotext availability). Without a LaTeX install the
  `.md` remains the deliverable (CI binary-smoke runs exactly that degraded
  path with `PATH=/usr/bin:/bin`).

## 4. Non-developer comprehensibility (agent assessment, not user testimony)

Works without a coding agent for: init → setup → doctor → apply → tracker →
report (all standalone binary, JSON or plain output). Risks for a
non-developer that human testing should probe first:

1. Table rank line (`pass=true verified=false`) is jargon; consider plain
   words ("eligible" / "not checked online").
2. Judgment-free scores cap low (best synthetic fresher match = 42 Weak Fit)
   — the incompleteness caveat exists in JSON gaps, not in table output.
3. `init`/`setup` ignore `--format json` (plain sentences) — friendly, but
   inconsistent with the JSON-contract claim for automation.
4. Empty-store `rank` returns `[]` exit 0 — correct, but a silent dead end
   for a user who expected apply-batch postings to appear ranked
   (documented smoke expectation; consider a hint line).

## 5. Verdict for this section

Workflow is operable end-to-end by the binary alone on macOS (this machine)
with honest labels and no fabricated content. **Human pass owed** before
marketing beyond technical early adopters; findings 1–4 are the probe list.
