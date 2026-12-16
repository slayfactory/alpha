#!/usr/bin/env python3
"""TK-1117 part W: the numbers of the proof (`family_proof.sh`) from a family ledger alone: the p of a family of noise features, the planted signal, the calibration of the family null, byte stability.

  stats  --ledger F --family NAME [--noise-prefix noise_] [--planted planted]   the table of the proof as JSON + text
  same   --a F1 --b F2 --family NAME                                            the two ledgers hold the same runs: draws bit for bit, the report byte for byte (the `ts` and `tag` of a line are not compared)
"""
from __future__ import annotations

import argparse
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402


def ks_uniform(ps) -> tuple:
    """Kolmogorov distance of p values from the uniform law and its asymptotic p. The p of a null with D draws lives on the grid k/(D+1), so the distance has a floor of about 1/(D+1)."""
    x = np.sort(np.asarray(ps, dtype=np.float64))
    n = len(x)
    if n == 0:
        return float("nan"), float("nan")
    cdf_hi = np.arange(1, n + 1) / n
    cdf_lo = np.arange(0, n) / n
    d = float(max((cdf_hi - x).max(), (x - cdf_lo).max()))
    t = (math.sqrt(n) + 0.12 + 0.11 / math.sqrt(n)) * d
    p = 2 * sum((-1) ** (k - 1) * math.exp(-2 * k * k * t * t) for k in range(1, 101))
    return d, min(1.0, max(0.0, p))


def cmd_stats(a):
    recs = F.read_records(a.ledger, a.family)
    rep = F.family_null(recs, a.stat, matrix=True)
    out = {"family": a.family, "K": rep["K"], "K_sets": rep["K_sets"], "K_runs": rep["K_runs"], "K_in_max": rep.get("K_in_max"), "draws": rep["draws"], "seed": rep["seed"], "ok": rep["ok"], "why": rep["why"]}
    noise = [f for f in rep["features"] if f["col"].startswith(a.noise_prefix)]
    pl = [f for f in rep["features"] if f["col"] == a.planted]
    pf = [f["p_feature"] for f in noise if f["p_feature"] is not None]
    pg = [f["p_family"] for f in noise if f["p_family"] is not None]
    out["noise"] = {"features": len(noise), "judged": len(pf), "p_feature_hist5": np.histogram(pf, bins=5, range=(0, 1))[0].tolist() if pf else [], "p_feature_mean": float(np.mean(pf)) if pf else None,
                    "p_feature_le_0.05": int(sum(p <= 0.05 for p in pf)), "p_feature_ks_D_p": ks_uniform(pf), "p_family_min": min(pg) if pg else None, "p_family_median": float(np.median(pg)) if pg else None,
                    "p_family_le_0.05": int(sum(p <= 0.05 for p in pg))}
    if pl:
        out["planted"] = {k: pl[0][k] for k in ("col", "cells", "usable", "T", "p_feature", "p_family", "bonferroni")}
    if rep["ok"]:
        tm = rep["T_matrix"]
        out["calibration"] = {"leave_one_draw_out_share_min_p_family_le_0.05": F.fwer_leave_one_out(tm, 0.05), "draws_used": int(tm.shape[1]), "features": int(tm.shape[0]),
                              "max_null_median": float(np.median(rep["max_null"])), "max_null_p95": float(np.quantile(rep["max_null"], 0.95))}
    print(json.dumps(out, indent=1, ensure_ascii=False, default=float))
    print("\n".join(F.render(rep, [(f["mode"], f["set_key"], f["code"], f["col"]) for f in pl], a.family)) if pl else "")
    return 0


def strip(r):
    r = dict(r)
    for k in ("ts", "tag", "feature_file"):
        r.pop(k, None)
    return r


def cmd_same(a):
    ra = {r["run_key"]: strip(r) for r in F.read_records(a.a, a.family) if r.get("kind") == "run"}
    rb = {r["run_key"]: strip(r) for r in F.read_records(a.b, a.family) if r.get("kind") == "run"}
    both = sorted(set(ra) & set(rb))
    diff = [k for k in both if ra[k] != rb[k]]
    print(f"runs in A {len(ra)}, in B {len(rb)}, common {len(both)}, different {len(diff)} (draws, real scores, cells, keys bit for bit)")
    txt_a = "\n".join(F.render(F.family_null([ra[k] for k in both]), None, a.family))
    txt_b = "\n".join(F.render(F.family_null([rb[k] for k in both]), None, a.family))
    print(f"the family report of the common runs: {'byte-identical' if txt_a == txt_b else 'DIFFERENT'} ({len(txt_a)} bytes)")
    return 0 if not diff and txt_a == txt_b and both else 1


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sp = ap.add_subparsers(dest="cmd", required=True)
    s = sp.add_parser("stats")
    s.add_argument("--ledger", required=True)
    s.add_argument("--family", required=True)
    s.add_argument("--noise-prefix", default="noise_")
    s.add_argument("--planted", default="planted")
    s.add_argument("--stat", default="z")
    s.set_defaults(fn=cmd_stats)
    t = sp.add_parser("same")
    t.add_argument("--a", required=True)
    t.add_argument("--b", required=True)
    t.add_argument("--family", required=True)
    t.set_defaults(fn=cmd_same)
    a = ap.parse_args(argv)
    return a.fn(a)


if __name__ == "__main__":
    sys.exit(main())
