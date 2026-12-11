# CLAUDE.md

This file provides guidance for Claude Code and interoperates with the runtime-agnostic [AGENTS.md](AGENTS.md) contract (shared across OpenCode, Factory Droid, FreeBuff, Codex CLI, Antigravity, and ZCode).

## Commonly Used Commands

### Setup and Onboarding
- `/setup` - Initialize your profile (interactive setup for candidate information)
- `/reset` - Clear profile data or the input/ folder (use with caution)

### Job Search Workflow
- `/scrape` - Search multiple job portals for positions matching your profile
- `/rank` - Batch-score scraped postings against fit framework to get ranked shortlist (now includes staleness flags for postings >30 days old)
- `/apply <URL>` - Run full workflow: evaluate fit, draft a tailored CV or resume, review, revise, and present final output. `--resume` / `--cv` pick the document; the profile's `Document type:` is the default
  - Can also accept raw job description text: `/apply <paste job description>`
- `/expand` - Enrich profile by scanning public sources (GitHub, portfolio, etc.) for competencies
- `/upskill` - Analyze skill gaps between profile and job postings, generate learning plan

### Application Management
- `/outcome` - Record application results (interviews, offers, rejections), archive materials
- `/outcome followup` - Surface quiet applications and draft follow-up messages
- `/interview` - Prepare for scheduled interviews with stage-specific prep packs
- `/gmail-sync` - Auto-detect application status from Gmail (approved changes only)

### Reporting and Extensions
- `/html-report` - Generate self-contained HTML dashboard from application tracker
- `/notion-sync` - Publish pipeline view to Notion database (one-way sync)
- `/add-template` - Register a custom CV or resume LaTeX/Templating toolchain
- `/add-portal` - Generate job-portal search skill for new job boards

## Market & Region Guidance

Regional and stage-specific behavior executes in the skill and command specs, not here — this file stays lean so every agent turn doesn't pay for it twice:
/scrape/ — Stage Profile, portal sets, and referral-first contact links in .claude/skills/job-scraper/ (search-queries.md, SKILL.md)
/rank/ — per-stage weights and the stage-conditional gates (Stipend, Batch, Bond, Notice-Period, CTC, Timezone) in 04-job-evaluation.md + .claude/commands/rank.md
/apply/ — the resume-vs-CV table (sections, page budgets, which to send), 1-page student/fresher rule, project-led experience, +91/City-State conventions, and the fixed English + professional-font policy in 05-cv-templates.md
/outcome/ — 7-day follow-up cadence + WhatsApp short-form drafts in .claude/commands/outcome.md
/gmail-sync/ — shortlist-advances / views-are-noise classification in .claude/commands/gmail-sync.md
/upskill/ — NPTEL/GeeksforGeeks/free-option mapping in .claude/skills/upskill/SKILL.md
/html-report/ — portal-yield table in .claude/commands/html-report.md
Salary data — copy salary_data.example.json to salary_data.json; setup in tools/salary_tool.md

### Developer Experience Notes

There are no `/skill-create`, `/skill-update`, `/skill-test`, or `/debug` commands in this
repository - earlier revisions of this file listed them, which misled agents into citing
capabilities that do not exist. The real extension paths are `/add-portal` (new job board),
`/add-template` (custom CV/resume toolchain), and `/setup` (profile). Feature ideas are tracked
in [docs/archive/AUDIT_2026-10-09.md](docs/archive/AUDIT_2026-10-09.md) (full re-audit, §E recommended fix order), not as phantom commands here. The same applies
to flag-shaped ideas that were proposed but never built (`/scrape --save-profile`,
`/outcome followup --stage`, `/html-report --insights`, `/upskill --market-trends`,
`/interview --company-specific` / `--role-play`): they do not exist — do not cite them. Diagnostics:
`/scrape health <portal>` probes portal CLIs; `bun test` inside a skill's `cli/` runs its suite;
`python tools/lint_skills.py` and `python tools/security_guards.py` guard the repo;
`python tools/check_links.py` checks that every link, spec path and tool reference points at
something that exists.

### Setup and environment

`./scripts/bootstrap.sh` (or `.\scripts\bootstrap.ps1`) checks the toolchain, installs the engine
and every portal CLI, and verifies the repository is green. `bun run applyos/apps/cli/src/cli.ts doctor`
reports the same state on demand — toolchain, workspace, profile, and whether the git remote is safe
to push to. Neither touches anything under `input/`, `output/`, or `workspace/`.

### The engineering blueprint

`docs/PROJECT_BLUEPRINT.md` is the master blueprint: current and target architecture, the
architecture decisions (with ADRs), the twelve-phase roadmap, and the status ledger
(`docs/IMPLEMENTATION_STATUS.md`) that separates what is implemented from what is proposed.
Read it before starting anything non-trivial — it records why the repository is shaped the way it is.

## Documentation Map

| Document | Contents |
|---|---|
| [docs/archive/AUDIT_2026-10-09.md](docs/archive/AUDIT_2026-10-09.md) | Full re-audit (2026-10-09): findings A–D, deletion log, recommended fix order |
| [docs/COMPANY_PORTAL_SCRAPER.md](docs/COMPANY_PORTAL_SCRAPER.md) | Company-career-portal scraper: verified endpoints, seeds, build guide, usage, verification log |
| [docs/ApplyOS-setup-guide.pdf](docs/ApplyOS-setup-guide.pdf) | Generated setup + architecture guide (regenerate with `python docs/generate_setup_guide.py`) |
| [CHANGELOG.md](CHANGELOG.md) | Release notes; `[Unreleased]` carries the latest changes |
| [SETUP.md](SETUP.md) | Install and onboarding walkthrough |
| [SECURITY.md](SECURITY.md) | Untrusted-content and supply-chain posture |

## Maintenance and Updates

### Keeping Current
1. **Regular skill updates**:
   ```
   # Update all job search skills to latest versions
   for skill in .agents/skills/*/cli; do (cd $skill && bun install); done
   ```

2. **Framework version tracking**:
   - Monitor `framework_version` markers in skill files
   - Use `python tools/check_framework_version.py` to detect version mismatches
   - Read CHANGELOG.md for detailed update notes

3. **Contributing improvements**:
   - Follow CONTRIBUTING.md guidelines for submitting new job portal skills
   - Ensure new skills meet zero-runtime-dependency requirement and include comprehensive tests
   - Market-specific behavior belongs in the skill or command spec that executes it, not in this file