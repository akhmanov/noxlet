# Finance

This standalone application preserves the outcome of an earlier operator trial. For current team configuration, see [the YAML example](../team/noxlet.yaml).

**Operator-corrected field-trial example, not an approved Noxlet delivery.** The first task was committed. The second exhausted its rework allowance before review. The operator added `test_acceptance.py`, reproduced a crash when loading a month with a budget and fixed the category lookup in this copy. Run `python3 -B -m unittest -v` to include the local HTTP and SQLite checks. Use sample data only.

An offline personal finance tracker using Python's standard library and local SQLite.

Run the local web app with:

```sh
python3 -B finance.py
```

It listens only on `127.0.0.1:8000`, stores `finance.sqlite3` in the current directory, and uses USD and calendar months. Record income and expenses, set monthly category budgets, review month-filtered totals and category comparisons, and download the selected month's transactions as CSV. Forms have browser validation and Clear (reset) actions; invalid requests are rejected by the server too. To add signed integer cents, run:

```sh
python3 -B finance.py balance 100 -30
```

This prints `70`. Run the tests with `python3 -B -m unittest -v test_finance`.
