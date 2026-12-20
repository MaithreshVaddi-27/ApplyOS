# Phase B — Profile Contracts

## Schema (unchanged)

`profile.json` schemaVersion 1, shared TS (`packages/docgen/src/profile.ts`) and Rust
(`crates/docgen`) — **no schema change in Phase B**:
`name, email, phone?, location?, summary?, stage?, gradYear?/graduationYear?,
stipendFloor?, ctcFloor?, noticePeriodDays?, timezone?, skills[], experience[]
{role, company, period, bullets[{text, source?}]}, education[] {degree, school, year?}`.

## Wizard mapping (answers → fields)

| Prompt | Field | Notes |
|---|---|---|
| Full name / email | `name` / `email` | Required; email re-prompted until `local@domain` |
| Phone | `phone` | Optional; ≥7 digits if given |
| Preferred location | `location` (single string) | Pre-existing single-string contract; multi-city is `--locations` on rank. Documented limitation, not redesigned |
| Stage | `stage` | Default `fresher` on Enter |
| Graduation year | `grad_year` **and** `graduation_year` (both, mirrors flags path) | Batch gate input; 1950–2100 |
| Degree + college | `education[0]{degree, school, year}` | Only when degree non-blank; profile info, **not** a gate |
| Skills | `skills[]` | Split on commas, trimmed, case-insensitive dedupe preserving first spelling |
| Stipend / CTC / notice | `stipendFloor` / `ctcFloor` / `noticePeriodDays` | Stage-conditional prompts only; flags path may set any |
| Summary | `summary` | Optional one-liner |
| Experience loop | `experience[]` | Role required to start an entry; company/period may be blank; bullet source set to `profile.json#experience` (honest provenance) |

## Validation layers

1. **Wizard layer (Rust-only UX):** ranges/positivity/email shape above. No TS wizard
   exists, so no cross-engine fixture applies — unit-tested in `wizard.rs`.
2. **Schema layer (shared parity, unchanged):** `validate_profile_value` (Rust) mirrors
   TS `validateProfile` field-for-field (H3 `parity_profile`); now enforced on **every**
   write path in Rust `setup` (flags, import+overrides, wizard). Warnings (e.g. source-less
   bullets) print to stderr; wizard bullets carry sources so they don't warn.
3. **Lenient reads preserved:** null counts as absent on read (older writers); writes omit
   nulls. Existing profiles load unchanged — verified by E2E round-trip (`05_…`).

## Migrations

None. No field added/removed/renamed; old `profile.json` files remain valid, and the
flags/`--from-profile` paths keep their exact prior write shape.
