---
name: latex-toolchain
description: >
  Detect and compile tailored CVs and resumes using whichever LaTeX installation
  the user already has (lualatex, xelatex, pdflatex across MacTeX, TeX Live, TinyTeX,
  and MiKTeX), with safe preamble adaptation and .tex/Markdown fallback. Triggers on:
  compile CV, latex error, build pdf, pdflatex, xelatex, lualatex, moderncv, /apply
allowed-tools: Read, Glob, Grep, Edit, Write, Bash(lualatex *), Bash(xelatex *), Bash(pdflatex *), Bash(kpsewhich *), Bash(pdftotext *), Bash(python tools/verify_pdf.py *), Bash(python3 tools/verify_pdf.py *)
---

# Existing LaTeX Toolchain

## Principle

ApplyOS uses **whichever LaTeX application the user already has installed** rather than requiring a specific TeX distribution or an external PDF renderer.

## Discovery & Priority

1. Probe installed engines in priority order (overridable via `--latex-engine` or `APPLYOS_LATEX_ENGINE`):
   - `lualatex` (MacTeX, TeX Live, TinyTeX, MiKTeX)
   - `xelatex`
   - `pdflatex`
   - Custom user command (`APPLYOS_LATEX_CMD`, validated without shell metacharacters)
2. Run `applyos latex detect` (or `applyos doctor`) to see detected engines, distribution, `moderncv.cls`, and `pdftotext` status.
3. Run `applyos apply <ref> --compile` or `applyos latex compile <file.tex>` to compile safely with `-interaction=nonstopmode -halt-on-error -no-shell-escape`.

## Adaptation & Graceful Fallback

- **Only `pdflatex` installed**: ApplyOS automatically comments out `fontspec` / `unicode-math` / `\setmainfont` lines in an isolated build copy and switches cleanly to `\usepackage[T1]{fontenc}\usepackage[utf8]{inputenc}` while leaving source files untouched.
- **No `moderncv.cls` installed**: ApplyOS selects a crisp zero-extra-package `article` resume template compatible with minimal TinyTeX, BasicTeX, and MiKTeX installs.
- **No LaTeX installed at all**: ApplyOS keeps `<slug>-cv.tex` and `<slug>-resume.md` cleanly on disk without failing or silently losing output.

## Mandatory Post-Compile Verification

- Escape all candidate/company special characters (`# $ % & _ { } ~ ^ \`) — bare `_` aborts LaTeX compile.
- Run `python tools/verify_pdf.py <pdf> --check-ats` (or `pdftotext <pdf> -`) before delivering any PDF to confirm extractable ATS text and page budget.
