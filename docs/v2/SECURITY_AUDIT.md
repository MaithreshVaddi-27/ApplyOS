# ApplyOS v2 — Security & Reliability Audit

## Controls Verified in Code & Tests

1. **SSRF & Malicious URLs (`crates/core/src/security.rs`, `crates/providers`)**
   - Per-hop DNS resolution gate blocks private, loopback, link-local, and metadata IP ranges.
   - IP-pinned connections survive DNS rebinding between check and connect.
   - Blocks HTTPS downgrade redirects, enforces hop caps, and re-checks `robots.txt` per hop.
   - Verified by 10+ adversarial unit tests in `applyos-providers`.

2. **Prompt Injection Defense (`crates/core/src/integrity.rs`, `crates/ai`)**
   - Detects zero-width chars, Unicode bidirectional override/isolate controls (Trojan-source), mixed-script Cyrillic/Latin confusables, HTML comments, hidden CSS (`display:none`, `visibility:hidden`, `font-size:0`, white text), fake LLM role delimiters (`system:`, `assistant:`, `<|im_start|>`, `[INST]`), and imperative override phrases.
   - `fence_untrusted_text` neutralizes embedded closing tags and wraps postings as explicit untrusted data before any AI call.
   - Exposed directly via `applyos-rs guard <file>`.

3. **Claim Provenance & Anti-Fabrication (`crates/core/src/provenance.rs`)**
   - Audits markdown story banks and prep notes for quantified claims.
   - Enforces explicit 4-state provenance (`source-backed`, `user-stated`, `derived-unverified`, `user-cannot-confirm`).
   - Exposed via `applyos-rs provenance <file>`.

4. **Secret Hygiene & Local PII Protection (`crates/ai`, `crates/core/src/pii.rs`)**
   - `AiConfig::status_summary()` reports only boolean `api_key_configured`; secret keys are never logged or printed.
   - Reversible local PII scrubber replaces emails, phone numbers, and custom tokens via `applyos-rs pii scrub/restore`.
   - All writes use `atomic_write` (sibling temp file + `sync_all` + `rename`).

5. **Budget & Cost Safety (`crates/ai`)**
   - `BudgetGuard` atomically enforces `max_requests`, `max_tokens`, and `max_cost_usd` before outbound API calls.
   - Defaults to `OfflineProvider` (zero network, zero cost).

6. **Human-in-the-Loop Submit Gate**
   - No automated form submission or email sending exists anywhere in ApplyOS v2.
