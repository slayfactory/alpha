#!/usr/bin/env python3
"""TK-1029 pick: choose the 5 illustration trades from retests.csv by fixed rules (stdlib only) and print the group statistics they are drawn from.

R1 (rt, fell far): exit kind rt, retest held, retest band entry BEFORE our exit, break -> band entry >= 1 s apart (not a same-millisecond spike), 24 h windows complete; the 2 with the largest fall after our exit (post24_min).
R2 (retest held, went on to a win): exit kind trail, P&L > 0, retest held, retest peak >= 120 s before our exit, 24 h windows complete; the 2 nearest the group median P&L.
R3 (tail): retest failed (went above the band UP first), 24 h windows complete, ASCII symbol; the largest 4 h run-up from the retest peak (r4_max; 4 h so that the run-up is inside the 6 h chart).
  usage: python pick.py <retests.csv> <out picks.csv>
"""
import csv
import statistics as S
import sys

rr = list(csv.DictReader(open(sys.argv[1], encoding="utf-8")))
f = lambda x: float(x) if x != "" else None
I = lambda r, k: int(r[k])
out = []


def grp(name, g, key=None):
    v = [f(r[key]) for r in g] if key else []
    qs = ""
    if v:
        s = sorted(v)
        qs = " " + key + " min/p25/med/p75/max " + "/".join(f"{s[int(p * (len(s) - 1))]:.2f}" for p in (0, .25, .5, .75, 1))
    print(f"{name}: n={len(g)}{qs}")


print("all", len(rr), "cls D=1%:", {c: sum(1 for r in rr if r["cls"] == c) for c in ("nobreak", "noreturn", "held", "failed", "open")})
for k in ("rt", "trail", "stop"):
    g = [r for r in rr if r["kind"] == k]
    print(" ", k, len(g), {c: sum(1 for r in g if r["cls"] == c) for c in ("nobreak", "noreturn", "held", "failed", "open")})
rt_held = [r for r in rr if r["kind"] == "rt" and r["cls"] == "held" and r["post24_full"] == "1" and r["post24_min"] != ""]
grp("rt held, 24 h full", rt_held, "post24_min")
before = [r for r in rt_held if I(r, "t_in") < I(r, "ext")]
grp("  band entry before our exit", before, "post24_min")
same_ms = [r for r in before if I(r, "t_in") - I(r, "t_break") < 1000]
print("  of which break -> band entry < 1 s (flash wick):", len(same_ms))
vis = [r for r in before if I(r, "t_in") - I(r, "t_break") >= 1000 and r["h24_full"] == "1"]
grp("  and break -> band entry >= 1 s", vis, "post24_min")
vis.sort(key=lambda r: f(r["post24_min"]))
for r in vis[:2]:
    r["pick"] = "R1"
w = [r for r in rr if r["kind"] == "trail" and f(r["pnl_pct"]) > 0 and r["cls"] == "held" and r["h24_full"] == "1" and r["r24_full"] == "1" and I(r, "t_peak") <= I(r, "ext") - 120_000]
grp("trail wins, retest held, peak >= 120 s before exit", w, "pnl_pct")
med = S.median(f(r["pnl_pct"]) for r in w)
w.sort(key=lambda r: abs(f(r["pnl_pct"]) - med))
for r in w[:2]:
    r["pick"] = "R2"
fl = [r for r in rr if r["cls"] == "failed" and r["h24_full"] == "1" and r["r24_full"] == "1" and r["sym"].isascii()]
grp("failed retests (ASCII symbol)", fl, "r4_max")
grp("failed retests (ASCII symbol)", fl, "r24_max")
fl.sort(key=lambda r: -f(r["r4_max"]))
fl[0]["pick"] = "R3"
picks = [r for r in rr if r.get("pick")]
print("picked:", [(r["pick"], r["sym"], r["ent"]) for r in picks])
keys = list(rr[0]) + ["pick"]
with open(sys.argv[2], "w", newline="", encoding="utf-8") as fo:
    wr = csv.DictWriter(fo, fieldnames=keys)
    wr.writeheader()
    wr.writerows(picks)
