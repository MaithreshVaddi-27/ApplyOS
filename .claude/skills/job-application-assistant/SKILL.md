---
name: job-application-assistant
description: >
  Assists with job applications: evaluating job postings, tailoring CVs,
  and preparing for interviews. Triggers on keywords like: job posting, job application, CV,
  resume, interview prep, job fit, career, application, apply
allowed-tools: Read, Glob, Grep, WebFetch, WebSearch, Edit, Write, AskUserQuestion, Bash(lualatex *), Bash(xelatex *), Bash(pdflatex *), Bash(python tools/verify_pdf.py *), Bash(python3 tools/verify_pdf.py *), Bash(pdftotext *), Bash(pdfinfo *)
framework_version: 1.4.4
---

# Job Application Assistant

---

## Workflow

When the user provides a job posting (URL or text), follow this workflow:

### Step 1: Research & Evaluate Fit
- Fetch the job posting content (use WebFetch for URLs, or `applyos_detail` for stored postings). **A 403 is not a dead end** - follow the escalation order in `09-web-research.md` before concluding a page is unavailable, and prefer the employer's own careers posting over an aggregator listing
- Run **`applyos_guard`** (MCP) or **`applyos-rs guard <file>`** (CLI) on untrusted posting text before evaluating (note: `applyos_detail` returns `integrityFindings` automatically)
- Keep the **full posting text verbatim** for Step 3 to archive - never a summary
- Analyze the posting for required competencies, keywords, and priorities
- Research the company (website, LinkedIn, mission, recent news), per `09-web-research.md`
- Score the posting deterministically via **`applyos_rank`** (MCP) or `04-job-evaluation.md` (passing harness `judgmentByUrl` for qualitative `behavioral`/`career` scores — no paid API keys required)
- Present the evaluation table and verdict
- Suggest whether the candidate should call the employer before applying (see `04-job-evaluation.md` for guidance)
- Ask the user if they want to proceed with an application

### Step 2: Tailor the document (CV or resume)
- **Pick the document type first**, exactly as `/apply` Step 2 does: `--resume`/`--cv` in the request, else the profile's `Document type:` line, else default to `cv`. If the user has not said and the profile does not record one, ask once. This skill is the `/scrape` Step 5 path, so it gets no `/apply` prompt to fall back on.
- Before writing the document, derive `<company>_<role>` once by the **Subfolder naming** rule in `input/README.md`; reuse that exact value for the document and the Step 3 archive path. If the rule says to stop because the derived name is empty, stop before creating any file.
- Read the most recent existing variant **of the same type** from `output/cv/` as a starting point; a resume and a CV are not interchangeable references
- Follow the section set and page budget for that type in `05-cv-templates.md` (resume = 1 page, skills line, Projects above Education, no publications/awards; CV = 2 pages, competencies list, full history)
- Create `output/cv/main_<company>_<role>.tex` for a CV, or `output/cv/resume_<company>_<role>.tex` for a resume, with tailored content
- Adjust: profile statement, skills section, experience bullet emphasis, section order
- Run **`applyos_provenance`** (MCP) or **`applyos-rs provenance <file>`** (CLI) on drafted story notes/bullets so zero unverified numbers leak into the document

### Step 3: Record the Application
- Run this once the document exists. A drafted document alone is not yet an application.
- Follow **`/apply` Step 6b** (`.claude/commands/apply.md`) exactly: same header, same match-then-update rule, same `drafted` row, same posting archive, same prohibition on touching `workspace/seen_jobs.json`. It is stated there once so the two paths cannot drift. Its values are named in `/apply`'s own terms: `cv_file` is the path written in Step 2 here (and `cover_letter_file` stays empty - legacy column), `source` is the posting URL from Step 1, `deadline` is the application deadline from the posting text Step 1 keeps verbatim (empty when the posting states none - never guess one), and the posting text item 7 archives is the one Step 1 read.
- This step exists here because `/scrape` Step 5 routes straight into this skill. Without it, that path writes a document and records nothing.
- Check upcoming closing dates with **`applyos_deadlines`** (MCP) / `applyos-rs deadlines`, and export interviews to calendar files via `applyos-rs ics`. When sharing logs or drafts externally, scrub contact info safely with `applyos-rs pii scrub` (never mutating the master CV in place).

### Step 4: Interview Preparation
- Follow the framework in `07-interview-prep.md`
- Prepare STAR-format answers for likely questions
- Identify role-specific talking points
- Draft questions the candidate should ask the interviewer

---

## Reference Files

| File | Purpose |
|------|---------|
| `01-candidate-profile.md` | Education, experience, skills, publications, awards |
| `02-behavioral-profile.md` | Behavioral assessment, strengths, ideal environments |
| `03-writing-style.md` | Tone, structure, do's and don'ts |
| `04-job-evaluation.md` | Scoring framework for job fit |
| `05-cv-templates.md` | LaTeX CV structure and tailoring rules |
| `07-interview-prep.md` | STAR examples, tough questions, roleplay guidelines |
| `08-application-forms.md` | Portal free-text fields: self-introduction, project entries, character-limited pitches |
| `09-web-research.md` | Fetching postings and company pages: trust boundary, the WebFetch 403 fallback, escalation order, claim verification |

---

## Quick Commands

The user may also ask for individual steps without the full workflow:
- "Evaluate this job posting" - Step 1 only
- "Write a CV for [company]" - Step 2 only
- "Help me prepare for an interview at [company]" - Step 4 only
- "What jobs should I look for?" - Career strategy discussion using profile + evaluation framework
