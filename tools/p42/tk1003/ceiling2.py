"""TK-1003 step 0b, BEFORE any pool is read: how many base trades each rolling rule touches and the most it can save if it never errs (the stops among them). Net, wins and small minuses of the touched trades are NOT printed here."""
import os
import sys

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403
from rules import *  # noqa: E402,F401,F403

R = load(sys.argv[1])
for cell in CELLS:
    rows = [r for r in R if r["cell"] == cell]
    add_history(rows)
    fcs = first_come(rows)
    print(f"## {cell}: {len(fcs)} first-come trades")
    for k, (txt, f) in ROLL.items():
        t = [r for r in fcs if f(r)]
        st = [r for r in t if r["cl"] == "stop"]
        print(f"  {k} [{txt}]: touches {len(t)} trades ({len(t) / len(fcs) * 100:.1f} %), stops among them {len(st)} · {fc(sum(r['pct'] for r in st))} → never-errs ceiling +{fc(-sum(r['pct'] for r in st), 2, False)} % = +{fc(-sum(r['pct'] for r in st) / (ndays('2025-08-01', LAST[cell]) / DAY), 2, False)} pp a month over the whole window")
