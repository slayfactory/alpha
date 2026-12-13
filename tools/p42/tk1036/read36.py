#!/usr/bin/env python3
"""TK-1036 reader of the param-only engine batch (protocol PS-1378 section 7 / 9 / 11): the cells of `cells.py` against their line's control.
One reader = `tools/p42/tk1024/lib.py` (first-come rows, entries up to 13.11.2026, % of the deposit at position = deposit, no leverage, deposit $500 -> pp x 5 = $).
Per cell and year: n, the four vessel lines by exit kind (long wins = trail / ladder / take, P&L > 0; small wins = rt / be, > 0; small minuses = non-stop <= 0; stops), pp a month,
перехай (days), DD, WR, Sharpe, max stops / minuses in a row; paired against the control of the same line (Δ pp a month, 90 % 7-day-block interval, affected + same-count null p50 / p95);
the pair reads of the critic (A8 - A2 = rf effect; A2 - control = rk effect; A1 - A2 = the return exit beyond rk) and the paired trade list by group (no retest / K / R x base exit kind).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python read36.py <run root> <retests.csv> <out dir>
"""
import csv
import json
import os
import sys

import numpy as np

import lib as L
import null as N

R = L.R
ROOT, RT, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
LINES = {"L1": "x_e25_cn", "L2": "cn_s6p0_m2"}
ARMS = ("a1", "a8", "a2", "a9", "a3", "a4", "a7")
SMALLK = ("rt", "be")
BASE = "x_e25_cn"
LAB = {"a1": "A1 rt off (rf 0, rk 0)", "a2": "A2 rk 0 (rf 0.2)", "a3": "A3 rs 30 s", "a4": "A4 half lot far, no return", "a7": "A7 rf 0.1 (tighter)", "a8": "A8 rf 0.5 rk 0", "a9": "A9 rf 1.0 rk 0"}


def vessel(rr):
    out = {}
    for nm, f in (("long wins", lambda r: r["kind"] != "stop" and r["kind"] not in SMALLK and r["pnl"] > 0),
                  ("small wins", lambda r: r["kind"] in SMALLK and r["pnl"] > 0),
                  ("small minuses", lambda r: r["kind"] != "stop" and r["pnl"] <= 0),
                  ("stops", lambda r: r["kind"] == "stop")):
        s = [r for r in rr if f(r)]
        out[nm] = (len(s), sum(r["pnl"] for r in s) / 25.0)
    return out


def maxdd(rr, per):
    eq = np.cumsum(R.daily_sum(rr, per))
    return float((np.maximum.accumulate(np.r_[0.0, eq])[1:] - eq).max()) if len(eq) else 0.0


def stats(rr, per):
    x = L.sel(rr, per)
    m = R.metrics(x, per)
    v = vessel(x)
    mo = L.MONTHS[per]
    return dict(n=len(x), pp=m["pp"], usd=m["pp"] * 5.0, rehigh=m["rehigh"], dd=maxdd(x, per), wr=m["wr"], sharpe=m["sharpe"], mstop=m["max_stops_row"], mmin=m["max_minus_row"],
                vessel={k: dict(n=n, avg=(s / n if n else 0.0), pp=s / mo) for k, (n, s) in v.items()}, kinds={k: sum(1 for r in x if r["kind"] == k) for k in sorted({r["kind"] for r in x})})


def groups(path):
    g = {}
    for r in csv.DictReader(open(path)):
        k = (r["w"], r["sym"], int(r["sig"]))
        t_in, ext = r["t_in"], int(r["ext"])
        g[k] = "none" if not r["t_in"] else ("K" if int(t_in) < ext else "R")
    return g


def by_group(c, b, per, grp):
    cs, bs = {L.skey(r): r for r in L.sel(c, per)}, {L.skey(r): r for r in L.sel(b, per)}
    out = {}
    for k, br in bs.items():
        cr = cs.get(k)
        g = (grp.get((br["w"], br["sym"], br["sig"]), "?"), br["kind"])
        o = out.setdefault(g, dict(n=0, d=0.0, kinds={}))
        o["n"] += 1
        o["d"] += ((cr["pnl"] if cr else 0.0) - br["pnl"]) / 25.0 / L.MONTHS[per]
        if cr:
            o["kinds"][cr["kind"]] = o["kinds"].get(cr["kind"], 0) + 1
    return {f"{a}/{b_}": v for (a, b_), v in sorted(out.items())}


def paired(c, b, per, seed):
    lo, hi = L.interval(c, b, per, seed)
    nr = N.null_read(c, b, per, seed + 7)
    d = L.pp(c, per) - L.pp(b, per)
    return dict(d=d, lo=lo, hi=hi, half=(hi - lo) / 2.0, x_bar=(hi - lo) / 2.0 * 2.8 / 1.645, differ=L.differ(c, b, per), top5_out=L.top_out(c, b, per, 5), worst5_out=L.top_out(c, b, per, 5, True),
                null=dict(n=nr["n"], d=nr["d"], p50=nr["p50"], p95=nr["p95"], P=nr["P"], short=nr["short"]))


def main():
    os.makedirs(OUT, exist_ok=True)
    grp = groups(RT)
    rows = {c: L.rows(ROOT, c) for c in [BASE, LINES["L2"]] + [f"{a}_{ln.lower()}" for a in ARMS for ln in LINES]}
    res = dict(stats={}, paired={}, pairs={}, groups={})
    for ln, ctl in LINES.items():
        for c in [ctl] + [f"{a}_{ln.lower()}" for a in ARMS]:
            res["stats"][c] = {per: stats(rows[c], per) for per in L.PER}
            if c != ctl:
                res["paired"][f"{c} vs {ctl}"] = {per: paired(rows[c], rows[ctl], per, 1036 + len(res["paired"])) for per in L.PER}
                res["groups"][f"{c} vs {ctl}"] = {per: by_group(rows[c], rows[ctl], per, grp) for per in L.PER}
    for c in [f"{a}_l2" for a in ARMS]:                                    # L2 cells against the overall base x_e25_cn as well
        res["paired"][f"{c} vs {BASE}"] = {per: paired(rows[c], rows[BASE], per, 2036 + len(res["paired"])) for per in L.PER}
    res["paired"][f"{LINES['L2']} vs {BASE}"] = {per: paired(rows[LINES["L2"]], rows[BASE], per, 3036) for per in L.PER}
    for ln in LINES:                                                       # the critic's pair reads
        for nm, (x, y) in {"rf effect A8 - A2": (f"a8_{ln.lower()}", f"a2_{ln.lower()}"), "rk effect A2 - control": (f"a2_{ln.lower()}", LINES[ln]),
                           "return beyond rk A1 - A2": (f"a1_{ln.lower()}", f"a2_{ln.lower()}"), "rf 1.0 vs 0.5 A9 - A8": (f"a9_{ln.lower()}", f"a8_{ln.lower()}")}.items():
            res["pairs"][f"{ln} {nm}"] = {per: paired(rows[x], rows[y], per, 4036 + len(res["pairs"])) for per in L.PER}
    json.dump(res, open(f"{OUT}/engine-read.json", "w"), indent=1, default=float)
    print("ok", len(res["stats"]), "cells,", len(res["paired"]), "paired,", len(res["pairs"]), "pair reads")


if __name__ == "__main__":
    main()
