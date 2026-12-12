#!/usr/bin/env python3
"""TK-1028: RULEBOOK §5 «sum without the top 3 / best month / best coin» for reference cells of the V0 per-trade set (615 base trades, per year).

  srv: PYTHONPATH=/data/tk1028/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python fp_top3.py <pass dir>
"""
import sys

import numpy as np

import fp_kernel as K
import fp_report as P

CELLS = [(2.5, 0.5), (6, 1), (6, 2), (6, 4), (6, 10), (8, 10), (4, 10), (12, 4), (12, 12), (6, None)]   # (S %, T %), None = no take


def idx(arr, v):
    return None if v is None else int(np.argmin(np.abs(np.array(arr) - v * 100)))


def main(out):
    B, Bm = P.load(out, "base")
    syms = np.array([m["sym"] for m in Bm])
    mo = np.array([m["mo"] for m in Bm])
    for per in ("2025", "2026"):
        print(per)
        for S, T in CELLS:
            r = K.eval_cell(B, idx(K.T_BP, T), idx(K.S_BP, S), 2, "strict", 0, K.MAKER, K.TAKER)
            nt = (r["net"] + r["fund"]) * 100.0
            m = B["fc"] & r["ok"] & (B["per"] == per)
            x = nt[m]
            o = np.sort(x)[::-1]
            e_all = x.mean()
            e3 = o[3:].mean()
            ms = {k: x[mo[m] == k].sum() for k in set(mo[m])}
            bm = max(ms, key=ms.get)
            e_nbm = x[mo[m] != bm].mean()
            cs = {k: x[syms[m] == k].sum() for k in set(syms[m])}
            bc = max(cs, key=cs.get)
            e_nbc = x[syms[m] != bc].mean()
            print(f"S {S} T {T}: n {len(x)} E {e_all:+.2f} | without top 3 (n {len(x) - 3}) E {e3:+.2f} | without best month {bm} (n {int((mo[m] != bm).sum())}) E {e_nbm:+.2f} | without best coin {bc} (n {int((syms[m] != bc).sum())}) E {e_nbc:+.2f} | top 3 sum {o[:3].sum():+.1f} % of Σ {x.sum():+.1f} %")


if __name__ == "__main__":
    main(sys.argv[1])
