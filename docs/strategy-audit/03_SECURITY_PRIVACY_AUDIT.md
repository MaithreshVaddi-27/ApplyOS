# 03 — Security & Privacy Audit

> **Method:** read `SECURITY.md`, `docs/security/{threat-model,privacy,security-testing}.md`,
> `tools/security_guards.py` (executed: OK), `applyos-rs/crates/core/src/security.rs`,
> provider fetch paths in Rust/TS/portal CLIs, permission files, `.gitignore`, CI.
> Personal files not read. **No live exploitation attempted** — SSRF findings are
> code-verified, exploitability ratings are analyst judgement.

## Threat model in one paragraph (Verified, restated from repo)

An LLM agent with file access reads untrusted posting text alongside the candidate's
profile/tracker. Assets: profile files (`01–09*.md`, `CLAUDE.md` — *tracked by design*),
tracker CSV, `salary_data.json`, application archives, search history. Boundaries:
agent↔boards (honest UA, robots, caps), agent↔MCP (capability bindings, approval),
agent↔model provider (**outside repo control** — context leaves the machine under the
provider's policy), candidate↔public repo (must use a private fork; `/setup` writes
into tracked files). Five residual risks are stated in `threat-model.md`; they are
honest and remain the frame below.

## Findings

### S1 — MEDIUM / High confidence — SSRF in standalone portal `detail` commands
**Verified** (auditor spot-checked internshala/naukri/wayup; subagent verified wellfound):
`.agents/skills/{internshala,naukri}-search/cli/src/commands/detail.ts:normalizeTarget`
and `wayup-search/.../detail.ts:buildDetailUrl` return any `http(s)://` argument
verbatim (`trimmed.split("?")[0]`), then fetch with `redirect:"follow"`.
No hostname allowlist, no private-IP check. Contrast (good patterns already in repo):
`linkedin-search` rebuilds URL from numeric ID; `cutshort-search` extracts slug only;
`careers-search/cli/src/detect.ts` anchors regex per board; Rust validates per-request
*and* per-redirect (`providers/src/lib.rs:75-88`, ≤5 hops, 8 MiB body cap).
**Impact:** if an agent/user is steered to pass a URL taken from a posting body — the
exact action `posting-guard` forbids in prose — the CLI fetches LAN/metadata endpoints
from the candidate's Mac and parses the response as job text. Likelihood is gated by
the instruction-level defence (S3), so severity is Medium, not High.
**Fix (Recommendation, Effort S, P0 security):** port the `careers-search` anchored-host
pattern (or Rust `validate_public_url` logic) into the 4 CLIs + tests asserting
`http://127.0.0.1/…`, `http://169.254.169.254/…`, lookalike hosts are rejected.
This is the single highest-value hardening item in this audit.

### S2 — MEDIUM / High — SSRF validation gaps in engine fetch paths
- **Rust:** `validate_public_url` (`security.rs:66-86`) blocks literal loopback/RFC1918/
  CGNAT/link-local incl. `169.254.169.254`, TEST-NETs, ULA, v4-mapped v6, `.local/.internal`,
  non-http(s); `detect_board_host` is suffix-safe. **Gap:** hostnames *resolving* to private
  IPs pass — no DNS resolution/rebinding defence in `providers/{lib,boards,ats,enterprise}.rs`.
  Plain `http://` allowed. (Hypothesis H-A1: needs neighbour-stub reproduction.)
- **TS engine:** `packages/core/src/fetch.ts` and `packages/provider/src/fetch.ts` have
  **no SSRF check at all** — currently safe only because base URLs are fixed constants and
  slugs are `encodeURIComponent`'d (verified greenhouse/lever/ashby). Any future
  URL-taking provider inherits the hole. Defence-in-depth: add the Rust rule set to the
  shared TS fetch, once, with tests.
- **`tools/fetch_page.py` / `robots_check.py`:** any-host by design (bounded size/deadline,
  fail-closed robots) — acceptable for explicit operator tools; document the boundary.

### S3 — HIGH inherent / High — prompt-injection defence is instruction-only
`SECURITY.md:13-17`, threat-model residual #1, `posting-guard/SKILL.md` (27 lines;
`allowed-tools` includes WebFetch/WebSearch, which sit **outside** the Bash allowlist).
No code-level sanitiser strips instructions/hidden text before posting text reaches
the model. Upstream ai-job-search now ships a deterministic integrity gate (hidden
text, invisible chars, instruction-shaped lines); ApplyOS has no equivalent gate —
**Verified gap**. This is honestly documented, not hidden; it remains the primary
residual risk for every agent runtime. Mitigation path (Recommendation): borrow the
*idea* (deterministic pre-screen, surface verdict to user, drop hidden-text spans)
before borrowing any code; it composes with S1's fix (never fetch posting-body URLs).

### S4 — MEDIUM (documented) / High — personal profile in tracked files
`CLAUDE.md` + `01–09*.md` are tracked by design; CI `placeholder-integrity`
(`ci.yml:422`) runs **only** on `MaithreshVaddi-27/ApplyOS`, so private forks (the
recommended deployment) get no check. `.gitignore` is strong: depth-independent twins
(`**/workspace/…`, `**/input/…`, `**/profile.json`) guard the cwd hazard, negations
pinned by `security_guards.py`. `output/research/*.md` intentionally tracked
(shareable notes); `*.json` caches ignored.
**Verified live risk:** `applyos doctor` WARNs this checkout's `origin` is the public
template repo — correct behaviour; users must heed it. OfferOS comparison: its key
store is plaintext-at-rest by stated design; ApplyOS stores **no provider keys at all**
(env-only, `.env` gitignored) — a genuine advantage to preserve.

### S5 — LOW–MED / High — permissions: strong, with two frictions
`.claude/settings.json` (24 narrow entries) ↔ `opencode.json` (23; diff = `Skill(...)`)
parity + no-hooks + no-`bypassPermissions` enforced by guards (executed OK).
Gaps: (a) `applyos`/`applyos-rs` binaries and `lualatex`/`tools/fetch_page.py` are **not**
allowlisted — fail-safe (prompting) but diverges from the AGENTS.md invocation contract;
(b) Gmail/Notion MCP servers are runtime-provided, not in repo — **unaudited surface**
(Phase 8 capability bindings + approval-gated writes are the mitigation; degraded
manual mode exists). `.agents/mcp.json` → single stdio `applyos-rs mcp`, 6 read-mostly
tools (`doctor/rank/detail/tracker_list/upskill/interview_prep`), no listener — good.

### S6 — LOW / High — UA honesty drift
Engine/Rust/SDK send honest UAs (`applyos/0.1 (personal use)`). Six standalone CLIs
send browser `Mozilla/5.0 … Chrome/124–126` UAs; `tools/fetch_page.py` sends Chrome/140
(documented WAF-retry purpose, robots-gated). Risk is ToS/ban exposure, contradicting
the README "honest UA" claim for those CLIs. Recommendation: align standalone CLIs to
honest UA where the board allows; where a board demonstrably requires browser UA,
document it per-board in `url-reference.md` (as fetch_page.py does).

### S7 — LOW / Medium — supply chain
Portal CLIs: zero runtime deps (verified manifests); dev-only `typescript`/`@types/bun`.
**No tracked portal `bun.lock`** (gitignored; CI `bun install` unfrozen, `ci.yml:341`)
vs `applyos/bun.lock` tracked + `--frozen-lockfile`; Rust `Cargo.lock` tracked + CI
`--locked`, but ranges loose in `Cargo.toml`. No `cargo audit`/`bun audit` job;
`dependency-review` soft-skips if Dependency Graph disabled (PR-only, high-severity);
`pip install pyyaml` unpinned; `texlive:latest` unpinned. Actions SHA-pinned,
`permissions: contents: read` — good. Lifecycle-script guard scans `.agents`+`applyos`
but not `examples/` (currently clean). OfferOS contrast: it *pins* gates locally
(pre-push: lint/fmt/types/tests/builds); career-ops requires CodeQL + CodeRabbit.
Recommendation (P2): track portal lockfiles or pin in CI, add `cargo audit` +
`bun audit` (advisory, non-blocking first), pin `pyyaml`.

## Privacy posture (Verified)

- No telemetry, no phone-home, no server, no port (doctor's `--check-remote` is the
  only opt-in external call). Search queries sent to boards are generic by design.
- `/notion-sync`: filenames only, one-way. `/gmail-sync`: proposes, never writes
  before approval. Follow-ups: drafts only, max two (`/outcome`).
- **Residual (stated):** model provider sees whatever the agent prompts with
  (S3/threat-model #4) — ApplyOS cannot prevent it; minimising context
  (`rank_state.py candidates` projection, 14-day research cache) is the control.
- Accessibility note: HTML report is self-contained (inline SVG, no CDN) — good for
  offline use; no automated a11y check exists for it (Gap, Low).

## Benchmark security comparison (Verified from their SECURITY/architecture docs)

| | ApplyOS | career-ops | OfferOS |
|---|---|---|---|
| Injection defence | Instruction-level + allowlist (S3 gap: no integrity gate) | Modes instruct; liveness zero-token | **Code-level**: quote-verification server-side; refusal pre-model; scraped text fenced |
| Local server | None (CLI/TUI/MCP-stdio) | None core (Go TUI local) | **Localhost Next.js + loopback/Origin guard** — well-designed, still a network surface |
| Secrets | None stored; env-only | None stored (local/free models documented) | Plaintext at rest, 0700/0600, stated accepted risk |
| Extension | None | Playwright-driven fill (local) | `<all_urls>` since 2026-08-12, stated with mitigations |
| Enforcement | **CI guards on allowlist/gitignore/manifests** | CodeQL required, CodeRabbit review | Tests pin stated properties (~2,500 tests claimed) |

**Takeaway:** ApplyOS's *policy* enforcement is the strongest of the three; its
*content* enforcement (S1/S3) is the weakest. Close S1+S3 before adding any
browser/autofill surface (§05) — OfferOS shows the code-level patterns exist.

## Mitigation priorities

| Item | Severity | Effort | Priority |
|---|---|---|---|
| S1 portal-detail host allowlist + tests | Medium | S | **P0** |
| S3 deterministic posting integrity gate (hidden text/instructions) | High inherent | M | **P0/P1** |
| S2 TS fetch SSRF parity with Rust; DNS-rebinding test | Medium | M | P1 |
| S7 lockfiles/audit/pins | Low | S | P2 |
| S5 allowlist alignment (binaries, lualatex) behind guards | Low–Med | S | P2 |
| S6 UA honesty alignment/documentation | Low | S | P2 |
