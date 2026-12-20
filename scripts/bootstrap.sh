#!/usr/bin/env bash
# Bootstrap ApplyOS on a fresh machine: check the toolchain, install every
# dependency surface, and verify the repository is green.
#
# Idempotent — running it twice changes nothing the second time.
# It never reads, writes, or moves anything under input/, output/, or
# workspace/: the candidate's personal data is never touched by a setup
# script.
#
# Usage:
#   ./scripts/bootstrap.sh                # check, install, verify
#   ./scripts/bootstrap.sh --install-deps # install missing tools via Homebrew (macOS/Linux) when present
#   ./scripts/bootstrap.sh --skip-tests   # check and install only
#   ./scripts/bootstrap.sh --global       # also link CLI and install global skills/agents
#
# Exit 0 when every REQUIRED tool is present and the installs succeeded.
# A missing optional tool is a warning, not a failure — but the script says
# exactly what to install.

set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT" || exit 1

SKIP_TESTS=0
INSTALL_GLOBAL=0
INSTALL_DEPS=0
for arg in "$@"; do
  case "$arg" in
    --skip-tests) SKIP_TESTS=1 ;;
    --global) INSTALL_GLOBAL=1 ;;
    --install-deps) INSTALL_DEPS=1 ;;
    -h|--help)
      sed -n '2,16p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) printf 'unknown argument: %s\n' "$arg" >&2; exit 1 ;;
  esac
done

MISSING_REQUIRED=0
WARNINGS=0

ok()    { printf '  ok    %s\n' "$1"; }
warn()  { printf '  WARN  %s\n' "$1"; WARNINGS=$((WARNINGS + 1)); }
fail()  { printf '  FAIL  %s\n' "$1"; MISSING_REQUIRED=$((MISSING_REQUIRED + 1)); }
step()  { printf '\n== %s\n' "$1"; }

# ---------------------------------------------------------------- toolchain

step "Checking the toolchain"

# Detect Homebrew on macOS and Linux (preferred system package manager).
OS_NAME="$(uname -s 2>/dev/null || echo unknown)"
HAS_BREW=0
if { [ "$OS_NAME" = "Darwin" ] || [ "$OS_NAME" = "Linux" ]; } && command -v brew >/dev/null 2>&1; then
  HAS_BREW=1
  ok "homebrew ($(brew --version 2>/dev/null | head -n 1))"
fi

brew_install_or_hint() {
  local pkg="$1"
  if [ "$HAS_BREW" -eq 1 ]; then
    if [ "$INSTALL_DEPS" -eq 1 ]; then
      printf '  ...   brew install %s\n' "$pkg"
      brew install "$pkg" && return 0
    else
      printf '        hint: brew install %s (or re-run with --install-deps)\n' "$pkg"
    fi
  fi
  return 1
}

if command -v python3 >/dev/null 2>&1; then
  PY=python3
elif command -v python >/dev/null 2>&1; then
  PY=python
else
  PY=""
fi

if [ -n "$PY" ]; then
  PY_VERSION="$("$PY" --version 2>&1 | awk '{print $2}')"
  PY_MAJOR="$(printf '%s' "$PY_VERSION" | cut -d. -f1)"
  PY_MINOR="$(printf '%s' "$PY_VERSION" | cut -d. -f2)"
  if [ "$PY_MAJOR" -lt 3 ] || { [ "$PY_MAJOR" -eq 3 ] && [ "$PY_MINOR" -lt 10 ]; }; then
    fail "python $PY_VERSION — 3.10+ is required (tools/ and tests/)"
  else
    ok "python $PY_VERSION"
  fi
else
  if brew_install_or_hint "python@3.13" && command -v python3 >/dev/null 2>&1; then
    PY=python3
    ok "python $("$PY" --version 2>&1 | awk '{print $2}') (installed via brew)"
  else
    fail "python — not found. Install Python 3.10+ (https://www.python.org/downloads/)"
    PY=""
  fi
fi

# Resolve a command, accepting the Windows .exe form too. Git Bash inherits
# the Windows PATH; WSL does not, so `bun` may only exist as `bun.exe`.
resolve() {
  local name="$1"
  if command -v "$name" >/dev/null 2>&1; then
    command -v "$name"
    return 0
  fi
  if command -v "$name.exe" >/dev/null 2>&1; then
    command -v "$name.exe"
    return 0
  fi
  return 1
}

BUN_BIN=""
if BUN_BIN="$(resolve bun)"; then
  BUN_VERSION="$("$BUN_BIN" --version 2>/dev/null | tr -d 'v')"
  PINNED=""
  if [ -f "applyos/.bun-version" ]; then
    PINNED="$(tr -d '[:space:]' < applyos/.bun-version)"
  fi
  if [ -n "$PINNED" ] && [ "$BUN_VERSION" != "$PINNED" ]; then
    warn "bun $BUN_VERSION — the repository pins $PINNED (applyos/.bun-version)"
  else
    ok "bun $BUN_VERSION"
  fi
else
  if brew_install_or_hint "oven-sh/bun/bun" && BUN_BIN="$(resolve bun)"; then
    ok "bun $("$BUN_BIN" --version 2>/dev/null | tr -d 'v') (installed via brew)"
  else
    fail "bun — not found. Install Bun (https://bun.sh) — the engine and every portal CLI need it"
  fi
fi

LATEX_FOUND=""
for tex_engine in lualatex xelatex pdflatex; do
  if command -v "$tex_engine" >/dev/null 2>&1; then
    LATEX_FOUND="$tex_engine"
    ok "$tex_engine — $("$tex_engine" --version 2>&1 | head -n 1)"
    break
  fi
done
if [ -z "$LATEX_FOUND" ]; then
  warn "no LaTeX engine found (checked lualatex, xelatex, pdflatex) — /apply will still emit .tex + Markdown"
fi

if command -v kpsewhich >/dev/null 2>&1 && kpsewhich moderncv.cls >/dev/null 2>&1; then
  ok "moderncv.cls"
else
  warn "moderncv.cls not found — ApplyOS will use the standalone article LaTeX template fallback"
fi

if command -v pdftotext >/dev/null 2>&1; then
  ok "pdftotext (poppler)"
elif [ -n "$PY" ] && "$PY" -c "import pypdf" >/dev/null 2>&1; then
  ok "pypdf (PDF text layer)"
else
  if brew_install_or_hint "poppler" && command -v pdftotext >/dev/null 2>&1; then
    ok "pdftotext (poppler, installed via brew)"
  else
    fail "no PDF text extractor — install poppler-utils (or via brew: poppler), or run: pip install pypdf"
  fi
fi

# ---------------------------------------------------------------- installs

if [ -n "$BUN_BIN" ]; then
  step "Installing the engine"
  if (cd applyos && "$BUN_BIN" install --frozen-lockfile); then
    ok "applyos/ workspace links resolve"
  else
    fail "bun install failed inside applyos/"
  fi

  step "Installing the portal CLIs"
  CLI_COUNT=0
  for d in .agents/skills/*-search/cli; do
    [ -d "$d" ] || continue
    CLI_COUNT=$((CLI_COUNT + 1))
    if (cd "$d" && "$BUN_BIN" install >/dev/null 2>&1); then
      ok "$(basename "$(dirname "$d")")"
    else
      fail "bun install failed in $d"
    fi
  done
  ok "$CLI_COUNT portal CLI(s) installed"

  if [ "$INSTALL_GLOBAL" -eq 1 ]; then
    step "Installing ApplyOS CLI, skills, and agents globally"
    if (cd applyos/apps/cli && "$BUN_BIN" link >/dev/null 2>&1); then
      ok "linked global applyos binary"
    else
      warn "bun link failed — run with: cd applyos/apps/cli && bun link"
    fi
    if "$BUN_BIN" run applyos/apps/cli/src/cli.ts install-skills --global >/dev/null 2>&1; then
      ok "installed bundled skills and read-only agents globally"
    else
      warn "global skill install failed — run: bun run applyos/apps/cli/src/cli.ts install-skills --global"
    fi
  fi
fi

if command -v cargo >/dev/null 2>&1 && [ -f "applyos-rs/Cargo.toml" ]; then
  ok "rust $(cargo --version 2>/dev/null | awk '{print $2}')"
  if [ "$INSTALL_GLOBAL" -eq 1 ]; then
    step "Installing native Rust ApplyOS CLI globally"
    if (cd applyos-rs && cargo install --locked --path crates/cli >/dev/null 2>&1); then
      ok "installed applyos-rs binary"
      mkdir -p "$HOME/.local/bin" 2>/dev/null || true
      ln -sf "$HOME/.cargo/bin/applyos-rs" "$HOME/.local/bin/applyos-rs" 2>/dev/null || true
      ln -sf "$HOME/.cargo/bin/applyos-rs" "$HOME/.local/bin/applyos" 2>/dev/null || true
    else
      warn "cargo install applyos-rs failed — run: cd applyos-rs && cargo install --path crates/cli"
    fi
  fi
fi

# ------------------------------------------------------------ verification

if [ "$SKIP_TESTS" -eq 0 ]; then
  step "Verifying the repository"

  if [ -n "$PY" ]; then
    if "$PY" -m unittest discover -s tests -t . >/dev/null 2>&1; then
      ok "python test suite"
    else
      fail "python test suite — run: python -m unittest discover -s tests -t ."
    fi
  fi

  if [ -n "$BUN_BIN" ]; then
    if (cd applyos && "$BUN_BIN" run test >/dev/null 2>&1); then
      ok "engine test suite"
    else
      fail "engine test suite — run: cd applyos && bun run test"
    fi
    if (cd applyos && "$BUN_BIN" run --filter "*" typecheck >/dev/null 2>&1); then
      ok "engine typecheck"
    else
      fail "engine typecheck — run: cd applyos && bun run --filter \"*\" typecheck"
    fi
  fi

  if command -v cargo >/dev/null 2>&1 && [ -f "applyos-rs/Cargo.toml" ]; then
    if (cd applyos-rs && cargo test --locked --workspace >/dev/null 2>&1); then
      ok "rust test suite"
    else
      fail "rust test suite — run: cd applyos-rs && cargo test --workspace"
    fi
  fi

  if [ -n "$PY" ]; then
    if "$PY" tools/lint_skills.py >/dev/null 2>&1; then
      ok "lint_skills"
    else
      fail "lint_skills"
    fi
    if "$PY" tools/security_guards.py >/dev/null 2>&1; then
      ok "security_guards"
    else
      fail "security_guards"
    fi
    if "$PY" tools/check_links.py --quiet >/dev/null 2>&1; then
      ok "check_links"
    else
      fail "check_links"
    fi
  fi
fi

# ---------------------------------------------------------------- summary

step "Summary"
if [ "$MISSING_REQUIRED" -gt 0 ]; then
  printf '%d required check(s) failed. Fix them above, then re-run this script.\n\n' "$MISSING_REQUIRED"
  printf 'Next: run "applyos doctor" for the full report.\n'
  exit 1
fi

printf 'Everything required is present.\n'
if [ "$WARNINGS" -gt 0 ]; then
  printf '%d warning(s) above — they are advisory.\n' "$WARNINGS"
fi
printf '\nNext: run "bun run applyos/apps/cli/src/cli.ts doctor", then "init --global" (or "init --project") / "setup".\n'
exit 0
