# Setup Guide


> Folder map: [PROJECT_MAP.md](PROJECT_MAP.md) — what goes in `input/`, where outputs land, what the agent folders are.

Step-by-step instructions for getting Koorpu (formerly ApplyOS) running.

## 1. Prerequisites

### AI Coding Agent (Optional — Choose Any Peer Runtime)

Koorpu works identically across any `AGENTS.md` / `agentskills.io`-compatible coding agent, or standalone via `applyos-rs`:

- **Claude Code:** `npm install -g @anthropic-ai/claude-code`
- **OpenCode:** see [opencode.ai](https://opencode.ai) (adapters in `.opencode/` + `opencode.json`)
- **Factory Droid (`droid`):** reads `AGENTS.md`, `.agents/skills/`, and custom droids in `.factory/droids/`
- **FreeBuff:** reads `AGENTS.md`, `.agents/skills/`, and `.agents/mcp.json` natively
- **Codex CLI / Google Antigravity / ZCode:** read `AGENTS.md` and auto-discover `.agents/skills/`

### Rust / Cargo (Native CLI, TUI & MCP Server)

Install Rust (1.75+) via [rustup.rs](https://rustup.rs) to build and install the `applyos-rs` binary (`cargo install --offline --locked --path applyos-rs/crates/cli`).

### Python

Python 3.10+ is required for the salary lookup tool. Check with:

```bash
python3 --version
```

On Windows, `py --version` is often the most reliable check. If your system exposes Python as `python` instead of `python3`, use `python` in the commands below.

### Bun (for job search tools)

The job portal CLIs (`*-search` under `.agents/skills/` — India portals, remote boards, and the `careers-search` company-portal scraper) are written in TypeScript and run with Bun.

- macOS/Linux:

```bash
curl -fsSL https://bun.sh/install | bash
```

- Windows PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://bun.sh/install.ps1 | iex"
```

If you prefer a package manager, `winget install Oven-sh.Bun` also works on Windows.

### LaTeX (for compiling CVs)

Install a LaTeX distribution to compile the generated `.tex` files to PDF:

- **Windows:** [MiKTeX](https://miktex.org/download)
- **macOS:** [MacTeX](https://tug.org/mactex/)
- **Linux:** `sudo apt install texlive-full` or `sudo dnf install texlive-scheme-full`

The CV compiles with `lualatex` (pdflatex often fails on modern MiKTeX installs with `fontawesome5` font-expansion errors).

#### Minimal TeX install: TinyTeX/BasicTeX

Full TeX distributions work out of the box, but minimal distributions need a few extra packages before the stock templates compile.

On macOS, a user-level TinyTeX install avoids a system-wide installer and does not require `sudo`:

```bash
curl -fsSL https://yihui.org/tinytex/install-bin-unix.sh -o /tmp/tinytex-install-bin-unix.sh
sh /tmp/tinytex-install-bin-unix.sh /tmp --no-path
export PATH="$HOME/Library/TinyTeX/bin/universal-darwin:$PATH"
```

Then install the template dependencies:

```bash
tlmgr install \
  moderncv fontawesome5 fontawesome6 academicons import luatexbase pgf \
  titlesec textpos xltxtra xunicode cite realscripts needspace
```

For BasicTeX/MacTeX, make sure the TeX binary directory is on `PATH` first (for example via `/Library/TeX/texbin`), then run the same `tlmgr install ...` command.

Quick smoke tests after setup (all three stock templates; each must hold its page count — CV 2 pp, resume 1 p, cover 1 p):

```bash
cd templates/cv-stock
lualatex -interaction=nonstopmode -halt-on-error main_example.tex
lualatex -interaction=nonstopmode -halt-on-error resume_example.tex
lualatex -interaction=nonstopmode -halt-on-error cover_example.tex
cd ..
```

#### Windows: Basic MiKTeX

The full MiKTeX installer bundles every CTAN package and works out of the box, but the smaller [Basic MiKTeX](https://miktex.org/download) installer (`basic-miktex-*.exe`) only ships a minimal package set and needs a couple of one-time settings before the stock templates compile.

By default, MiKTeX installs missing packages on demand but pops up a GUI prompt for each one — which blocks non-interactive terminals (including Claude Code's Bash tool). Turn that into a silent auto-install instead:

```powershell
initexmf --admin --set-config-value=[MPM]AutoInstall=1
initexmf --set-config-value=[MPM]AutoInstall=1
```

(Run the first line from an elevated/Admin PowerShell if you installed MiKTeX for all users; the second line covers a per-user install. Only one will apply depending on how you installed it — running both is harmless.)

If you'd rather not rely on on-the-fly installs at all (for example, for a fully offline compile later), pre-install the same package set the macOS TinyTeX section above lists, using MiKTeX's package manager:

```powershell
mpm --admin --install=moderncv --install=fontawesome5 --install=fontawesome6 --install=academicons --install=import --install=luatexbase --install=pgf --install=titlesec --install=textpos --install=xltxtra --install=xunicode --install=cite --install=realscripts --install=needspace
```

Drop `--admin` if MiKTeX is installed for the current user only. If a package name doesn't resolve, `mpm --find=<name>` searches the repository for the correct name.

Quick smoke tests after setup (PowerShell):

```powershell
Set-Location templates/cv-stock
lualatex -interaction=nonstopmode -halt-on-error main_example.tex
lualatex -interaction=nonstopmode -halt-on-error resume_example.tex
lualatex -interaction=nonstopmode -halt-on-error cover_example.tex
Set-Location ..
```

### Optional: ATS text extraction (pypdf, then pdftotext)

`/apply` runs an ATS parseability check on the compiled CV: it extracts the PDF's text layer and verifies contact details, reading order, and keyword coverage the way an applicant-tracking system sees them.

The default extractor is **pypdf** (BSD, `pip install pypdf`). Poppler `pdftotext` remains an optional fallback:

- **macOS:** `brew install poppler`
- **Debian/Ubuntu:** `sudo apt install poppler-utils`
- **Windows:** `choco install poppler`

If a command still uses `pdftotext -layout`, it must pass `-enc UTF-8` as well. If **neither** extractor is available, `/apply` skips the mechanical check with a warning and falls back to a visual keyword review — everything else works normally.

## 2. Clone

```bash
git clone https://github.com/<you>/<your-repo>.git
cd <your-repo>
```

> **Run your own search from a private repository.** `/setup` (section 4) writes your
> personal data into **tracked** files — name, contact details, employment history, salary
> expectations. If this copy is for your own job search, keep it in a **private** repository
> (or commit locally without pushing); publish only a cleaned fork for contributing back,
> and never after populating your profile. The genuinely sensitive files (tracker, salary
> data, `input/`, application archives) are gitignored and never enter git either way.
> Also note: any `gh issue create` run from this clone — by you or by an agent you asked to
> track applications — publishes under your GitHub identity on the default repository, so
> keep personal automation pointed at your own repo (`gh repo set-default <you>/<your-repo>`).

## 3. Install job search CLI dependencies

**Easiest — one command from the repository root.** It checks the toolchain, installs every
dependency surface, and verifies the repository is green:

```bash
./scripts/bootstrap.sh          # PowerShell: .\scripts\bootstrap.ps1
```

It reports what is missing and how to install it, and it never touches anything under `input/`,
`output/`, or `workspace/`.

**Or do it by hand.** The engine (`applyos/`) is a Bun workspace and needs its **own** install —
the portal-CLI loop below alone leaves `bun test` inside `applyos/` failing on a fresh clone with
`Cannot find module '@applyos/core'`.

- PowerShell:

```powershell
Push-Location applyos; bun install --frozen-lockfile; Pop-Location
Get-ChildItem ".agents/skills/*-search/cli" | ForEach-Object {
  Push-Location $_.FullName; bun install; Pop-Location
}
```

- Bash / zsh / Git Bash:

```bash
cd applyos && bun install --frozen-lockfile && cd ..
for d in .agents/skills/*-search/cli; do (cd "$d" && bun install); done
```
```

The loop discovers every installed portal skill automatically — no list to maintain when a portal is added via `/add-portal` or when pulling upstream changes.

All CLI tools are built with zero runtime dependencies and run directly with `bun`; `bun install` only pulls TypeScript dev types for typechecking.

Then check your setup:

```bash
bun run applyos/apps/cli/src/cli.ts doctor
```

`doctor` checks the toolchain, the workspace, the profile, and whether your git remote is safe to
push to — without touching the network. `--check-remote` is the one flag that does.

You can also generate an equivalent search skill for any additional job board with `/add-portal` — it scaffolds the same CLI structure for any public portal and test-runs a live query before registering. See the "Job search tools" section in the README.

## 4. Run the setup interview

> **No agent handy?** The standalone binary can build the profile itself:
> `applyos-rs setup` in a terminal runs a guided walkthrough, or pass flags
> (`--name/--email/--stage/--skills`). On Windows, prefer the flag-based
> form — the wizard's prompt logic is unit-tested on all three OSes in CI,
> but a live Windows terminal session cannot run under CI's PTY-less
> harness, so that one interaction path is not machine-verified there.

Start any supported agent runtime in the repository — no vendor is treated as primary.
Claude Code, Codex CLI, OpenCode, Factory Droid (`droid`), FreeBuff, Google Antigravity,
and ZCode all work through the adapters described in [AGENTS.md](AGENTS.md). For example:

```bash
opencode
```

Then run the onboarding:

```
/setup
```

The agent will offer three paths:

- **Path A (input/ folder):** Add your CV, LinkedIn export, diplomas, references, or past applications under `input/`. Claude reads and cross-references them before proposing profile updates. This is best when you have several source files.
- **Path B (single CV import):** Share one CV/resume by mentioning the file with `@` or pasting the text. Claude extracts it and asks follow-up questions for anything missing.
- **Path C (interview mode):** Answer structured interview questions section by section.

All three paths produce the same result: fully populated profile files.

### What gets populated

| File | Content |
|------|---------|
| `CLAUDE.md` | Your full candidate profile |
| `01-candidate-profile.md` | Structured education, experience, skills |
| `02-behavioral-profile.md` | Behavioral assessment |
| `04-job-evaluation.md` | Personalized skill match areas and career goals |
| `05-cv-templates.md` | Profile statement templates for your background |
| `07-interview-prep.md` | STAR examples from your experience |
| `templates/cv-stock/main_example.tex` | Your LaTeX CV with actual details (2-page, comprehensive) |
| `templates/cv-stock/resume_example.tex` | Your LaTeX resume with actual details (1-page, role-targeted) |
| `search-queries.md` | Job search queries for `/scrape` |

### Re-running setup

You can update specific sections later:

```
/setup --section skills
/setup --section experience
/setup --section search
```

The `--section search` option is especially useful as your priorities evolve. It re-runs the search configuration interview and suggests role types you may not have considered based on your full profile.

## 5. Optional: Set up salary benchmarking

If you have salary data (from salary surveys, Glassdoor, AmbitionBox, or personal research), you can create `salary_data.json` in the repo root with your target ranges. If you skip this step, salary lookup is simply omitted.

## 6. Test the workflow

Find a job posting you're interested in, then:

```
/apply https://weworkremotely.com/remote-jobs/jfrog-senior-professional-services-devops-engineer
```

Or paste the job description directly:

```
/apply [paste job posting text here]
```

Claude will:
1. Evaluate the fit against your profile
2. Ask if you want to proceed
3. Draft a tailored CV
4. Have a reviewer agent critique the drafts
5. Revise and present the final output

## 7. Compile your documents

After `/apply` creates the LaTeX files:

```bash
# Bash / zsh / Git Bash
cd output/cv && lualatex main_<company>_<role>.tex && cd ..
```

```powershell
# PowerShell
Set-Location output/cv; lualatex main_<company>_<role>.tex; Set-Location ..
```

These commands apply to the stock template (moderncv CV). If you'd rather use your own LaTeX template, run `/add-template` — it captures the template's compile engine, fonts, style rules, and page limit, test-compiles it, and wires it into `/apply`. See the "LaTeX templates" section in the README.

## 8. Koorpu is standalone

Koorpu (formerly ApplyOS) is an independent repository with no upstream remote — there is nothing to sync
against and no `upstream` remote to configure. The project's derivation from the original
MIT-licensed framework is recorded once, as factual credit, in [NOTICE](NOTICE) and the
[README acknowledgements](README.md#acknowledgements); that credit is permanent and must
stay intact (see [CONTRIBUTING.md](CONTRIBUTING.md)).

**Keep your personalization committed to your private remote.** `/setup` edits CLAUDE.md and
the profile skill files in place; those edits are *yours*. Keep them committed locally (or in
your private repository) and never push them to a public remote.

## Backing up your state

Your pipeline state is plain files — back them up by copying the folders; there is no database to export for the spec/TS path:

- `workspace/job_search_tracker.csv` — your application history (the single most valuable file).
- `workspace/seen_jobs.json` — everything you have scraped and scored.
- `workspace/question_memory.jsonl` — form questions you have been asked.
- `output/applications/` — archives of what you actually submitted, per application.
- `.claude/skills/job-application-assistant/` profile files (01-09) — your profile.

If you use the Rust binary standalone (`applyos-rs tracker set …`), those tracker
entries live in its SQLite database instead. Export them before deleting or moving
that database: `applyos-rs tracker list --format json > tracker-backup.json`.
Postings in the SQLite store are a derived index and can be rebuilt by re-scraping;
tracker entries cannot. A corrupt database fails loudly (non-zero exit) rather than
silently returning empty results — restore from backup or delete it and re-scrape.

## Troubleshooting

### "salary_data.json not found"
This is expected if you haven't set up salary benchmarking. The `/apply` workflow skips this step automatically.

### Job search CLI tools not working
Make sure Bun is installed and you ran `bun install` in each CLI directory. The tools require network access to fetch job listings.

### LaTeX compilation errors
- CV: uses `lualatex` (pdflatex often fails on modern MiKTeX with `fontawesome5` font-expansion errors; lualatex handles the same sources cleanly)
- Make sure your LaTeX distribution includes the `moderncv` package

### Stale `.claude/settings.local.json` from an older clone
Shared Claude Code permissions now live in `.claude/settings.json` (scoped to `bun run`, `python tools/salary_lookup.py`, and `python3 tools/salary_lookup.py`). Earlier versions of this repo committed a broader `.claude/settings.local.json` that pre-approved `Bash(curl:*)`, `Bash(python:*)` and `Bash(bun:*)`. If you cloned before that change, git leaves the old file behind in your working copy, and its permissions still apply on top of `settings.json`. Delete it (or trim it to your own personal overrides):

```bash
rm .claude/settings.local.json
```
