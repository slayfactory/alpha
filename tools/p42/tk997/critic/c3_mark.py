#!/usr/bin/env python3
"""TK-997 critic: count 3 (far take only on «busy coin» setups) with the cut taken inside each year (median, terciles, quartiles of nc24) instead of the pooled median. Stored rows only.

  python3 c3_mark.py /data/tk985/out/p3 /data/tk990/out        (srv, system python3)

Question: does the sign flip of the mark by year (executor: marked -0,27 / +0,71) come from the pooled cut? Delta = far take - base, pp a month, first-come rows, money = pnl / 25.
"""
import csv
import json
import sys
from collections import defaultdict

import numpy as np

CELLS = {"K0N": ("x_e25_cn", "cn_s2p5_m2"), "K5N": ("k5n_e25", "k5_s2p5_m2")}
DAYS = {"2025": 153.0, "2026": 317.0}


def main(rows_dir, k_dir):
    P = [json.loads(ln) for f in ("paths-0.jsonl", "paths-1.jsonl") for ln in open(f"{k_dir}/{f}")]
    bys = defaultdict(list)
    for r in P:
        bys[r["sym"]].append(r)

    def nc(sym, ent):
        best, bd = None, 61000
        for r in bys.get(sym, []):
            d = abs(r["te"] - ent)
            if d < bd:
                best, bd = r, d
        if best is None or best["block"] != "T" or best.get("e_nc24") is None:
            return None
        return best["e_nc24"]

    for line, (bc, fc) in CELLS.items():
        rows = {}
        for tag, c in (("base", bc), ("far", fc)):
            rows[tag] = [dict(sym=r["sym"], ent=int(r["ent"]), y="2025" if r["day"] < "2026" else "2026", pnl=float(r["pnl"]))
                         for r in csv.DictReader(open(f"{rows_dir}/rows-{c}.csv", encoding="utf-8")) if r["fc"] == "1"]
            for r in rows[tag]:
                r["nc"] = nc(r["sym"], r["ent"])
        for y in ("2025", "2026"):
            mo = DAYS[y] / 30.44
            b = [r for r in rows["base"] if r["y"] == y and r["nc"] is not None]
            f = [r for r in rows["far"] if r["y"] == y and r["nc"] is not None]
            ncs = np.array([r["nc"] for r in b])
            for nm, qs in (("median of the year", [0.5]), ("terciles", [1 / 3, 2 / 3]), ("quartiles", [0.25, 0.5, 0.75])):
                cuts = [-1] + list(np.quantile(ncs, qs)) + [1e18]
                res = []
                for a, c_ in zip(cuts[:-1], cuts[1:]):
                    sb = [r for r in b if a < r["nc"] <= c_]
                    sf = [r for r in f if a < r["nc"] <= c_]
                    res.append((len(sb), round((sum(r["pnl"] for r in sf) - sum(r["pnl"] for r in sb)) / 25 / mo, 2)))
                print(line, y, nm, "quiet -> busy (n, delta pp a month):", res)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
