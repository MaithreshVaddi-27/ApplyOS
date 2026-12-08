import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tools.verify_pdf import (
    VerificationError,
    extract_text_layer,
    parse_page_count,
    run_tool,
    verify_pdf,
)


class ParsePageCountTests(unittest.TestCase):
    def test_parses_pdfinfo_page_count(self):
        self.assertEqual(parse_page_count("Title: Example\nPages:          2\n"), 2)

    def test_rejects_output_without_page_count(self):
        with self.assertRaisesRegex(VerificationError, "did not contain a page count"):
            parse_page_count("Title: Example\n")


class VerifyPdfTests(unittest.TestCase):
    def setUp(self):
        self.temp_dir = tempfile.TemporaryDirectory()
        self.pdf = Path(self.temp_dir.name) / "example.pdf"
        self.pdf.touch()

    def tearDown(self):
        self.temp_dir.cleanup()

    @patch("tools.verify_pdf._extract_pypdf", return_value=None)
    @patch("tools.verify_pdf.run_tool")
    def test_accepts_expected_pages_and_text(self, mock_run_tool, _pypdf):
        mock_run_tool.side_effect = [
            "Professional\nExperience   [your.email@example.com]\n",
            "Pages:          2\n",
        ]

        verify_pdf(
            self.pdf,
            expected_pages=2,
            min_chars=20,
            required_text=("Professional Experience", "[your.email@example.com]"),
        )

    @patch("tools.verify_pdf._extract_pypdf", return_value=None)
    @patch("tools.verify_pdf.run_tool")
    def test_rejects_wrong_page_count(self, mock_run_tool, _pypdf):
        mock_run_tool.side_effect = ["ok", "Pages:          3\n"]

        with self.assertRaisesRegex(VerificationError, "expected 2 page.*found 3"):
            verify_pdf(self.pdf, expected_pages=2)

    @patch("tools.verify_pdf._extract_pypdf", return_value=None)
    @patch("tools.verify_pdf.run_tool")
    def test_rejects_too_little_extractable_text(self, mock_run_tool, _pypdf):
        mock_run_tool.side_effect = ["short", "Pages:          1\n"]

        with self.assertRaisesRegex(VerificationError, "expected at least 20"):
            verify_pdf(self.pdf, min_chars=20)

    @patch("tools.verify_pdf._extract_pypdf", return_value=None)
    @patch("tools.verify_pdf.run_tool")
    def test_rejects_missing_required_text(self, mock_run_tool, _pypdf):
        mock_run_tool.side_effect = [
            "Readable text, but not the expected section.",
            "Pages:          1\n",
        ]

        with self.assertRaisesRegex(VerificationError, "Professional Experience"):
            verify_pdf(self.pdf, required_text=("Professional Experience",))

    def test_rejects_missing_pdf(self):
        with self.assertRaisesRegex(VerificationError, "PDF does not exist"):
            verify_pdf(Path(self.temp_dir.name) / "missing.pdf")

    @patch("tools.verify_pdf._extract_pypdf", return_value=("Hello ATS body", 1))
    def test_pypdf_is_preferred_over_poppler(self, _pypdf):
        text, pages, extractor = extract_text_layer(self.pdf)
        self.assertEqual(extractor, "pypdf")
        self.assertEqual(text, "Hello ATS body")
        self.assertEqual(pages, 1)

    @patch("tools.verify_pdf._extract_pypdf", return_value=None)
    @patch("tools.verify_pdf.run_tool")
    def test_falls_back_to_pdftotext(self, mock_run_tool, _pypdf):
        mock_run_tool.side_effect = ["poppler text", "Pages:          2\n"]
        text, pages, extractor = extract_text_layer(self.pdf)
        self.assertEqual(extractor, "pdftotext")
        self.assertEqual(text, "poppler text")
        self.assertEqual(pages, 2)
        self.assertEqual(mock_run_tool.call_args_list[0][0][0][:3], ["pdftotext", "-layout", "-enc"])

    @patch("tools.verify_pdf._extract_pypdf")
    def test_ats_check_passes_on_valid_cv(self, mock_pypdf):
        valid_cv_text = (
            "Jane Doe\n"
            "jane.doe@example.com | +91 9876543210 | Bangalore, India\n"
            "Professional Experience\n"
            "Software Engineer at TechCorp\n"
            "Education\n"
            "B.Tech in Computer Science, IIT Madras\n"
            "Technical Skills\n"
            "Python, Go, Docker, Kubernetes\n"
        )
        mock_pypdf.return_value = (valid_cv_text, 2)
        verify_pdf(self.pdf, expected_pages=2, check_ats=True)

    @patch("tools.verify_pdf._extract_pypdf")
    def test_ats_check_passes_with_email_but_no_phone(self, mock_pypdf):
        # Phone is optional in profiles; missing phone warns but must not
        # fail ATS verification when email contact info is present.
        text = (
            "Jane Doe\n"
            "jane.doe@example.com | Bangalore, India\n"
            "Professional Experience\n"
            "Education\n"
            "Technical Skills\n"
        )
        mock_pypdf.return_value = (text, 1)
        verify_pdf(self.pdf, check_ats=True)

    @patch("tools.verify_pdf._extract_pypdf")
    def test_ats_check_fails_on_missing_contact_info(self, mock_pypdf):
        no_contact_text = (
            "Jane Doe\n"
            "Professional Experience\n"
            "Education\n"
        )
        mock_pypdf.return_value = (no_contact_text, 1)
        with self.assertRaisesRegex(VerificationError, "missing recognizable email address"):
            verify_pdf(self.pdf, check_ats=True)

    @patch("tools.verify_pdf._extract_pypdf")
    def test_ats_check_fails_on_leaked_macros_or_traps(self, mock_pypdf):
        trapped_text = (
            "Jane Doe\n"
            "jane@example.com | +1 555-123-4567\n"
            "Professional Experience\n"
            "Education\n"
            "\\item [Achievement]: swallowed text\n"
        )
        mock_pypdf.return_value = (trapped_text, 1)
        with self.assertRaisesRegex(VerificationError, "leaked unescaped LaTeX bullet bracket trap"):
            verify_pdf(self.pdf, check_ats=True)

    @patch("tools.verify_pdf._extract_pypdf")
    def test_ats_check_fails_on_replacement_chars(self, mock_pypdf):
        bad_font_text = (
            "Jane Doe\n"
            "jane@example.com | +91 9876543210\n"
            "Professional Experience\n"
            "Education\n"
            "Developed AI models using PyTorch �\n"
        )
        mock_pypdf.return_value = (bad_font_text, 1)
        with self.assertRaisesRegex(VerificationError, "replacement characters"):
            verify_pdf(self.pdf, check_ats=True)


class RunToolTests(unittest.TestCase):
    @patch("tools.verify_pdf.subprocess.run", side_effect=FileNotFoundError)
    def test_reports_missing_poppler_command(self, _mock_run):
        with self.assertRaisesRegex(VerificationError, "pip install pypdf"):
            run_tool(["pdftotext", "example.pdf", "-"])

    @patch("tools.verify_pdf.subprocess.run")
    def test_reports_unreadable_pdf(self, mock_run):
        mock_run.side_effect = subprocess.CalledProcessError(
            1, ["pdfinfo", "example.pdf"], stderr="invalid PDF"
        )

        with self.assertRaisesRegex(VerificationError, "invalid PDF"):
            run_tool(["pdfinfo", "example.pdf"])


class ManifestCrossCheckTests(unittest.TestCase):
    """Phase 6.6: the manifest is checked against the compiled PDF, not the generator."""

    def setUp(self):
        self.temp_dir = tempfile.TemporaryDirectory()
        self.root = Path(self.temp_dir.name)
        self.pdf = self.root / "cv.pdf"
        self.pdf.touch()
        self.manifest = self.root / "cv.manifest.json"
        self.doc = {
            "documentVersion": 1,
            "documentType": "resume",
            "posting": {"url": "https://x", "title": "Engineer", "company": "Acme"},
            "profile": "01-candidate-profile.md",
            "claims": [{"text": "Reduced p99 latency by 40%", "source": "01-candidate-profile.md#achievements", "grounded": True}],
            "ungrounded": [],
            "gaps": ["kubernetes"],
            "pageBudget": {"document": "resume", "pages": 1, "required": 1},
            "ats": {"extractable": True, "chars": 2841},
        }

    def write_manifest(self):
        self.manifest.write_text(json.dumps(self.doc), encoding="utf-8")

    @patch("tools.verify_pdf._extract_pypdf", return_value=("Reduced p99 latency by 40%\nExperience\nEducation", 1))
    def test_every_claim_must_appear_in_the_pdf_text(self, _pypdf):
        self.write_manifest()
        verify_pdf(self.pdf, manifest=self.manifest)

    @patch("tools.verify_pdf._extract_pypdf", return_value=("Different words here", 1))
    def test_a_claim_missing_from_the_pdf_fails(self, _pypdf):
        self.write_manifest()
        with self.assertRaisesRegex(VerificationError, "claim missing from the PDF text layer"):
            verify_pdf(self.pdf, manifest=self.manifest)

    @patch("tools.verify_pdf._extract_pypdf", return_value=("Reduced p99 latency by 40%", 1))
    def test_ungrounded_claims_fail_a_delivered_document(self, _pypdf):
        self.doc["ungrounded"] = ["Unverified claim"]
        self.write_manifest()
        with self.assertRaisesRegex(VerificationError, "ungrounded claim"):
            verify_pdf(self.pdf, manifest=self.manifest)

    @patch("tools.verify_pdf._extract_pypdf", return_value=("Reduced p99 latency by 40%", 2))
    def test_page_budget_is_asserted_per_document(self, _pypdf):
        self.write_manifest()
        with self.assertRaisesRegex(VerificationError, "page budget says 1 page"):
            verify_pdf(self.pdf, manifest=self.manifest)

    @patch("tools.verify_pdf._extract_pypdf", return_value=("[YOUR_PHONE] Reduced p99 latency by 40%", 1))
    def test_phone_placeholder_never_reaches_a_document(self, _pypdf):
        self.write_manifest()
        with self.assertRaisesRegex(VerificationError, r"\[YOUR_PHONE\]"):
            verify_pdf(self.pdf, manifest=self.manifest)


if __name__ == "__main__":
    unittest.main()
