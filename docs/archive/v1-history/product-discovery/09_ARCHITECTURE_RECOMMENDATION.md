# 09 — Architecture Recommendation

## Target shape (smallest useful, from decisions)

```
input/ ──▶ guided wizard (Rust) ──▶ profile (md source of truth + JSON twin)
                                        │
agents (any runtime) ──judgment JSON──▶┤
                                        ▼
Rust binary (CORE): setup │ scrape │ verify(top-N fetch) │ rank │ apply-pack │ tracker │ report │ mcp
  ├─ providers: existing SDK boards (frozen surface)     ├─ scoring: framework/scoring.json (unchanged)
  ├─ verify: liveness + full-JD deterministic gate re-check (zero-token)
  └─ docgen: grounded pack; LaTeX (dev) + Markdown/HTML (default for guided users)
TS engine: FROZEN reference (fixtures/evals remain runnable; no new features)
Specs (.claude/): judgment/drafting/review workflow layer for agents — unchanged contract
Python tools: guards/parity/eval harness — unchanged
```

## Decisions embedded

- **Rust is the deterministic core** (decided): single binary, 3-OS CI/release already real,
  SQLite+FTS5 present. TS freezes as reference; port only surfaces P0 needs (wizard lives in
  Rust from day one; docgen fallback render reviewed against TS pack semantics + fixtures).
- **No built-in LLM** (decided): engines stay deterministic; agents supply versioned judgment
  JSON. Guided mode labels unevaluated dimensions instead of pretending completeness.
- **Verification is a fetch+rules stage**, not a model stage: reuse core fetch policy
  (SSRF guards, robots, timeouts/retries/pacing), bounded to top-N, cached.
- **State stays files + existing SQLite project mode.** No new store, no server, no port.
- **MCP remains the only agent-tool surface**; new tools (verify) inherit CLI gates.

## Migration order (each step independently shippable, parity-gated)

1. Eval corpus expansion + baselines (TS or Rust runners) — measure first.
2. Rust: liveness/verify surfaced in rank output (TS reference fixtures pin semantics).
3. Rust: guided wizard writing existing profile files (validate via existing profile reader).
4. Rust: fallback pack render (manifest verifier shared/fixtures).
5. TS freeze announcement in `IMPLEMENTATION_STATUS` + contributor docs; TS CI becomes
   reference-fixture CI, then retired when Rust coverage matches per-surface checklist.

## Risks & mitigations

| Risk | Mitigation |
|---|---|
| TS-only logic lost in freeze (docgen depth, eval runners) | Per-surface inventory before freeze; port-or-retire recorded per item |
| Rust test count (45) << TS (887) | Fixture parity (H3 pattern) per ported unit; no port without shared cases |
| Windows surprises for guided users | 3-OS CI already; binary-smoke job; avoid shelling out in guided path |
| Scope creep via outcome intelligence | Same surfaces only (report/tracker/questions); no new commands (decided freeze) |
