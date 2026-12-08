"""TK-965 amendment 10 §3 gate of the market layer (market labels only, before any RL v2 run).
Per model: next-interval pinball real / placebo (pooled over the decisions the model predicted whose label closed, every decision
scored with the fit that predicted it = the fit of its next interval) and the coverage of the real model (share of labels <= the
prediction). GATE PASS = median over the 19 of the ratio < 1 AND >= 15 of the 19 with |coverage - q| <= 0.05. R_60m q0.5 is
listed but is not part of the gate.
Usage: python tk965_mgate.py <pred dir> [--data <dir with decisions.bin, mlabels.bin>] [--base <pred dir of the v1 fit>]"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402
import tk965_mfit as M  # noqa: E402


def pinball(y, p, q):
    d = y - p
    return float(np.mean(np.maximum(q * d, (q - 1) * d)))


def rows(d, data, sfx=""):
    t, et, sg, X = F.read_dec(data)
    n, close, val, flags = M.read_mlab(data)
    side = json.load(open(os.path.join(d, f"mpreds{sfx}.json")))
    nc = side["n_models"]
    P = np.fromfile(os.path.join(d, f"mpreds{sfx}.bin"), "<f4").reshape(n, nc)
    Q = np.fromfile(os.path.join(d, f"mpreds{sfx}_placebo.bin"), "<f4").reshape(n, nc)
    out = []
    for j, (nm, lb, q) in enumerate(zip(side["names"], side["labels"], side["q"])):
        y = val[M.ML_NAMES.index(lb)].astype(np.float64)
        m = np.isfinite(P[:, j]) & np.isfinite(y) & np.isfinite(Q[:, j])
        out.append(dict(name=nm, q=q, n=int(m.sum()), ratio=pinball(y[m], P[m, j], q) / pinball(y[m], Q[m, j], q),
                        cov=float((y[m] <= P[m, j]).mean()), cov_pl=float((y[m] <= Q[m, j]).mean())))
    return out


def main():
    d = sys.argv[1]
    data = sys.argv[sys.argv.index("--data") + 1] if "--data" in sys.argv else d
    base = sys.argv[sys.argv.index("--base") + 1] if "--base" in sys.argv else None
    r = rows(d, data)
    b = {x["name"]: x for x in rows(base, data)} if base else {}
    hdr = "| model | q | n | pinball real / placebo | ratio < 1 | coverage | |cov − q| <= 0.05 | placebo coverage |" + (" v1 ratio | v1 coverage |" if base else "")
    print(hdr)
    print("|" + "---|" * (hdr.count("|") - 1))
    for x in r:
        v1 = f" {b[x['name']]['ratio']:.3f} | {b[x['name']]['cov']:.3f} |" if base else ""
        print(f"| {x['name']} | {x['q']} | {x['n']} | {x['ratio']:.3f} | {'yes' if x['ratio'] < 1 else 'no'} | {x['cov']:.3f} | "
              f"{'PASS' if abs(x['cov'] - x['q']) <= 0.05 else 'FAIL'} | {x['cov_pl']:.3f} |{v1}")
    if os.path.exists(os.path.join(d, "mpreds_r60.bin")):
        for x in rows(d, data, "_r60"):
            v1 = ""
            print(f"| {x['name']} (not in the gate) | {x['q']} | {x['n']} | {x['ratio']:.3f} | {'yes' if x['ratio'] < 1 else 'no'} | {x['cov']:.3f} | "
                  f"{'PASS' if abs(x['cov'] - x['q']) <= 0.05 else 'FAIL'} | {x['cov_pl']:.3f} |{v1}")
    med = float(np.median([x["ratio"] for x in r]))
    ncov = sum(abs(x["cov"] - x["q"]) <= 0.05 for x in r)
    nr = sum(x["ratio"] < 1 for x in r)
    g1, g2 = med < 1.0, ncov >= 15
    print(f"\nGATE: median ratio over the {len(r)} = {med:.3f} ({'< 1 PASS' if g1 else '>= 1 FAIL'}); ratio < 1 in {nr} of {len(r)}; "
          f"coverage within 0.05 of q in {ncov} of {len(r)} ({'>= 15 PASS' if g2 else '< 15 FAIL'}) -> **{'PASS' if g1 and g2 else 'FAIL'}**")
    if base:
        mb = float(np.median([x["ratio"] for x in b.values() if x["name"] in {y["name"] for y in r}]))
        print(f"v1 for comparison: median ratio {mb:.3f}, ratio < 1 in {sum(x['ratio'] < 1 for x in b.values() if x['name'] in {y['name'] for y in r})}, "
              f"coverage within 0.05 in {sum(abs(x['cov'] - x['q']) <= 0.05 for x in b.values() if x['name'] in {y['name'] for y in r})}.")


if __name__ == "__main__":
    sys.exit(main())
