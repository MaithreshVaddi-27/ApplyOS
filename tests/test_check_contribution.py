"""Tests for tools/check_contribution.py check selection (audit 0.5).

A green local run must mean what green CI means for offline jobs: portal
CLI checks and (when cargo exists) Rust checks are selected, and Rust is
never silently claimed as passed when the toolchain is absent.
"""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import check_contribution  # noqa: E402


class CheckSelectionTests(unittest.TestCase):
    def test_portal_cli_checks_cover_every_search_cli(self):
        labels = [c.label for c in check_contribution.checks(True)]
        for cli_dir in check_contribution.portal_cli_dirs():
            name = cli_dir.parent.name
            self.assertIn(f"portal {name} typecheck", labels)
            self.assertIn(f"portal {name} tests", labels)
        # The 13 shipped portal CLIs discovered by CI's discover-clis job.
        self.assertGreaterEqual(len(check_contribution.portal_cli_dirs()), 13)

    def test_rust_checks_selected_only_with_cargo(self):
        with_cargo = [c.label for c in check_contribution.checks(True, have_cargo=True)]
        without = [c.label for c in check_contribution.checks(True, have_cargo=False)]
        self.assertIn("rust tests", with_cargo)
        self.assertIn("rust clippy", with_cargo)
        self.assertNotIn("rust tests", without)
        self.assertNotIn("rust clippy", without)

    def test_no_bun_means_no_bun_checks(self):
        labels = [c.label for c in check_contribution.checks(False, have_cargo=True)]
        self.assertFalse(any("portal" in label for label in labels))
        self.assertIn("rust tests", labels)


if __name__ == "__main__":
    unittest.main()
