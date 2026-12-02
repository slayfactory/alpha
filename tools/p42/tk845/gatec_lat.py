#!/usr/bin/env python3
"""TK-845 N11: wall time of the five Rust feature builders for ONE signal, cold process, idle machine, sequential. Two routes:
  zip   = two-day root, own-coin zips only (as gate c variant B);  store = production-like (--store of the proven tick store, m02 tree, real cache).
Floor = `alpha-feat --help` (process start only). 20 rows of picks.csv.   python3 gatec_lat.py <root> [n_rows]  -> gatec/lat.json"""
import json, os, subprocess, sys, time
import numpy as np
ROOT = sys.argv[1]; N = int(sys.argv[2]) if len(sys.argv) > 2 else 20
sys.argv = ["gatec_run", ROOT, str(N), "1"]
sys.path.insert(0, f"{ROOT}/code")
import gatec_run as g

STORE = "/data/p42-tk599/tick-store"; W = "/data/p42-tk621/m02"
lat = {"zip": {}, "store": {}, "floor_help": []}
for _ in range(10):
    t = time.time(); subprocess.run([g.BIN, "--help"], capture_output=True); lat["floor_help"].append((time.time() - t) * 1000)
for r in g.PICKS.itertuples():
    rid, sym, sig = int(r.row_id), r.sym, int(r.sig_ms)
    o = g.chain(rid, "L", sym, sig, g.T0MS + sig, sig // 60000, False)
    for k, (t, rc, er, df) in o.items():
        lat["zip"].setdefault(k, []).append(t * 1000)
    w = f"{g.G}/work/{rid}/L"
    base = ["--base-date", "2026-01-12", "--trades", f"{W}/aggtrades", "--store", STORE, "--threads", "1"]
    steps = [("f12", [g.BIN, "f12", "--sigsx", "sigsx.csv", "--side", "short", "--out", "s_f12.csv", "--cache", f"{W}/cache", "--days", "80", "--tf-min", "30"] + base),
             ("all", [g.BIN, "all", "--eps", "eps-flow.csv", "--out", "s_all.csv"] + base),
             ("tcount", [g.BIN, "tcount", "--eps", "eps-ts.csv", "--out", "s_tcount.csv"] + base),
             ("tsize", [g.BIN, "tsize", "--eps", "eps-ts.csv", "--out", "s_tsize.csv"] + base),
             ("tox", [g.BIN, "tox", "--eps", "eps-tox.csv", "--out", "s_tox.csv"] + base)]
    for k, cmd in steps:
        t, rc, er = g.run(cmd, w)
        lat["store"].setdefault(k, []).append(t * 1000)
        if rc != 0:
            lat.setdefault("errors", []).append(f"{rid} {k} {er}")
    import shutil
    shutil.rmtree(f"{g.G}/work/{rid}", ignore_errors=True)
out = {"n_rows": N, "floor_help_ms_p50": float(np.median(lat["floor_help"]))}
for route in ("zip", "store"):
    out[route] = {k: {"p50": float(np.percentile(v, 50)), "p90": float(np.percentile(v, 90)), "max": float(max(v))} for k, v in lat[route].items()}
    out[route]["sum_of_p50"] = float(sum(np.percentile(v, 50) for v in lat[route].values()))
    out[route]["sum_of_p90"] = float(sum(np.percentile(v, 90) for v in lat[route].values()))
out["errors"] = lat.get("errors", [])[:5]
json.dump(out, open(f"{g.G}/lat.json", "w"), indent=1)
print(json.dumps(out, indent=1))
