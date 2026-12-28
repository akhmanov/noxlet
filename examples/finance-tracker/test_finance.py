import subprocess
import sys
import unittest
from pathlib import Path
from io import BytesIO
from finance import Handler

ROOT = Path(__file__).parent


class FinanceTests(unittest.TestCase):
    def test_balance_signed_integer_cents(self):
        for values, expected in ((["100", "-30"], "70\n"), (["-8", "2", "0"], "-6\n")):
            result = subprocess.run([sys.executable, "-B", str(ROOT / "finance.py"), "balance", *values], cwd=ROOT, capture_output=True, text=True, check=True)
            self.assertEqual((result.stdout, result.stderr), (expected, ""))

    def test_html_escaping_and_calendar_month_query(self):
        from finance import esc
        self.assertEqual(esc('<script a="b">&'), "&lt;script a=&quot;b&quot;&gt;&amp;")

    def test_entry_rejects_day_outside_selected_month(self):
        body = b"month=2026-03&day=2026-04-01&kind=expense&category=Food&amount=1"
        class Request:
            path = "/entry"
            headers = {"Content-Length": str(len(body))}
            rfile = BytesIO(body)
            wfile = BytesIO()
            def send_response(self, status): self.status = status
            def send_header(self, *args): pass
            def end_headers(self): pass
            def page(self, body, status): self.status = status

        request = Request()
        Handler.do_POST(request)
        self.assertEqual(request.status, 400)

    def test_entry_rejects_fractional_cent_without_inserting(self):
        import tempfile
        from unittest.mock import patch
        body = b"month=2026-03&day=2026-03-01&kind=expense&category=Food&amount=1.001"
        class Request:
            path = "/entry"
            headers = {"Content-Length": str(len(body))}
            rfile = BytesIO(body)
            wfile = BytesIO()
            def send_response(self, status): self.status = status
            def send_header(self, *args): pass
            def end_headers(self): pass
            def page(self, body, status): self.status = status

        with tempfile.TemporaryDirectory() as directory, patch("finance.DB", str(Path(directory) / "finance.sqlite3")):
            request = Request()
            Handler.do_POST(request)
            self.assertEqual(request.status, 400)
            self.assertFalse(Path(directory, "finance.sqlite3").exists())


if __name__ == "__main__":
    unittest.main()
