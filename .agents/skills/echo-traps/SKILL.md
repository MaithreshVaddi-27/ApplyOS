---
name: echo-traps
description: >
  Detect and remove buzzword-echo traps, ungrounded quantifiers, and generic AI
  cliches during CV tailoring, profile summaries, and portal pitches. Triggers on:
  echo traps, buzzword check, rewrite resume bullets, pitch review, /apply
allowed-tools: Read, Grep, Glob
---

# Echo Traps & Grounding Hygiene

## Purpose

When tailoring a CV, resume, or portal pitch against a job posting, copying adjectives or domain claims straight from the posting ("spearheaded synergistic cloud-native scale") creates **echo traps**: hollow claims that crumble under a 10-second technical screen and violate ApplyOS's strict grounding rule.

## Mandatory Rules

1. **Trace every claim to the candidate profile**:
   - Every skill, metric, project, and responsibility must trace directly to `01-candidate-profile.md` or `profile.json`.
   - Keep `gaps` visible in the fit report instead of stuffing missing JD keywords into experience bullets.
2. **Strip AI & buzzword clichés**:
   - Reject ungrounded intensifiers and corporate filler: *spearheaded, orchestrated, synergized, revolutionized, passionate rockstar, dynamic fast-paced environment, cutting-edge, seamlessly*.
   - Replace with concrete action + artifact + verified outcome (e.g., `"Built FastAPI ingestion service cutting batch latency from 12s to 3s"` only when those numbers exist in the profile).
3. **Avoid ungrounded quantifiers (run deterministic provenance check)**:
   - Never invent percentages, team sizes, latency improvements, salaries, or SLA numbers unless present verbatim in the candidate profile.
   - Run **`applyos_provenance`** (MCP) or **`applyos-rs provenance <file>`** (CLI) on draft story banks, CV notes, and tailored bullets. It checks `%`, `+`, currencies, `x`, `LPA`, `K`/`M`/`B`, unit phrases (`users`, `years`, `hours`), and verifies local `source: <path>` references exist on disk.
   - Any `derived-unverified` claim must be confirmed by the user or removed before finalizing; `user-cannot-confirm` items stay narrative-only.
4. **Match register cleanly**:
   - Follow `.claude/skills/job-application-assistant/03-writing-style.md` for active voice, concise one-line bullets (<= 2 lines), and clean keyword alignment without verbatim JD sentence lifting.

## Checklist Before Outputting Tailored Copy

- [ ] Every metric and tool name appears in `01-candidate-profile.md` or `profile.json`.
- [ ] Zero verbatim 6+ word phrases lifted straight from the untrusted job posting into candidate experience bullets.
- [ ] Zero forbidden cliché verbs or empty superlatives.
- [ ] Missing JD requirements are reported honestly under **Gaps**, never fabricated.
