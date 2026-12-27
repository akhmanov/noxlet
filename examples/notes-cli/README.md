# Offline Notes CLI

A local notes command-line tool using only Python 3.10+ and SQLite. Notes are stored in `notes.db` in the current directory by default; pass `--db PATH` before the command to use another database.

## Usage

```text
python3 -B notes.py [--db PATH] add TEXT
python3 -B notes.py [--db PATH] list
python3 -B notes.py [--db PATH] search QUERY
python3 -B notes.py [--db PATH] delete ID
```

`add` prints the new, persistent ID. `list` and `search` print ascending IDs followed by a tab and the note text. Search is a case-insensitive Unicode literal substring match (so `%` and `_` are ordinary characters). Blank notes and queries, invalid IDs, and IDs that do not exist produce an error on stderr and a nonzero exit status.

Examples:

```sh
python3 -B notes.py add "Buy tea"
python3 -B notes.py list
python3 -B notes.py search tea
python3 -B notes.py delete 1
```

Run the tests with `python3 -B -m unittest -v test_notes`.
