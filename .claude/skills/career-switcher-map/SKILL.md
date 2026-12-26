---
name: career-switcher-map
description: >
  Translate transferable skills from a prior field into target-role evidence,
  identify honest gaps, and propose concrete bridge projects for career switchers.
  Triggers on: career switch, career change, transferable skills, pivot role, transition plan
allowed-tools: Read, Glob, Grep
---

# Career Switcher Transferable-Skills Map

## Purpose

Help career switchers (e.g., teaching, ops, sales, science, finance, support, military → product, data, engineering, design, ops, etc.) compete honestly on verified evidence — without inventing fake titles or hiding real gaps.

## Workflow

1. **Ground in verified inputs**:
   - Load the candidate master profile (`01-candidate-profile.md` or `profile.json`) and target postings (`applyos_detail` / `applyos_upskill` MCP tools).
   - Run **`applyos_guard`** on any untrusted posting text before extracting requirements.
2. **Build the Transferability Matrix**:
   For each core requirement in the target role, classify honestly:
   - **`Direct match`** — Proven in prior work (cite exact artifact/project).
   - **`Transferable`** — Same underlying competency in a different domain (explain the bridge plainly, zero hype).
   - **`Gap`** — Genuinely missing; list the smallest concrete proof-of-work project or credential that closes it.
3. **Draft honest bridge plan (1–3 small portfolio pieces)**:
   - Each bridge project must produce a real, inspectable artifact (repo, memo, case study, dashboard, design spec) — never resume fluff.
   - Recommend **which** bullets from the old role deserve prominence and **which** jargon to translate into target-role plain English.
4. **Verify honesty**:
   - Run **`applyos_provenance`** on any drafted narrative or quantified bullets.
   - Confirm zero fabricated experience, inflated seniority, or renamed job titles.
