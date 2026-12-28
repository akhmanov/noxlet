"""Independent operator checks for the unapproved second-task candidate."""

import csv
import io
import sqlite3
import tempfile
import threading
import unittest
from http.client import HTTPConnection
from http.server import HTTPServer
from pathlib import Path
from unittest.mock import patch
from urllib.parse import urlencode

import finance


class Acceptance(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.db = Path(directory.name) / 'trial.sqlite3'
        database = patch.object(finance, 'DB', str(self.db))
        database.start()
        self.addCleanup(database.stop)
        self.server = HTTPServer(('127.0.0.1', 0), finance.Handler)
        self.addCleanup(self.server.server_close)
        thread = threading.Thread(target=self.server.serve_forever, args=(0.02,), daemon=True)
        thread.start()
        self.addCleanup(thread.join, 2)
        self.addCleanup(self.server.shutdown)

    def request(self, path, status=200, **fields):
        conn = HTTPConnection(*self.server.server_address, timeout=3)
        try:
            conn.request('POST' if fields else 'GET', path,
                         urlencode(fields) if fields else None,
                         {'Content-Type': 'application/x-www-form-urlencoded'})
            response = conn.getresponse()
            body = response.read().decode()
            self.assertEqual(response.status, status, body)
            return body
        finally:
            conn.close()

    def test_calendar_boundary_persistence_budget_and_export(self):
        self.request('/budget', 303, month='2026-03', category='Food', amount='50.00')
        for day, kind, category, amount, note in [
            ('2026-03-01', 'income', 'Salary', '123.45', 'pay'),
            ('2026-03-31', 'expense', 'Food', '10.05', '<tea>, кофе'),
            ('2026-04-01', 'expense', 'Food', '9.99', 'April'),
        ]:
            self.request('/entry', 303, month=day[:7], day=day, kind=kind,
                         category=category, amount=amount, note=note)
        with sqlite3.connect(self.db) as db:
            rows = db.execute('SELECT amount, typeof(amount) FROM entries ORDER BY day').fetchall()
        self.assertEqual(rows, [(12345, 'integer'), (1005, 'integer'), (999, 'integer')])
        march = self.request('/?month=2026-03')
        for text in ['Income: $123.45', 'Expenses: $10.05', 'Net: $113.40',
                     'Food: $10.05 / budget $50.00', '&lt;tea&gt;, кофе']:
            self.assertIn(text, march)
        self.assertNotIn('<tea>', march)
        self.assertNotIn('April', march)
        april = self.request('/?month=2026-04')
        self.assertNotIn('кофе', april)
        self.assertNotIn('$50.00', april)
        self.assertIn('Expenses: $9.99', april)
        exported = list(csv.reader(io.StringIO(self.request('/export?month=2026-03'))))
        self.assertEqual(exported[1:], [
            ['2026-03-01', 'income', 'Salary', '12345', 'pay'],
            ['2026-03-31', 'expense', 'Food', '1005', '<tea>, кофе'],
        ])

    def test_invalid_entries_do_not_change_the_ledger(self):
        for day, amount in [('2026-02-31', '10'), ('2026-02-02', '1.001'),
                            ('2026-02-02', '0'), ('2026-02-02', '9' * 40)]:
            self.request('/entry', 400, month='2026-02', day=day,
                         amount=amount, kind='expense', category='Food')
        self.assertEqual(len(self.request('/export?month=2026-02').splitlines()), 1)
