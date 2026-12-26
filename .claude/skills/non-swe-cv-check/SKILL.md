---
name: non-swe-cv-check
description: >
  Adapt competency framing, section structure, and ATS checks for non-software
  roles (product, design, data, finance, marketing, operations, healthcare,
  legal, research, and academia). Triggers on: non-tech resume, PM resume,
  finance CV, marketing resume, design resume, healthcare CV, academic CV
allowed-tools: Read, Glob, Grep
---

# Non-SWE CV & Competency Adapter

## Purpose

Ensure CVs and resumes serve **every discipline**, not just software engineers — using field-appropriate evidence, section order, and terminology while staying 100% ATS-readable and truthful.

## Discipline Framing Guide

| Discipline | Primary Evidence to Surface | Typical Section Focus |
|---|---|---|
| **Product / Strategy** | User outcomes, shipped roadmaps, trade-offs, adoption/retention (verified only) | Impact summary, Experience, Key Launches, Methods |
| **Design / UX** | Case-study links, research findings, accessibility outcomes, design systems | Portfolio link, Experience, Case Studies, Tools |
| **Data / Analytics** | Decisions influenced, models/dashboards shipped, data quality, reproducible analysis | Experience, Projects, Methods/Stack, Education |
| **Finance / Consulting** | Deal/audit/forecast scope, accuracy, regulatory/GAAP/IFRS context, verified savings | Summary, Experience, Credentials (CFA/CA/etc.), Education |
| **Marketing / Growth** | Funnel/channel experiments, CAC/LTV/conversion (verified only), campaign artifacts | Experience, Campaign Highlights, Channels, Tools |
| **Operations / HR / Supply** | Throughput, SLA, cost/time reduction, compliance, stakeholder scope | Experience, Core Competencies, Certifications |
| **Healthcare / Clinical** | Licensure, certifications, patient/study scope, safety protocols, publications | Licenses/Certs, Clinical Experience, Education, Publications |
| **Legal / Policy / Academia** | Bar admission, publications, grants, teaching, citations, writing samples | Credentials, Experience, Publications/Grants, Education |

## Mandatory Checks

1. **Zero invented metrics:** Run **`applyos_provenance`** / `applyos-rs provenance <file>` on drafted bullets (flag unverified numbers explicitly).
2. **No tech-only jargon bleed:** Do not force software keywords into non-SWE CVs; keep `echo-traps` clean.
3. **Final PDF ATS verification:** Verify the compiled PDF text layer with `python3 tools/verify_pdf.py <pdf> --check-ats` (check reading order, contact fields, and section headings).
4. **Honest gaps:** Report missing licensure, certifications, or required years clearly rather than disguising them.
