import contextlib
import io
import tempfile
import unittest
from pathlib import Path

import notes


class NotesTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.db = str(Path(self.temp.name) / "notes.db")

    def tearDown(self):
        self.temp.cleanup()

    def invoke(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            status = notes.main(["--db", self.db, *args])
        return status, out.getvalue(), err.getvalue()

    def test_persistence_order_and_ids_never_reused(self):
        self.assertEqual(self.invoke("add", "first")[1], "1\n")
        self.assertEqual(self.invoke("add", "second")[1], "2\n")
        self.assertEqual(self.invoke("list")[1], "1\tfirst\n2\tsecond\n")
        self.assertEqual(self.invoke("delete", "1")[0], 0)
        self.assertEqual(self.invoke("add", "third")[1], "3\n")
        self.assertEqual(self.invoke("list")[1], "2\tsecond\n3\tthird\n")

    def test_casefold_unicode_and_literal_wildcards(self):
        self.invoke("add", "Straße 100%_done")
        self.assertEqual(self.invoke("search", "STRASSE")[1], "1\tStraße 100%_done\n")
        self.assertEqual(self.invoke("search", "%_")[1], "1\tStraße 100%_done\n")
        self.assertEqual(self.invoke("search", "100x")[1], "")

    def test_rejects_blank_and_invalid_or_missing_ids(self):
        for args in (("add", "  "), ("search", "\t"), ("delete", "nope"),
                     ("delete", "0"), ("delete", "999")):
            status, _, err = self.invoke(*args)
            self.assertNotEqual(status, 0)
            self.assertTrue(err.strip())

    def test_rejects_id_above_sqlite_integer_range_without_deleting(self):
        self.invoke("add", "keep me")
        status, out, err = self.invoke("delete", "9223372036854775808")
        self.assertNotEqual(status, 0)
        self.assertEqual(out, "")
        self.assertIn("9223372036854775807", err)
        self.assertNotIn("Traceback", err)
        self.assertEqual(self.invoke("list")[1], "1\tkeep me\n")

    def test_maximum_signed_sqlite_id_is_accepted_for_lookup(self):
        status, _, err = self.invoke("delete", "9223372036854775807")
        self.assertNotEqual(status, 0)
        self.assertIn("does not exist", err)
        self.assertNotIn("Traceback", err)


if __name__ == "__main__":
    unittest.main()
