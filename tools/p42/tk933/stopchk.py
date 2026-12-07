"""TK-933 cause check (not in PS-1204, descriptive): D2 universe — did the spot go below L_s − 0,1 NATR after the entry at all, by line, and was it XT-flagged.
  python3 stopchk.py   (srv paths /data/tk933, /data/tk911)
"""
import csv, sys, numpy as np
sys.path[:0] = ["/data/tk933/code/tools/p42", "/data/tk933/code/tools/p42/tk911", "/data/tk933/code/tools/p42/tk908"]
import tick as TK
U = [r for r in csv.DictReader(open("/data/tk933/uni.csv")) if r["D"] == "D2" and r["notick"] == "0"]
tr = {(r["year"], r["w"], r["cell"], r["sym"], r["sig_min"]): r for r in csv.DictReader(open("/data/tk911/trades.csv"))}
ev = {(e["cell"], e["year"], e["sym"], e["ts"]) for e in csv.DictReader(open("/data/tk933/ev.csv")) if e["D"] == "D2" and e["delta"] == "0.1N" and e["R"] == "30" and e["win"] == "XT"}
import collections
c = collections.Counter()
for r in U:
    ln = "stop" if r["kind"] == "stop" else ("win" if float(r["usd"]) > 0 else "minus")
    t = tr[(r["year"], r["w"], r["cell"], r["sym"], r["sig_min"])]
    mult = int(t["mult"]); Ls = float(r["Ls"]); L = float(r["L"]); natr = float(r["natr"])
    S = TK.Tape("spot", t["spot"]).span(int(r["te"]), int(r["tx"]))
    if S is None or not len(S[0]):
        c[(ln, "nodata")] += 1; continue
    lo = float(S[1].min()) * mult
    pierced = lo < Ls * (1 - 0.1 * natr)
    flagged = (r["cell"], r["year"], r["sym"], r["ts"]) in ev
    c[(ln, "pierced" if pierced else "never pierced", "flagged" if flagged else "-")] += 1
for k, v in sorted(c.items()): print(k, v)
