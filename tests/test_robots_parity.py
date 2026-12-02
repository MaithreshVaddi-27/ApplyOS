"""The two robots gates must give the same answer to the same question.

The engine applies a robots.txt gate before it fetches a portal
(`applyos/packages/core/src/robots.ts`); the web-research workflow applies one
before it retries a URL past a WAF (`tools/robots_check.py`). They are separate
implementations in separate languages, and a policy applied inconsistently is
not a policy — the weaker gate becomes the one that decides.

One corpus pins both: `tests/fixtures/robots_cases.json`. The TypeScript half is
`applyos/packages/core/tests/robots-parity.test.ts`.
"""

import json
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "tools"))

from robots_check import allowed  # noqa: E402

CORPUS = REPO / "tests" / "fixtures" / "robots_cases.json"


class SharedRobotsCorpus(unittest.TestCase):
    def test_the_corpus_exists_and_is_not_a_stub(self):
        self.assertTrue(CORPUS.is_file(), f"{CORPUS} is missing")
        cases = json.loads(CORPUS.read_text(encoding="utf-8"))["cases"]
        self.assertGreater(len(cases), 10)
        self.assertTrue(all("why" in c for c in cases), "every case explains itself")

    def test_the_python_gate_matches_every_case(self):
        cases = json.loads(CORPUS.read_text(encoding="utf-8"))["cases"]
        for case in cases:
            with self.subTest(path=case["path"], why=case["why"]):
                self.assertEqual(
                    allowed(case["body"], "*", case["path"]),
                    case["allowed"],
                    case["why"],
                )


class WildcardSemantics(unittest.TestCase):
    """The parser details the corpus depends on, stated directly."""

    def test_only_a_trailing_dollar_anchors(self):
        body = "User-agent: *\nDisallow: /*.pdf$\n"
        self.assertFalse(allowed(body, "*", "/a/b.pdf"))
        self.assertTrue(allowed(body, "*", "/a/b.pdf?x=1"))

    def test_a_dollar_inside_a_pattern_is_a_literal(self):
        # '/a$b' used to compile to '^/a$b', which matches nothing at all.
        body = "User-agent: *\nDisallow: /a$b\n"
        self.assertFalse(allowed(body, "*", "/a$b"))

    def test_a_wildcard_spans_a_query_string(self):
        body = "User-agent: *\nDisallow: /*?page=\n"
        self.assertFalse(allowed(body, "*", "/jobs?page=2"))
        self.assertTrue(allowed(body, "*", "/jobs"))


if __name__ == "__main__":
    unittest.main()
