#!/usr/bin/env python3
"""Offline personal finance tracker."""
import argparse
import csv
import html
import io
import re
import sqlite3
from datetime import date
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import parse_qs, urlparse

DB = "finance.sqlite3"


def db():
    con = sqlite3.connect(DB)
    con.execute("CREATE TABLE IF NOT EXISTS entries (id INTEGER PRIMARY KEY, day TEXT, kind TEXT, category TEXT, amount INTEGER, note TEXT)")
    con.execute("CREATE TABLE IF NOT EXISTS budgets (month TEXT, category TEXT, amount INTEGER, PRIMARY KEY(month,category))")
    return con


def esc(s): return html.escape(str(s), quote=True)
def money(c): return f"${c / 100:,.2f}"


class Handler(BaseHTTPRequestHandler):
    def page(self, body, status=200, typ="text/html; charset=utf-8"):
        self.send_response(status); self.send_header("Content-Type", typ); self.end_headers(); self.wfile.write(body.encode())

    def do_GET(self):
        q = parse_qs(urlparse(self.path).query)
        month = q.get("month", [date.today().strftime("%Y-%m")])[0]
        try: date.fromisoformat(month + "-01")
        except ValueError: month = date.today().strftime("%Y-%m")
        with db() as c:
            if urlparse(self.path).path == "/export":
                rows = c.execute("SELECT day,kind,category,amount,note FROM entries WHERE substr(day,1,7)=? ORDER BY day,id", (month,)).fetchall()
                out = io.StringIO(); w = csv.writer(out); w.writerow(["date","type","category","cents","note"]); w.writerows(rows)
                self.send_response(200); self.send_header("Content-Type", "text/csv"); self.send_header("Content-Disposition", 'attachment; filename="finance.csv"'); self.end_headers(); self.wfile.write(out.getvalue().encode()); return
            rows = c.execute("SELECT day,kind,category,amount,note FROM entries WHERE substr(day,1,7)=? ORDER BY day DESC,id DESC", (month,)).fetchall()
            income = sum(r[3] for r in rows if r[1] == "income"); expense = sum(r[3] for r in rows if r[1] == "expense")
            budgets = dict(c.execute("SELECT category,amount FROM budgets WHERE month=?", (month,)))
            cats = sorted({r[2] for r in rows} | budgets.keys())
            totals = {cat: sum(r[3] for r in rows if r[2] == cat and r[1] == "expense") for cat in cats}
        entries = "".join(f"<tr><td>{esc(d)}</td><td>{esc(k)}</td><td>{esc(cat)}</td><td>{money(a)}</td><td>{esc(n)}</td></tr>" for d,k,cat,a,n in rows)
        stats = "".join(f"<li>{esc(cat)}: {money(totals[cat])} / budget {money(budgets.get(cat,0))}</li>" for cat in cats)
        self.page(f'''<!doctype html><meta charset="utf-8"><title>Finance</title><style>body{{font:16px system-ui;max-width:900px;margin:2em auto;background:#f5f7fa;color:#17233c}}section{{background:white;padding:1em;margin:1em 0;border-radius:12px}}input,select,button{{padding:.6em;margin:.2em}}table{{width:100%;text-align:left}}</style><h1>Personal Finance</h1>
<form><label>Month <input type="month" name="month" value="{esc(month)}"></label><button>View</button> <a href="/export?month={esc(month)}">Download CSV</a></form>
<section><h2>Monthly overview</h2><p>Income: {money(income)} · Expenses: {money(expense)} · Net: {money(income-expense)}</p><h3>Category totals and budgets</h3><ul>{stats}</ul></section>
<section><h2>Add income or expense</h2><form method="post" action="/entry"><input type="hidden" name="month" value="{esc(month)}"><input type="date" name="day" required value="{esc(month)}-01"><select name="kind"><option>income</option><option>expense</option></select><input name="category" required maxlength="60" placeholder="Category"><input name="amount" type="number" min="0.01" step="0.01" required placeholder="USD"><input name="note" maxlength="200" placeholder="Note"><button>Save</button><button type="reset">Clear</button></form></section>
<section><h2>Monthly category budget</h2><form method="post" action="/budget"><input type="hidden" name="month" value="{esc(month)}"><input name="category" required maxlength="60" placeholder="Category"><input name="amount" type="number" min="0" step="0.01" required placeholder="USD budget"><button>Save budget</button><button type="reset">Clear</button></form></section>
<section><h2>Transactions</h2><table><tr><th>Date</th><th>Type</th><th>Category</th><th>Amount</th><th>Note</th></tr>{entries}</table></section>''')

    def do_POST(self):
        data = parse_qs(self.rfile.read(int(self.headers.get("Content-Length", 0))).decode(errors="replace"))
        def val(key): return data.get(key, [""])[0].strip()
        try:
            month = val("month"); date.fromisoformat(month + "-01")
            day = val("day") or month + "-01"; date.fromisoformat(day)
            if day[:7] != month: raise ValueError()
            cat = val("category"); raw_amount = val("amount")
            if not re.fullmatch(r"\d+(?:\.\d{1,2})?", raw_amount): raise ValueError()
            whole, _, fraction = raw_amount.partition(".")
            amount = int(whole) * 100 + int((fraction + "00")[:2])
            if not cat or len(cat)>60 or amount < 0: raise ValueError()
            with db() as c:
                if self.path == "/budget": c.execute("INSERT OR REPLACE INTO budgets VALUES (?,?,?)", (month,cat,amount))
                elif self.path == "/entry" and val("kind") in ("income","expense") and amount > 0 and len(val("note")) <= 200:
                    c.execute("INSERT INTO entries(day,kind,category,amount,note) VALUES(?,?,?,?,?)", (day,val("kind"),cat,amount,val("note")))
                else: raise ValueError()
            self.send_response(303); self.send_header("Location", "/?month="+month); self.end_headers()
        except (ValueError, OverflowError): self.page("Invalid input. Go back and check the form.", 400)


def main():
    p=argparse.ArgumentParser(description="Local finance tools"); sub=p.add_subparsers(dest="command"); b=sub.add_parser("balance",help="sum integer cents"); b.add_argument("cents",nargs="+",type=int); a=p.parse_args()
    if a.command == "balance": print(sum(a.cents))
    else: HTTPServer(("127.0.0.1",8000),Handler).serve_forever()

if __name__ == "__main__": main()
