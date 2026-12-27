#!/usr/bin/env python3
"""A small offline notes CLI backed by SQLite."""

import argparse
import sqlite3
import sys


def connect(path):
    db = sqlite3.connect(path)
    db.execute(
        "CREATE TABLE IF NOT EXISTS notes "
        "(id INTEGER PRIMARY KEY AUTOINCREMENT, text TEXT NOT NULL)"
    )
    return db


def run(args):
    with connect(args.db) as db:
        if args.command == "add":
            if not args.text.strip():
                raise ValueError("note text cannot be blank")
            cursor = db.execute("INSERT INTO notes (text) VALUES (?)", (args.text,))
            print(cursor.lastrowid)
        elif args.command == "list":
            rows = db.execute("SELECT id, text FROM notes ORDER BY id").fetchall()
            for note_id, text in rows:
                print(f"{note_id}\t{text}")
        elif args.command == "search":
            if not args.query.strip():
                raise ValueError("search query cannot be blank")
            query = args.query.casefold()
            rows = db.execute("SELECT id, text FROM notes ORDER BY id").fetchall()
            for note_id, text in rows:
                if query in text.casefold():
                    print(f"{note_id}\t{text}")
        elif args.command == "delete":
            try:
                note_id = int(args.id)
            except ValueError:
                raise ValueError("ID must be a positive integer") from None
            if note_id <= 0:
                raise ValueError("ID must be a positive integer")
            if note_id > 2**63 - 1:
                raise ValueError("ID must not exceed 9223372036854775807")
            cursor = db.execute("DELETE FROM notes WHERE id = ?", (note_id,))
            if cursor.rowcount == 0:
                raise ValueError(f"note ID {note_id} does not exist")


def main(argv=None):
    parser = argparse.ArgumentParser(description="Manage offline notes")
    parser.add_argument("--db", default="notes.db", help="SQLite database path (default: notes.db)")
    commands = parser.add_subparsers(dest="command", required=True)
    add = commands.add_parser("add", help="add a note")
    add.add_argument("text")
    commands.add_parser("list", help="list notes")
    search = commands.add_parser("search", help="search notes")
    search.add_argument("query")
    delete = commands.add_parser("delete", help="delete a note by ID")
    delete.add_argument("id")
    args = parser.parse_args(argv)
    try:
        run(args)
    except (ValueError, sqlite3.Error) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
