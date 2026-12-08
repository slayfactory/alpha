#!/usr/bin/env python3
"""TK-964: one per-trade table of K0 (c0) and K5N (c5n), 2025 + 2026 (TK-960 reference lists), every setup property known at the signal / entry.
  python3 feat.py <out csv>     (srv; ../tk960/lib.py + cmp.py on the path via TK960 env, default /data/tk960/code)
Joins (1 : 1 by sym + entry ms): TK-906 /data/tk906/trades.csv (nc24, n60, qv24, natr30, coin240, m3, btc24, dist_bps, lot2, hold_min),
TK-946 /data/tk946/out/tables-trades.csv (oidn, oiup, p5, mfund, oi7, cfund, fneg), short-setup.csv of the reference run (signal distance, setup age,
members, cascade width, consolidation, nearest close gap). stall = the base trade has no pair in the e 0,25 cell (TK-960 b1 e25 / b3 k5n_e25; pair = window, coin, level, n-th).
Money engine net × 5, p = 3. stop = engine stop; small = non-stop ≤ 0 $; win > 0 $."""
import collections, csv, os, sys
sys.path.insert(0, os.environ.get("TK960", "/data/tk960/code"))
import lib as L
C = L.C
OUT = sys.argv[1]
BASES = (("K0", "c0", "/data/tk960/b1", "e25"), ("K5N", "c5n", "/data/tk960/b3", "k5n_e25"))


def ref_path(w, cell):
    p = f"/data/tk947/run/hist/{w}/{cell}"
    return p if os.path.exists(f"{p}/short-trades.csv") else f"{C.OLD[w]}/{cell}"


def setup_feats(w, cell):
    out = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{ref_path(w, cell)}/short-setup.csv")):
        k = (r["sym"], int(r["level"]), int(r["sig_ms"]))
        d = out[k]
        kv = {}
        for part in r["reason"].replace(";", " ").split():
            if "=" in part:
                a, b = part.split("=", 1)
                kv[a] = b
        if r["role"] == "level":
            d["lvl_px"] = int(r["px_e8"])
        elif r["role"] == "zone_entry":
            d["dmax"] = float(kv.get("dmax_e8", "nan"))
            d["sdist"] = float(kv.get("dist_e8", "nan"))
        elif r["role"] == "age":
            d["setup_age"] = float(kv.get("setup_age_min", "nan"))
            d["members"] = float(kv.get("members", "nan"))
            d["casc_w"] = float(kv.get("cascade_width_pct", "nan"))
            d["min_from_set"] = float(kv.get("min_from_set", "nan"))
        elif r["role"] == "consol":
            d["consol"] = float(kv.get("share_pct", "nan"))
            d["close_gap"] = float(kv.get("nearest_close_gap_pct", "nan"))
        elif r["role"] == "main_pierce":
            d["pierce_min"] = float(kv.get("pierce_minutes", "nan"))
        elif r["role"] == "tick":
            d["tick_pct"] = float(kv.get("tick_pct", "nan"))
    return out


def keyed(rows):
    out, seen = {}, collections.Counter()
    for r in rows:
        k0 = (r["w"], r["sym"], r["level"])
        out[k0 + (seen[k0],)] = r
        seen[k0] += 1
    return out


j906 = {}
for r in csv.DictReader(open("/data/tk906/trades.csv")):
    j906[(r["cell"], r["sym"], int(r["ent"]))] = r
j946 = {}
for r in csv.DictReader(open("/data/tk946/out/tables-trades.csv")):
    j946[(r["base"], r["sym"], int(r["ent"]))] = r

F906 = ["nc24", "n60", "qv24", "natr30", "coin240", "m3", "btc24", "dist_bps", "lot2", "hold_min"]
F946 = ["oidn", "oiup", "p5", "mfund", "oi7", "cfund", "fneg"]
FS = ["sdist_bps", "sdist_rel", "setup_age", "members", "casc_w", "min_from_set", "consol", "close_gap", "pierce_min", "tick_pct"]
FL = ["A1", "G3", "btc7", "btc30", "btcma", "br7", "med7", "med30", "hour", "c7"]
COLS = ["base", "y", "w", "sym", "level", "sig", "ent", "ext", "day", "kind", "takes", "pnl", "cl", "stall"] + FL + F906 + F946 + FS
miss = collections.Counter()
with open(OUT, "w", newline="") as fh:
    wr = csv.writer(fh)
    wr.writerow(COLS)
    for base, cell, broot, ecell in BASES:
        rows = L.enrich(L.load_cell(None, cell))
        e25 = keyed(L.load_cell(broot, ecell))
        kb = keyed(rows)
        stall = {id(r): (k not in e25) for k, r in kb.items()}
        sf = {}
        for w, t0, lo, hi in C.W25 + C.W26:
            b = C.ms(t0)
            for k, d in setup_feats(w, cell).items():
                sf[(w, k[0], k[1], b + k[2])] = d
        for r in rows:
            a = j906.get((cell, r["sym"], r["ent"]))
            m = j946.get((base, r["sym"], r["ent"]))
            s = sf.get((r["w"], r["sym"], r["level"], r["sig"]), {})
            miss["906"] += a is None
            miss["946"] += m is None
            miss["setup"] += not s
            lp = s.get("lvl_px")
            sd = s.get("sdist", float("nan"))
            s2 = dict(s, sdist_bps=1e4 * sd / lp if lp else float("nan"), sdist_rel=sd / s["dmax"] if s.get("dmax") else float("nan"))
            wr.writerow([base, r["y"], r["w"], r["sym"], r["level"], r["sig"], r["ent"], r["ext"], r["day"], r["kind"], r["takes"], f"{r['pnl']:.5f}", r["cl"],
                         int(stall[id(r)])] + [r[c] for c in FL] + [(a or {}).get(c, "") for c in F906] + [(m or {}).get(c, "") for c in F946]
                        + [s2.get(c, "") for c in FS])
print("written", OUT, dict(miss))
