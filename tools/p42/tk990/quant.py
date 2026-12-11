#!/usr/bin/env python3
"""TK-990 pooled quantiles (prereg § 2 / § 10 items 2, 8): MFE_b60 (bps, NATR) and the continuation MFE_k (bps) over P_L ∪ P_O, block T, confirmed breaks.
Quantiles only; prints the thresholds the rule gives (T_bps = P90 rounded to 10 bps; NATR threshold = integer nearest P90; fat_K = P90 of MFE_k rounded to 10 bps).
  python3 quant.py <out dir>"""
import glob
import json
import sys

import numpy as np

Q = (10, 25, 50, 75, 90, 95, 99)


def qs(x):
    x = np.asarray(x, float)
    return dict(n=len(x), **{f"p{q}": round(float(np.percentile(x, q)), 2) for q in Q}, max=round(float(x.max()), 2))


def main(d):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    T = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut") and r.get("tc") is not None and r.get("mfe_b")]
    out = {"pool_n": len(T), "P_L": sum(1 for r in T if not r["po"]), "P_O": sum(1 for r in T if r["po"])}
    out["mfe_b60_bps"] = qs([r["mfe_b"]["60"] for r in T])
    out["mfe_b60_natr"] = qs([r["mfe_b_natr"]["60"] for r in T])
    K = [r["k"]["k_mfe"] for r in T if r.get("k")]
    out["mfe_k_bps"] = qs(K)
    p90 = out["mfe_b60_bps"]["p90"]
    out["T_bps"] = int(round(p90 / 10.0) * 10)
    out["T_natr"] = int(round(out["mfe_b60_natr"]["p90"]))
    out["fat_K_bps"] = int(round(out["mfe_k_bps"]["p90"] / 10.0) * 10)
    out["n_fat_bps"] = sum(1 for r in T if r["mfe_b"]["60"] >= out["T_bps"])
    out["n_fat_natr"] = sum(1 for r in T if r["mfe_b_natr"]["60"] >= out["T_natr"])
    out["n_fat_K"] = sum(1 for r in T if r.get("k") and r["k"]["k_mfe"] >= out["fat_K_bps"])
    json.dump(out, open(f"{d}/quantiles.json", "w"), indent=1)
    for k, v in out.items():
        print(k, json.dumps(v, separators=(",", ":")))


if __name__ == "__main__":
    main(sys.argv[1])
