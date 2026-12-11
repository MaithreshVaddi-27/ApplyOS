"""Binary-release workflow guards (F-2.1/F-2.2, 2026-12-11).

Text-level assertions (no PyYAML dependency in the test env): the release
workflow must stay tag-gated, checksum every asset, and introduce no
third-party actions beyond the SHA-pinned checkout CI already trusts.
The CI binary-smoke job must keep running the isolated-cwd smoke script.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RELEASE = ROOT / ".github" / "workflows" / "release.yml"
CI = ROOT / ".github" / "workflows" / "ci.yml"
SMOKE = ROOT / "scripts" / "hybrid-smoke.sh"


class ReleaseWorkflowTests(unittest.TestCase):
    def setUp(self):
        self.text = RELEASE.read_text(encoding="utf-8")
        self.ci = CI.read_text(encoding="utf-8")

    def test_release_is_tag_gated_with_scoped_write_permission(self):
        self.assertIn('tags: ["v*"]', self.text)
        self.assertIn("contents: write", self.text)
        self.assertIn("Require a version tag", self.text)

    def test_every_asset_gets_a_checksum_and_a_combined_sums_file_is_verified(self):
        self.assertIn("shasum -a 256", self.text)
        self.assertIn("Get-FileHash", self.text)
        self.assertIn("SHA256SUMS", self.text)
        self.assertIn("sha256sum -c SHA256SUMS", self.text)

    def test_no_unpinned_or_third_party_actions(self):
        uses = re.findall(r"uses:\s*(\S+)", self.text)
        self.assertTrue(uses, "release workflow should use the pinned checkout")
        for u in uses:
            self.assertRegex(u, r"^actions/checkout@[0-9a-f]{40}$", u)

    def test_all_three_os_targets_are_built(self):
        for target in ("x86_64-unknown-linux-gnu", "aarch64-apple-darwin", "x86_64-pc-windows-msvc"):
            self.assertIn(target, self.text)
        self.assertIn("cargo build --release --locked", self.text)

    def test_ci_runs_isolated_binary_smoke(self):
        self.assertIn("binary-smoke:", self.ci)
        self.assertIn("bash scripts/hybrid-smoke.sh", self.ci)
        self.assertTrue(SMOKE.is_file())

    def test_cover_template_is_compiled_on_both_latex_legs(self):
        # Per leg: the lualatex line + the ::error:: line mention the .tex;
        # the pdf/log/verify lines mention derived names. Two legs => 4.
        self.assertEqual(self.ci.count("cover_example.tex"), 4)
        self.assertEqual(self.ci.count("lualatex -interaction=nonstopmode -halt-on-error cover_example.tex"), 2)


if __name__ == "__main__":
    unittest.main()
