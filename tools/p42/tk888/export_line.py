#!/usr/bin/env python3
"""TK-888: export the candidate line (K0N + K5 + S1 = engine cell c5n, S1 3-day-rise set x1.5) as one CSV: one row per trade, with the
raw engine fields (short-trades.csv), the TK-886 flags (s1, m3, rg3, natr30, h3, qv24 ...) and the TK-863 features (mfe, mae).
  python3 export_line.py > line.csv          (srv; GATE root /data/tk886/gate)
"""
import csv
import os
import sys

sys.path.insert(0, "/data/tk863/code")
sys.path.insert(0, "/data/tk886/repo/tools/p42/tk882")
sys.argv = [sys.argv[0], "/data/tk886/gate"]
import cells_report as C  # noqa: E402
import t60_report as T  # noqa: E402

GATE = "/data/tk886/gate"
SIZE = 1.5
raw = {}
for w, t0, lo, hi in T.WIN:
    for r in csv.DictReader(open(f"{GATE}/hist/{w}/c5n/short-trades.csv")):
        raw[(w, r["sym"], int(r["sig_ms"]))] = r
for r in csv.DictReader(open(f"{GATE}/fwd/c5n/short-trades.csv")):
    raw[("fwd", r["sym"], int(r["sig_ms"]))] = r
rows = []
for w, t0, lo, hi in T.WIN:
    rows += C.ld(f"{GATE}/hist/{w}/c5n", w, t0, lo, hi)
rows += C.ld(f"{GATE}/fwd/c5n", "fwd", T.FWD_T0, T.FWD_LO, C.LAST, drop_forced_after=T.D)
ft = C.ftab_rows()
ctx = {}
for w in [x[0] for x in T.WIN] + ["fwd"]:
    for r in csv.DictReader(open(f"/data/tk881/ctx/ctx_{w}.csv")):
        ctx[(w, r["sym"], int(r["sig_ms"]))] = r
feat = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open("/data/tk886/in/features.csv"))}
out = csv.writer(sys.stdout)
cols = ["w", "sym", "day", "half", "sig_ms", "ent_ms", "ext_ms", "kind", "takes", "level", "entry_px_e8", "gross", "fees", "funding", "net_x5", "s1", "size", "pnl_line",
        "m3", "rg3", "natr30", "h3", "qv24", "qv60", "l685_n", "coin240", "beta", "mfe", "mae", "usd_k0", "span_pct", "gap_pct", "n_mem", "ret60", "ret15", "pos24"]
out.writerow(cols)
for r in sorted(rows, key=lambda r: r["ent"]):
    k = r["key"]
    x = raw[k]
    c = ctx.get(k, {})
    f = ft.get(k, {})
    e = feat.get((r["sym"], r["ent"]), {})
    s1 = int(c.get("s1", "") == "1")
    fac = SIZE if s1 else 1.0
    out.writerow([r["w"], r["sym"], r["day"], r["half"], r["sig"], r["ent"], r["ext"], r["kind"], x["takes"], x["level"], x["entry_px_e8"], x["gross"], x["fees"], x["funding"], f"{r['pnl']:.6f}", s1, fac,
                  f"{r['pnl'] * fac:.6f}", c.get("m3", ""), c.get("rg3", ""), f.get("natr30", ""), f.get("h3", ""), f.get("qv24", ""), f.get("qv60", ""), f.get("l685_n", ""), f.get("coin240", ""), f.get("beta", ""),
                  e.get("mfe", ""), e.get("mae", ""), e.get("usd", ""), e.get("span_pct", ""), e.get("gap_pct", ""), e.get("n_mem", ""), e.get("ret60", ""), e.get("ret15", ""), e.get("pos24", "")])
