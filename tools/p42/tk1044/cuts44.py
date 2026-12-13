#!/usr/bin/env python3
"""TK-1044 gate G2 (label-blind): the rank cuts of every score from the pooled marginals of the 615 rows, and the realized size of every set. Imports csv / numpy / json only and never opens an outcome
(`rows.csv`, pct, class, exit): the cuts are a rule written before any join (protocol section 6, section 16 item 4).

  python cuts44.py <rows_in.csv> <scores_base.csv> <scores_tape.csv> <out cuts.json>     (prints the sha256 of the written file)
A 30 % set = the rows with a value at or beyond the k-th ranked value, k = round(0.3 n valid), ties at the cut value included (the realized n is printed).
Q = the mean of the pooled mid-ranks (ties averaged) of -NW, +LB, -BV over the rows with all three (higher = a tighter, longer, quieter base).
"""
import csv
import hashlib
import json
import sys

import numpy as np

Q30 = 0.30


def midrank(x):
    x = np.asarray(x, float)
    o = np.argsort(x, kind="mergesort")
    r = np.empty(len(x))
    xs, i, n = x[o], 0, len(x)
    while i < n:
        j = i
        while j + 1 < n and xs[j + 1] == xs[i]:
            j += 1
        r[o[i:j + 1]] = (i + j) / 2.0 + 1.0
        i = j + 1
    return r


def kth(v, frac=Q30):
    v = np.sort(np.asarray(v, float)[np.isfinite(v)])
    k = int(np.floor(frac * len(v) + 0.5))
    return dict(low=float(v[k - 1]), high=float(v[-k]), median=float(np.median(v)), n=int(len(v)), k=k)


def load(rows_in, sb, st):
    ri = {r["id"]: r for r in csv.DictReader(open(rows_in))}
    b = {r["id"]: r for r in csv.DictReader(open(sb))}
    t = {r["id"]: r for r in csv.DictReader(open(st))}
    ids = list(ri)
    f = lambda d, i, k: float(d[i][k]) if d[i][k] not in ("", "nan") else float("nan")
    S = dict(
        id=np.array(ids), mo=np.array([ri[i]["mo"] for i in ids]),
        NW=np.array([f(b, i, "nw") for i in ids]), LB=np.array([f(b, i, "lb") for i in ids]), BV=np.array([f(b, i, "bv") for i in ids]),
        BURST=np.array([f(t, i, "burst") for i in ids]), HANG=np.array([f(t, i, "hang") for i in ids]),
        AR10=np.abs(np.array([f(t, i, "ret10") for i in ids])), RNG24=np.array([f(ri, i, "rng24") for i in ids]))
    ok3 = np.isfinite(S["NW"]) & np.isfinite(S["LB"]) & np.isfinite(S["BV"])
    Q = np.full(len(ids), np.nan)
    Q[ok3] = (midrank(-S["NW"][ok3]) + midrank(S["LB"][ok3]) + midrank(-S["BV"][ok3])) / 3.0
    S["Q"] = Q
    return S


def sets(S, C):
    """the boolean mask of every protocol set from the cuts C (a NaN score is in no set)."""
    with np.errstate(invalid="ignore"):
        lo = lambda k: S[k] <= C[k]["low"]
        hi = lambda k: S[k] >= C[k]["high"]
        M = dict(A1=lo("Q"), A2=hi("Q"), A3=hi("NW"), A4=lo("NW"), A5=lo("LB"), A6=hi("LB"), A7=hi("BV"), A8=lo("BV"),
                 B1=lo("BURST"), B2=hi("BURST"), B3=hi("HANG"), B4=lo("HANG"))
        M["B5"], M["B6"] = M["B4"] & M["B2"], M["B3"] & M["B1"]
        M["A-T1"], M["A-T2"], M["B-T1"], M["B-T2"] = hi("RNG24"), lo("RNG24"), lo("AR10"), hi("AR10")
    return M


def main(rows_in, sb, st, out):
    S = load(rows_in, sb, st)
    C = {k: kth(S[k][np.isfinite(S[k])]) for k in ("NW", "LB", "BV", "Q", "BURST", "HANG", "AR10", "RNG24")}
    C["B2"] = dict(cut=C["BURST"]["high"], rule="BURST(t) >= cut (taker-sell prints, counts by print index)")
    C["B4"] = dict(cut=C["HANG"]["low"], rule="HANG(D) <= cut")
    M = sets(S, C)
    yr = np.array([m[:4] for m in S["mo"]])
    C["sets_n"] = {k: [int(v.sum()), int((v & (yr == "2025")).sum()), int((v & (yr == "2026")).sum())] for k, v in M.items()}
    C["no_value"] = {k: {y: int(((~np.isfinite(S[k])) & (yr == y)).sum()) for y in ("2025", "2026")} for k in ("NW", "LB", "BV", "Q", "BURST", "HANG", "AR10", "RNG24")}
    C["rows"] = {y: int((yr == y).sum()) for y in ("2025", "2026")}
    txt = json.dumps(C, indent=1, sort_keys=True)
    open(out, "w", newline="\n").write(txt + "\n")
    print(txt)
    print("sha256", hashlib.sha256(open(out, "rb").read()).hexdigest())


if __name__ == "__main__":
    main(*sys.argv[1:5])
