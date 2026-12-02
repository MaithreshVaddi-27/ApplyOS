#!/usr/bin/env python3
"""Dependency hygiene is a check, not a promise.

`tools/check_dependencies.py` fails when a workspace package declares an
`@applyos/*` dependency it never imports, or imports one it never declared.
This pins both directions on a synthetic workspace and asserts the real tree is
clean, so the dead TUI dependency cannot come back unnoticed.
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "tools"))

import check_dependencies  # noqa: E402


class SyntheticWorkspace(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)

    def package(self, group, name, deps, source):
        directory = self.root / group / name
        (directory / "src").mkdir(parents=True)
        (directory / "package.json").write_text(
            json.dumps({"name": f"@applyos/{name}", "dependencies": deps}), encoding="utf-8"
        )
        (directory / "src" / "index.ts").write_text(source, encoding="utf-8")
        return directory

    def test_a_declared_but_unimported_dependency_is_reported(self):
        # The TUI's real defect: it declared @applyos/matching and never used it.
        self.package(
            "apps",
            "tui",
            {"@applyos/core": "workspace:*", "@applyos/ghost": "workspace:*"},
            'import { x } from "@applyos/core";\n',
        )
        self.package("packages", "ghost", {}, "export const y = 1;\n")
        problems = check_dependencies.findings(self.root)
        self.assertIn(
            "apps/tui: declares @applyos/ghost but never imports it (dead workspace dependency)",
            problems,
        )

    def test_an_imported_but_undeclared_dependency_is_reported(self):
        self.package("apps", "cli", {}, 'import { y } from "@applyos/ghost";\n')
        problems = check_dependencies.findings(self.root)
        self.assertTrue(any("imports @applyos/ghost but does not declare it" in p for p in problems), problems)

    def test_a_matching_declaration_is_clean(self):
        self.package("apps", "cli", {"@applyos/core": "workspace:*"},
                     'import { x } from "@applyos/core";\nconst late = () => import("@applyos/core/robots");\n')
        self.assertEqual(check_dependencies.findings(self.root), [])

    def test_a_comment_is_not_an_import(self):
        self.package("apps", "cli", {"@applyos/core": "workspace:*"}, '// uses "@applyos/core" one day\n')
        problems = check_dependencies.findings(self.root)
        self.assertTrue(any("never imports it" in p for p in problems), problems)


class RealWorkspace(unittest.TestCase):
    def test_the_repository_has_no_dependency_drift(self):
        self.assertEqual(check_dependencies.findings(), [], "run: python tools/check_dependencies.py")


if __name__ == "__main__":
    unittest.main()
