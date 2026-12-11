#!/usr/bin/env python3
"""TK-1003 critic: the setup's own stats known at the signal, from the stored engine files `short-setup.csv` (no engine run, read-only).

  ssh srv '/data/tk592/venv/bin/python -I -' < tools/p42/tk1003/critic_setup.py > docs/research/reviews/tk1003-critic-2026-12-11/critic_setup.csv

One line per (cell, sym, sig) of the two base cells: level age, members (touches), approach / consolidation, pierce, distance of the signal,
the next alive level beyond ours in the trade direction (`next`, the engine's `tn` target, known at the signal minute) and the coin's other alive levels (`other`).
Only rows / fields that exist at the signal are read: the `level` row's `to_ms`, `end=` and `pierce_ms` describe the level's later end and are NOT used;
versions (`ver`) are counted only when they start at or before the signal.
"""
import csv
import datetime as dt
import os
import sys

UTC = dt.timezone.utc
CELLS = (("K0N", "/data/tk1000/p/run", "x_e25_cn"), ("K5N", "/data/tk999/p/run", "k5n_e25"))
T0 = {"y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11", "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09",
      "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}


def ms_of(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=UTC).timestamp() * 1000)


def kv(s):
    o = {}
    for p in s.replace("; ", ";").split(";"):
        if "=" in p:
            a, b = p.split("=", 1)
            o[a.strip()] = b.strip()
    return o


F = ["cell", "w", "sym", "sig", "level", "lvl_age_min", "min_from_set", "min_from_pivot", "setup_age_min", "oldest_age_min", "max_gap_min", "members", "cascade_width_pct",
     "touches", "vers", "inner", "next", "other", "first_touch", "consol_in_band", "consol_share_pct", "consol_gap_pct", "pierce_min", "max_wick_pct", "sig_dist_bps", "tick_pct", "first_bar", "next_dist_pct", "other_live", "other_used", "other_near_pct"]
w = csv.writer(sys.stdout)
w.writerow(F)
seen_roles = {}
for cell, root, name in CELLS:
    for win, t0 in T0.items():
        p = f"{root}/{win}/{name}/short-setup.csv"
        if not os.path.exists(p):
            continue
        b = ms_of(t0)
        S = {}
        for r in csv.DictReader(open(p, encoding="utf-8")):
            k = (r["sym"], r["level"], r["sig_ms"])
            S.setdefault(k, []).append(r)
            if r["role"] in ("other", "next", "first_touch", "inner") and seen_roles.get(r["role"], 0) < 3:
                seen_roles[r["role"]] = seen_roles.get(r["role"], 0) + 1
                print("#", r, file=sys.stderr)
        for (sym, level, sig_ms), rr in S.items():
            sg = int(sig_ms)
            o = dict(cell=cell, w=win, sym=sym, sig=b + sg, level=level)
            by = {}
            for r in rr:
                by.setdefault(r["role"], []).append(r)
            lv = by.get("level", [None])[0]
            px = int(lv["px_e8"]) if lv else 0
            if lv:
                o["lvl_age_min"] = (sg - int(lv["from_ms"])) / 60000.0
                o["first_bar"] = kv(lv["reason"]).get("first_bar", "")
            a = by.get("age", [None])[0]
            if a:
                d = kv(a["reason"])
                for x in ("min_from_set", "min_from_pivot", "setup_age_min", "oldest_age_min", "max_gap_min", "members", "cascade_width_pct"):
                    o[x] = d.get(x, "")
            o["touches"] = len(by.get("touch", []))
            o["vers"] = sum(1 for r in by.get("ver", []) if r["from_ms"] and int(r["from_ms"]) <= sg)
            for x in ("inner", "next", "other"):
                o[x] = len(by.get(x, []))
            ft = by.get("first_touch", [None])[0]
            o["first_touch"] = (ft["reason"].split(";")[0][:24] if ft else "")
            c = by.get("consol", [None])[0]
            if c:
                d = kv(c["reason"])
                o["consol_in_band"], o["consol_share_pct"], o["consol_gap_pct"] = d.get("in_band", ""), d.get("share_pct", ""), d.get("nearest_close_gap_pct", "")
            mp = by.get("main_pierce", [None])[0]
            if mp:
                d = kv(mp["reason"])
                o["pierce_min"] = d.get("pierce_minutes", "")
                o["max_wick_pct"] = f"{int(d.get('max_wick_e8', 0)) / px * 100:.5f}" if px else ""
            ze = by.get("zone_entry", [None])[0]
            if ze and px:
                d = kv(ze["reason"])
                if "signal dist_e8" in d:
                    o["sig_dist_bps"] = f"{int(d['signal dist_e8']) / 1e4:.3f}"
            nx = by.get("next", [None])[0]
            if nx and px:
                o["next_dist_pct"] = f"{abs(int(nx['px_e8']) - px) / px * 100:.4f}"
            ot = by.get("other", [])
            o["other_live"] = sum(1 for r in ot if r["reason"].startswith("live"))
            o["other_used"] = len(ot) - o["other_live"]
            if ot and px:
                o["other_near_pct"] = f"{min(abs(int(r['px_e8']) - px) for r in ot) / px * 100:.4f}"
            t = by.get("tick", [None])[0]
            if t:
                o["tick_pct"] = kv(t["reason"]).get("tick_pct", "")
            w.writerow([o.get(f, "") for f in F])
