#!/usr/bin/env python3
"""TK-943 A: the extraction events = the k5n2 touch-part fills (the price first reaches L after the signal) of the joined K5N trades.

  python3 events.py <join.csv> <events.csv>
"""
import csv
import sys

rows = [r for r in csv.DictReader(open(sys.argv[1])) if r["t_fill"] == "1"]
with open(sys.argv[2], "w", newline="") as fo:
    w = csv.DictWriter(fo, ["ev", "sym", "t_ms", "L", "day", "t_sig", "out"])
    w.writeheader()
    for r in rows:
        w.writerow(dict(ev="tfill", sym=r["sym"], t_ms=r["t_entry"], L=r["L"], day=r["day"], t_sig=r["t"], out=""))
print(len(rows), "events")
