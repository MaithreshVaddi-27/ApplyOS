"""Regression tests for tools/fetch_page.py security and size bounds."""

import gzip
import io
import tempfile
import unittest
import urllib.request
from pathlib import Path
from unittest.mock import patch

from tools import fetch_page


class _FakeResponse:
    def __init__(self, body: bytes, status: int = 200):
        self._buf = io.BytesIO(body)
        self.status = status

    def read(self, n: int = -1) -> bytes:
        return self._buf.read(n)

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False


class FetchPageTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.out = Path(self.tmp.name) / "page.html"
        self.addCleanup(self.tmp.cleanup)

    def test_rejects_non_http_schemes(self):
        for url in ("file:///etc/passwd", "data:text/html,hi", "ftp://example.com/a"):
            with self.subTest(url=url):
                with self.assertRaisesRegex(ValueError, "non-HTTP URL scheme"):
                    fetch_page.fetch(url, self.out)

    def test_rejects_redirect_to_non_http_scheme(self):
        handler = fetch_page._HttpOnlyRedirectHandler()
        req = urllib.request.Request("https://example.com/start")
        for target in ("file:///etc/passwd", "ftp://example.com/file", "data:text/plain,x"):
            with self.subTest(target=target):
                with self.assertRaisesRegex(ValueError, "non-HTTP URL scheme"):
                    handler.redirect_request(req, None, 302, "Found", {}, target)

    def test_enforces_response_size_limit(self):
        with patch.object(fetch_page._OPENER, "open", return_value=_FakeResponse(b"x" * 20)):
            with self.assertRaisesRegex(ValueError, "exceeded 10 byte limit"):
                fetch_page.fetch("https://example.com/big", self.out, max_bytes=10)

    def test_enforces_decompressed_size_limit(self):
        payload = gzip.compress(b"a" * 200)
        with patch.object(fetch_page._OPENER, "open", return_value=_FakeResponse(payload)):
            with self.assertRaisesRegex(ValueError, "decompressed body exceeded 50 byte limit"):
                fetch_page.fetch("https://example.com/bomb", self.out, max_bytes=50)

    def test_writes_gzipped_body_within_limit(self):
        payload = gzip.compress(b"hello world")
        with patch.object(fetch_page._OPENER, "open", return_value=_FakeResponse(payload)):
            summary = fetch_page.fetch("https://example.com/ok", self.out, max_bytes=1024)
        self.assertEqual(summary, "HTTP 200 size=11")
        self.assertEqual(self.out.read_bytes(), b"hello world")


if __name__ == "__main__":
    unittest.main()
