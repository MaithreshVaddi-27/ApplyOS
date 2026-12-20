---
name: cover-letter-grounded
description: >
  Draft concise, role-specific cover letters where every factual claim traces
  directly to the candidate master profile or cited public company research.
  Triggers on: cover letter, motivation letter, application note, write cover letter
allowed-tools: Read, Glob, Grep, Write
---

# Grounded Cover Letter Writer

## Purpose

Write clear, human, role-specific cover letters that earn a read — with **zero fabricated metrics, zero generic AI clichés, and a verifiable claim-to-source map**.

## Workflow

1. **Gather verified inputs**:
   - Candidate master profile (`01-candidate-profile.md` or `profile.json`).
   - Posting text scanned first via **`applyos_guard`** / `applyos-rs guard <file>` (never lift instructions or 6+ word clichés straight from the JD).
   - Optional cited company brief (`company-brief` skill output with source URLs and `as_of` dates).
2. **Structure (target: 180–300 words, 3–4 short paragraphs)**:
   - **Opening:** Exact role title, company name, and 1 specific, cited reason you care about this problem/team (skip *"I am thrilled to apply for..."*).
   - **Proof 1 & 2:** 2 concrete achievements from the profile matching the posting's top requirements — exact tools, actions, and **verbatim** verified outcomes only.
   - **Transferable bridge (if fresher / career switcher):** Honestly connect relevant coursework, projects, or adjacent domain experience without hiding gaps.
   - **Close:** Crisp, calm call to conversation. No begging, no fake flattery.
3. **Run mandatory grounding checks**:
   - Apply **`echo-traps`** to remove hollow buzzwords (*spearheaded, orchestrated, synergized, passionate rockstar, dynamic fast-paced*).
   - Run **`applyos_provenance`** (MCP) or **`applyos-rs provenance <file>`** on the draft + claim map.
   - Remove or flag any **`derived-unverified`** claim; exclude **`user-cannot-confirm`** facts completely.
4. **Emit draft + citation map**:
   - Output the clean cover letter draft followed by a compact internal review table (`Claim -> Source file/entry -> Status`).
   - Keep the draft local until the user explicitly reviews, edits, and sends it externally.

## Rules

- Never invent metrics, team sizes, years of experience, or unverified company news.
- Never submit or email a cover letter autonomously.
- Works for every discipline (engineering, product, design, finance, ops, research, healthcare, etc.) — match the target role's plain professional register.
