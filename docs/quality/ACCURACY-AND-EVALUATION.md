# Accuracy, Trust & Evaluation Architecture

> **Core Invariant:** *Factual accuracy is enforced by deterministic code and fail-closed gates — never by prose instructions asking an LLM to "please be accurate."*

---

## 1. Current State vs. Target Trust Guarantees

| Capability | Verified Today in `v2` (`135d901`) | Gaps Found | Target Guarantee |
|---|---|---|---|
| **Claim provenance** | `crates/core/src/provenance.rs` (4-state markers: `source-backed`, `user-stated`, `derived-unverified`, `user-cannot-confirm`) | Misses `LPA`, bare `K/M/B`, `users`, `years`; `source: anything` accepted without checking file existence | Expanded claim extractor (currency/scale/counts/durations) + verified file/URL artifact hash check |
| **CV fact consistency** | Grounded profile checks + manual drafter-reviewer specs | No fail-closed AST diff gate against master profile (same gap as `career-ops` RFC `#1411`) | Structured `CvAst` + fail-closed verifier requiring verbatim match, declared reversible term-swap, or explicit approval |
| **ATS PDF check** | `verify_pdf.py` + `applyos-docgen` PDF text check (requires `pdftotext`/LaTeX) | No unified Rust-callable corpus of corrupted/scrambled/image-only PDF fixtures yet | Mandatory post-render PDF text-layer check (≥98% token round-trip recall + reading order + contact/section checks) |
| **Posting integrity** | `crates/core/src/integrity.rs` (zero-width, bidi, confusables, hidden CSS, role delimiters) | **UTF-8 char-boundary panic bug** on multi-byte / case-expansion chars; case-sensitive fence escaping | Char-safe slicing + 10,000-input fuzz suite + case-insensitive typed `UntrustedText` fence |
| **Job matching** | Deterministic 9-gate + 4-dim rubric (`framework/scoring.json`) + `parity_fixtures.rs` | English-only `language` gate; `"technical"` framing; no non-SWE/multilingual eval corpus | Schema v2 rubric + word-boundary/negation matcher + separate evidence confidence (`high`/`medium`/`low`) |
| **AI structured outputs** | `parse_structured_json` in `crates/ai/src/lib.rs` (unused by CLI) | No JSON Schema validation, retry loop, or refusal handling | Strict JSON Schema validation + bounded repair retry + graceful fallback to `unknown` |

---

## 2. Provenance Model (Data, Claims & Confidence)

### 2.1 Four-State Provenance for Candidate Claims
Every quantified claim, credential, title, date, or tool assertion in a Master Profile, CV, Cover Letter, or Story Bank carries one explicit provenance state:

1. **`source-backed`** — Traceable to a local verifiable artifact (diploma, transcript, published repo/PR, offer letter, saved CV export) with path + `sha256` + quoted excerpt.
2. **`user-stated`** — Explicitly confirmed by the user without an external document artifact (e.g., internal metric from a closed employer), stamped with confirmation timestamp.
3. **`derived-unverified`** — Extracted/inferred by an automated parser or LLM (e.g., *"40% latency reduction"* without source tag). **Blocks `ready` application status** until promoted or removed.
4. **`user-cannot-confirm`** — Explicitly marked unconfirmable by the user. **Excluded from generated CVs and cover letters.**

### 2.2 Opportunity Extraction Provenance
Every extracted job posting field stores field-level origin metadata inside `opportunity_snapshots` and `evaluations`:
- **Source identity:** connector ID, canonical URL, fetch URL, HTTP status, `fetched_at` UTC, `extractor_version`, raw payload `sha256`.
- **Epistemic tag per field:**
  - `verified` — Explicitly stated in structured API/JSON-LD or exact quoted JD span.
  - `inferred` — Derived heuristically or by LLM (e.g., inferred seniority from title/responsibilities).
  - `unknown` — Absent or ambiguous in posting (never silently guessed as `"Remote"` or `"0–2 years"`!).

---

## 3. Fail-Closed Resume & Cover Letter Verification

Learning directly from `career-ops`'s reactive 6,280-line regex `verify-cv-facts.mjs` churn (`#4394`, `#4004`) and open RFC `#1411`:

1. **Structured `CvAst` instead of free-form regex diffing:**
   - Every section entry (`role`, `company`, `start_date`, `end_date`, `location`, `degree`, `skill`, `bullet`) links to its `profile_claim_id`.
2. **Three legal bullet transformations (anything else FAILS closed):**
   - **Verbatim** from an approved `profile_claim` (`source-backed` or `user-stated`).
   - **Declared reversible term-swap** (e.g., normalizing acronym expansion `"K8s"` ↔ `"Kubernetes"` or shortening prose while preserving all entities, tools, numbers, dates, and scope verbs).
   - **Explicitly user-approved edit** recorded with timestamp & diff before PDF build.
3. **Hard-stop checks that fail the build before PDF export:**
   - New numeric metric not present in linked claim (including `LPA`, `$`/`€`/`£`/`₹`, `K/M/B`, `%`, `x`, headcount, durations).
   - New skill/tool/framework/certification absent from Master Profile.
   - Mutated employer name, title seniority escalation (e.g., `"Intern"` → `"Engineer"`), or date shift.
   - Cover letter or form answer asserting experience missing from `profile_claims` or `question_memory` (quote-verified).

---

## 4. Post-Render PDF ATS Verification

Unlike `career-ops`'s `verify-ats.mjs` (which inspects **pre-render HTML only**), ATS validity MUST be measured on the **extracted text layer of the final compiled PDF** — because real ATS parsers ingest the PDF, not the template source.

Mandatory checks (`ats_pdf.rs` + `verify_pdf.py` cross-check):
1. **Extractable text exists** (rejects rasterized/image-only PDFs).
2. **Token round-trip recall ≥ 98%** comparing expected `CvAst` normalized tokens against extracted PDF text (catches dropped glyphs, broken ToUnicode CMaps, ligature corruption such as `fi`/`fl`).
3. **Reading-order check** (ensures headings and bullets extract in logical top-to-bottom order — rejects scrambled multi-column layouts).
4. **Contact & section detection** (email, phone/links, Education, Experience/Projects, Skills parse cleanly).
5. **Font embedding & hidden-text guard** (no white-on-white keyword stuffing, no microscopic `0pt` text, valid UTF-8 output).
6. **Page-count & overflow guard** (explicit page target; writes overflow warning instead of silently truncating).

---

## 5. Stale, Duplicate, Repost & Fraudulent / Ghost-Job Detection

All flags are **evidence-backed and inspectable** — never opaque black-box rejections.

| Signal Class | Concrete Evidence Signals Checked | Action |
|---|---|---|
| **Duplicate / Cross-Listing** | Canonical RFC 3986 URL key (conservative parameter stripping), ATS requisition ID, Workday repost-suffix stripping, normalized company + title + content fingerprint | Merge into canonical opportunity cluster, preserving all source URLs |
| **Stale / Closed** | Zero-token liveness check (HTTP 404/410, ATS closed JSON flags, explicit `"no longer accepting"` markers), past `deadline_at`, age > configured threshold | Mark `closed` or `stale`; never waste LLM tokens evaluating dead listings |
| **Repost / Ghost-Job Signals** | Repeated re-creation of same req/fingerprint over >60–90 days, missing role specifics/team/scope, generic evergreen boilerplate, contradictory experience/comp ranges, known layoff cross-note (when cited) | Attach `legitimacy_tier` (`high_confidence`, `caution`, `suspicious`) + exact signal list; **never silently mutate numeric fit score** |
| **Scam / Fraud Signals** | Demands payment/fees/equipment purchase, unverified personal-email application only, mismatched company domain vs claimed brand, unrealistic pay-for-task wording | Prominent `WARNING` banner + quarantine from shortlist |

---

## 6. Automated Evaluation Datasets & Regression Gates (`evals/`)

Every workflow gets versioned, anonymized, local test corpora wired into CI (zero paid LLM calls required for deterministic suites; optional opt-in live-model eval runner for prompt changes).

| Suite (`evals/`) | Contents (Target Initial Size) | Automated Gate / Metric |
|---|---|---|
| `evals/injection/` | 60+ adversarial JDs (zero-width, bidi Trojan-source, Cyrillic/Greek homoglyphs, hidden CSS, HTML comments, SVG/script, fake role delimiters, mixed-case closing tags, encoded instructions) | **100%** detection; **0** UTF-8 panics; **0** unescaped fence breakouts |
| `evals/hallucinations/` | 80+ mutated CV/cover-letter pairs (inflated metrics, `LPA`/`K`/`M`/`%` swaps, invented tools, title escalation, shifted dates, unconfirmed stories) | **100%** rejection by `fact_gate` & `provenance` with exact offending token |
| `evals/ats_pdf/` | 25+ PDFs (clean LaTeX, Typst, CJK/Unicode, ligatures, image-only, two-column scrambled, overflow, hidden white text) | **100%** failure on bad fixtures; **≥98%** token recall on clean fixtures |
| `evals/matching/` | 100+ job↔profile pairs across students, freshers, switchers, experienced, non-SWE (PM, Design, Finance, Ops, Biotech), multilingual (`en`, `de`, `hi`, etc.), substring traps (`"Rust"` vs `"Zero Trust"`, `"DeFi"` vs `"Defined"`) | **0** substring false positives; deterministic bit-identical scores; 100% hard-stop gate accuracy |
| `evals/dedupe/` | 500+ real-pattern ATS URLs (Greenhouse, Lever, Ashby, Workday, SmartRecruiters, tracking params, regional subdomains, Workday reposts) | **0** silent false merges; **≥95%** recall on true duplicates |
| `evals/legitimacy/` | 40+ stale, reposted, closed, evergreen ghost, and scam-pattern listings | **≥95%** closed/stale accuracy; **≥90%** scam-flag precision |
| `evals/parity/` | Golden legacy `v1` fixtures (migrated from `tests/fixtures/parity/`) | **100%** parity until `v1` adapter retired |

> **Honest status:** Currently, `tests/fixtures/parity/`, `tests/fixtures/robots_cases.json`, and `applyos/evals/` exist in the repo. Expanding into the full `evals/` corpora above is scheduled across **P1–P2** — no accuracy numbers are claimed for unbuilt fixtures.

---

## 7. Tracking Metrics Over Time (No Vanity Numbers)

Every release checks and publishes reproducible quality reports generated strictly from `evals/`:
- **Prompt-injection catch rate** & **false-positive rate** on benign multilingual JDs.
- **Hallucination escape rate** on mutation corpus (target: `0%`).
- **Post-render PDF ATS token recall** (median + minimum across clean templates).
- **Eligibility gate precision/recall** (split by student/fresher/experienced/remote/non-SWE).
- **Average prompt byte/token footprint** per evaluation (target: `<25%` of `career-ops` `oferta.md`).
- **Real-world outcome calibration (local only, user's eyes only):** callback rate by score band & CV version (validates whether high-scored roles actually correlate with interviews — guarding against the `Jobscan` score trap!).
