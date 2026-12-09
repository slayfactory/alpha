#!/usr/bin/env python3
"""TK-968 k > 1 sensitivity, evaluation only (deviation: the full re-fit without the k > 1 setups `tk968-qk` was stopped; the models fitted on all
setups are re-read on the k = 1 trades only). Q1c trade models at the signal (the skip scores, sets N / A, labels stop / loss) and the Q1d first fires
(stop / small coming): AUC and fire counts per year, all trades vs k = 1 only.

  python3 nok_eval.py <feature dir> <q1-fires.pkl> <out.md>
"""
import collections
import json
import pickle
import sys

import numpy as np


def auc(y, p):
    m = np.isfinite(p)
    y, p = y[m], p[m]
    n1, n0 = int(y.sum()), int((~y).sum())
    if not n1 or not n0:
        return float("nan")
    order = np.argsort(p, kind="mergesort")
    r = np.empty(len(p))
    ps = p[order]
    i = 0
    while i < len(ps):
        j = i
        while j + 1 < len(ps) and ps[j + 1] == ps[i]:
            j += 1
        r[order[i:j + 1]] = (i + j) / 2 + 1
        i = j + 1
    return float((r[y].sum() - n1 * (n1 + 1) / 2) / (n1 * n0))


def main(d, q1p, outp):
    info = {(r["sym"], int(r["t"])): r for r in map(json.loads, open(f"{d}/info.jsonl")) if "err" not in r}
    q1 = pickle.load(open(q1p, "rb"))
    keys = [tuple(k) for k in q1["keys"]]
    out = np.array([info[k]["out"] for k in keys])
    yr = np.array([info[k]["day"][:4] for k in keys])
    k1 = np.array([int(info[k].get("k") or 1) == 1 for k in keys])
    W = ["# TK-968 — k > 1 sensitivity, evaluation only (models fitted on all setups, read on k = 1 trades)\n",
         f"Trades {len(keys)}, k > 1: " + " · ".join(f"{y} {int((~k1 & (yr == y)).sum())} (stops {int((~k1 & (yr == y) & (out == 'stop')).sum())})" for y in ("2025", "2026")) + "\n",
         "| skip model (signal) | AUC 2025 all / k = 1 | AUC 2026 all / k = 1 |\n|---|---|---|"]
    for (lab, st), r in q1["skip"].items():
        y = out == "stop" if lab == "stop" else out != "win"
        c = []
        for yy in ("2025", "2026"):
            m = yr == yy
            c.append(f"{auc(y[m], r['p'][m]):.3f} / {auc(y[m & k1], r['p'][m & k1]):.3f}")
        W.append(f"| P({lab}) · {st} | {c[0]} | {c[1]} |")
    W.append("\n| first fires (q 5 %) | 2025 stops / small / wins with a fire: all → k = 1 | 2026 |\n|---|---|---|")
    for lab in ("stop", "small"):
        for rng in ("W", "WW"):
            for st in ("N", "A"):
                c = []
                for yy in ("2025", "2026"):
                    f = q1["stopfires"][(lab, rng, st, 5, yy)]
                    a = collections.Counter(out[i] for i in f)
                    b = collections.Counter(out[i] for i in f if k1[i])
                    c.append(f"{a['stop']} / {a['loss']} / {a['win']} → {b['stop']} / {b['loss']} / {b['win']}")
                W.append(f"| {lab} coming · {rng} · {st} | {c[0]} | {c[1]} |")
    open(outp, "w").write("\n".join(W) + "\n")
    print("\n".join(W))


if __name__ == "__main__":
    main(*sys.argv[1:4])
