#!/usr/bin/env python3
"""TK-828: load works.tsv and the markdown tables «Findings», «Statements», «Tests» of the card into /data/p42-tk828/tk828.sqlite (В-179).

  python3 load_tables.py <dir with works.tsv and TK-828.md> [sqlite path]"""
import csv
import os
import sqlite3
import sys


def md_table(text, section):
    part = text.split("\n## " + section + "\n", 1)[1].split("\n## ", 1)[0]
    rows = [[c.strip() for c in ln.strip().strip("|").split(" | ")] for ln in part.splitlines() if ln.startswith("|")]
    head, body = rows[0], [r for r in rows[2:] if len(r) == len(rows[0])]
    return head, body


def put(db, name, head, body):
    cols = ["c%d_%s" % (i, "".join(ch if ch.isalnum() else "_" for ch in h.lower())[:24] or "x") for i, h in enumerate(head)]
    db.execute('drop table if exists "%s"' % name)
    db.execute('create table "%s" (%s)' % (name, ", ".join('"%s" text' % c for c in cols)))
    db.executemany('insert into "%s" values (%s)' % (name, ",".join("?" * len(cols))), body)
    print(name, len(body), "rows")


d = sys.argv[1]
db = sqlite3.connect(sys.argv[2] if len(sys.argv) > 2 else "/data/p42-tk828/tk828.sqlite")
with open(os.path.join(d, "works.tsv"), encoding="utf-8") as f:
    r = list(csv.reader(f, delimiter="\t"))
put(db, "works", r[0], r[1:])
card = open(os.path.join(d, "TK-828.md"), encoding="utf-8").read()
for name, sec in (("findings", "Findings"), ("statements", "Statements"), ("tests", "Tests")):
    put(db, name, *md_table(card, sec))
db.commit()
