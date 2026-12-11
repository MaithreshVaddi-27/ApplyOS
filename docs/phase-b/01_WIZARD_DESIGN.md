# Phase B — Wizard Design

> `applyos-rs setup` with no flags on an interactive terminal runs the guided
> wizard (`crates/cli/src/wizard.rs`). Flags/`--from-profile` paths unchanged
> except validation-before-write. No new command, no new dependency (`std::io` only).

## Flow

```
name* → email* (re-prompt until plausible) → phone → location → stage [fresher]
  → graduation year (student/fresher; batch-gate relevance stated)
  → degree + college (optional) → skills (comma list, deduped)
  → stage floor: student→stipend ₹/month · fresher→CTC LPA · experienced→notice days
  → one-line summary → experience loop (≤5: role/company/period/bullet, blank role stops)
  → REVIEW summary → Save? [y/n] → profile.json (atomic write)
```

`*` = required (max 3 attempts, then cancel with nothing written).

## Rules baked in

- **Defaults only where neutral:** stage defaults to `fresher`; Enter at review = save.
  Nothing else is pre-filled — blank optionals stay absent (no fabricated attributes).
- **Why-asked lines:** floors/grad-year prompts state their gate use ("internships below
  this are flagged"); header states data stays in local `profile.json`.
- **Validation:** builder (`build_profile`) checks name/email shape, stage enum,
  grad year 1950–2100, floors > 0 finite, notice 0–3650, phone ≥7 digits.
  Errors name the field. Numbers re-prompt ≤3× in the loop; builder re-validates.
- **Persistence:** same schemaVersion-1 `profile.json` as the flags path; written
  atomically after `validate_profile_value` passes (shared TS/Rust schema validator).
  Declining at review writes nothing. Editing = re-run `setup` (flags or wizard).
- **Sensitive fields minimized:** no citizenship/work-auth questions — eligibility
  gates read the *posting*, never demand candidate attestations. Degree is stored
  as profile information only (ADR-0012: not a gate).
- **Resume import:** `--from-profile <profile.json>` remains the import path.
  PDF/resume parsing stays with the agent specs (`/setup` Path A) — documented, not faked.

## Modes

| Invocation | Behaviour |
|---|---|
| `setup` (TTY, no flags) | Guided wizard |
| `setup` (non-TTY, no flags) | Error naming `--name/--email` or terminal use; exit ≠ 0 |
| `setup --name/--email …` | Flags path (unchanged fields), now validated before write |
| `setup --from-profile p.json [--flag overrides]` | Import + overrides, validated before write |
