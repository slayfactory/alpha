#!/usr/bin/env python3
"""TK-886: K0N inputs for the static TK-871 scripts (H3 no-progress exit `tk871_an.py`, H13 cooldown `tk871_serial.py`).
  python3 night_inputs.py <GATE_ROOT> <tape_trades.csv> <trades_table.csv> <out dir>
Keeps the rows whose (sym, entry_ms) is a trade of the gate cell `cn` (= K0N: K0 minus signal hour 00:00-03:59 GMT+4); everything else (thresholds, cells) of the TK-871 scripts is unchanged."""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
ARGV = sys.argv[:]
sys.argv = [ARGV[0], ARGV[1]]
import cells_report as C  # noqa: E402

tape, tab, out = ARGV[2], ARGV[3], ARGV[4]
keys = {(r["sym"], r["ent"]) for r in C.load_cell("cn")}
os.makedirs(out, exist_ok=True)
for src, kc, name in ((tape, "ent_ms", "tape_trades.csv"), (tab, "entry_ms", "trades_table.csv")):
    rd = csv.DictReader(open(src))
    rows = [r for r in rd if (r["sym"], int(r[kc])) in keys]
    with open(os.path.join(out, name), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=rd.fieldnames)
        w.writeheader()
        w.writerows(rows)
    print(name, len(rows), "of", len(keys), "K0N keys")
    assert len(rows) == len(keys), (name, len(rows), len(keys))
