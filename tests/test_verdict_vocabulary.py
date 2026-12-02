"""One vocabulary for the persisted verdicts, checked in both languages.

`tools/rank_state.py` WRITES `location_verdict` and `language_gate` into
`workspace/seen_jobs.json`. `applyos/packages/core/src/state.ts` READS that same
store, and `contract.ts` publishes the words for anything else that touches it.

The vocabularies used to exist only as literals inside the writer, and the
reader had no idea what they were. That is the same drift the scoring tables had
before `framework/scoring.json`: a stored value no reader expects, or a reader
that cannot tell a verdict from a place. These tests compare the three copies
textually, so adding a word in one place and not the others fails CI.
"""

import re
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
PY_WRITER = REPO / "tools" / "rank_state.py"
TS_READER = REPO / "applyos" / "packages" / "core" / "src" / "state.ts"
CONTRACT = REPO / "applyos" / "packages" / "core" / "src" / "contract.ts"


def python_tuple(text: str, name: str) -> tuple:
    match = re.search(rf"^{name}\s*=\s*\(([^)]*)\)", text, re.M)
    if not match:
        raise AssertionError(f"{name} is not defined as a tuple in {PY_WRITER.name}")
    return tuple(re.findall(r'"([^"]+)"', match.group(1)))


def typescript_array(text: str, name: str) -> tuple:
    match = re.search(rf"export const {name} = \[([^\]]*)\]", text)
    if not match:
        raise AssertionError(f"{name} is not exported from {TS_READER.name}")
    return tuple(re.findall(r'"([^"]+)"', match.group(1)))


class VerdictVocabularyParity(unittest.TestCase):
    def setUp(self):
        self.writer = PY_WRITER.read_text(encoding="utf-8")
        self.reader = TS_READER.read_text(encoding="utf-8")
        self.contract = CONTRACT.read_text(encoding="utf-8")

    def test_the_location_vocabulary_is_the_same_in_both_languages(self):
        # Membership, not order: the writer lists FAIL first so its veto reads
        # naturally, and nothing persists an index.
        self.assertEqual(
            set(python_tuple(self.writer, "LOCATION_VERDICTS")),
            set(typescript_array(self.reader, "LOCATION_VERDICTS")),
            "the writer and the reader disagree about location_verdict",
        )

    def test_the_language_vocabulary_is_the_same_in_both_languages(self):
        self.assertEqual(
            set(python_tuple(self.writer, "LANGUAGE_VERDICTS")),
            set(typescript_array(self.reader, "LANGUAGE_VERDICTS")),
            "the writer and the reader disagree about language_gate",
        )

    def test_the_language_gate_stays_binary(self):
        # 04-job-evaluation.md defines the language gate as PASS/FAIL. FLAG is a
        # location verdict; a language FLAG would pass the writer's veto check
        # for location and be stored as a value no reader expects.
        location = set(typescript_array(self.reader, "LOCATION_VERDICTS"))
        language = set(typescript_array(self.reader, "LANGUAGE_VERDICTS"))
        self.assertTrue(language <= location)
        self.assertEqual(language, {"PASS", "FAIL"})

    def test_fail_is_a_verdict_in_both(self):
        for name, values in (
            ("location_verdict", python_tuple(self.writer, "LOCATION_VERDICTS")),
            ("language_gate", python_tuple(self.writer, "LANGUAGE_VERDICTS")),
        ):
            self.assertIn("FAIL", values, f"{name} has no FAIL, so no vote can veto")

    def test_the_contract_publishes_the_same_words(self):
        self.assertIn("PASS | FAIL | FLAG", self.contract)
        self.assertIn("PASS | FAIL.", self.contract)


class SeenStatusVocabulary(unittest.TestCase):
    """The statuses the writer stores, and the contract that names them."""

    def setUp(self):
        self.writer = PY_WRITER.read_text(encoding="utf-8")
        self.contract = CONTRACT.read_text(encoding="utf-8")

    def test_every_status_the_writer_stores_is_documented(self):
        written = set(re.findall(r'\["status"\]\s*=\s*"([a-z_]+)"', self.writer))
        self.assertTrue(written, "the writer assigns no status, which cannot be right")
        note = re.search(r'name: "status",[^\n]*note: "([^"]*)"', self.contract)
        self.assertIsNotNone(note, "the contract does not describe seenEntry.status")
        documented = set(re.findall(r"\b([a-z_]+)\b", note.group(1).split(".")[0]))
        self.assertTrue(
            written <= documented,
            f"the writer stores status(es) the contract never mentions: {sorted(written - documented)}",
        )
        # `new` is the pipeline's entry status, written by /scrape rather than by
        # this tool, so it is checked here rather than in `written`.
        self.assertIn("new", documented)

    def test_the_contract_says_scored_is_never_stored(self):
        # `scored` is the scoring agent's INPUT status. Documenting it as a
        # stored value sent readers looking for entries that never exist.
        note = re.search(r'name: "status",[^\n]*note: "([^"]*)"', self.contract)
        self.assertIn("never stored", note.group(1))


if __name__ == "__main__":
    unittest.main()
