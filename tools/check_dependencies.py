#!/usr/bin/env python3
"""Fail when a workspace dependency is dead, or used but not declared.

Phase 14's dependency hygiene, as a check rather than a promise. The workspace
is zero-runtime-dependency by design, so the interesting drift is not a stale
npm package: it is a `workspace:*` link a package declares and never imports
(which quietly makes it depend on a sibling's whole tree) or imports and never
declares (which works locally and breaks the moment the package is built on its
own).

The rule is deliberately narrow:

  * only `@applyos/*` dependencies are checked - third-party packages are
    installed for tooling (typescript, @types/bun) and are not imports;
  * `src/` and `tests/` are scanned, because a test that imports a package is a
    reason to declare it too;
  * a declaration counts as used only if the package is imported by name, so a
    comment mentioning it does not hide a dead link.

Exit 0 when the workspace is clean, 1 with the findings otherwise.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKSPACE = ROOT / "applyos"
PACKAGE_ROOTS = ("apps", "packages", "evals")

IMPORT = re.compile(r"""(?:from\s+|import\s*\(\s*|import\s+)["'](@applyos/[a-z0-9-]+)(?:/[^"']*)?["']""")


def package_dirs(root: Path = WORKSPACE) -> list[Path]:
    dirs = []
    for group in PACKAGE_ROOTS:
        base = root / group
        if not base.is_dir():
            continue
        for candidate in sorted(base.iterdir()):
            if (candidate / "package.json").is_file():
                dirs.append(candidate)
    return dirs


def declared(package_dir: Path) -> set[str]:
    manifest = json.loads((package_dir / "package.json").read_text(encoding="utf-8"))
    found: set[str] = set()
    for key in ("dependencies", "devDependencies", "peerDependencies"):
        for name in (manifest.get(key) or {}):
            if name.startswith("@applyos/"):
                found.add(name)
    return found


SKIP_DIRS = {"node_modules", "dist", ".git"}


def imported(package_dir: Path) -> set[str]:
    """Every @applyos package the source or a test actually imports.

    Scanned across the whole package, not just `src/`: `applyos/evals` keeps
    its runner at the package root, and a test importing a package is a reason
    to declare it too.
    """
    found: set[str] = set()
    for path in package_dir.rglob("*"):
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if path.suffix not in (".ts", ".tsx", ".js", ".mjs"):
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except OSError:
            continue
        found.update(IMPORT.findall(text))
    return found


def findings(root: Path = WORKSPACE) -> list[str]:
    out: list[str] = []
    for package_dir in package_dirs(root):
        label = package_dir.relative_to(root).as_posix()
        have = declared(package_dir)
        used = imported(package_dir)
        for name in sorted(have - used):
            out.append(f"{label}: declares {name} but never imports it (dead workspace dependency)")
        for name in sorted(used - have):
            out.append(f"{label}: imports {name} but does not declare it (works locally, breaks alone)")
    return out


def main(argv: list[str] | None = None) -> int:
    problems = findings()
    if problems:
        print("dependency drift:")
        for line in problems:
            print(f"  - {line}")
        print("\nDeclare what a package imports and nothing else; the workspace is zero-dependency by design.")
        return 1
    print(f"dependency hygiene clean ({len(package_dirs())} workspace packages)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
