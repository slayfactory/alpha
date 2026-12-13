#!/usr/bin/env python3
"""TK-1052 gates G1b / G2 (R1): (a) NB(60, q30) = 1 - `fire` of TK-1044 `bt_rows.csv` on every one of the 615 base rows; (b) a brute-force re-computation (plain loops, no `bt_first`) of t*_q20 / q30 / q40 and t*post_q30
on 40 random rows against `flags52.csv`; (c) the sha256 of the written row files. Prints PASS / FAIL lines and exits 1 on any failure.
  srv: PYTHONPATH=... python g1b52.py <r1 dir> <cuts52.json> <bt_rows.csv>
"""
import csv
import hashlib
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_tape as PT  # noqa: E402
import rows52 as R52  # noqa: E402


def brute_first(ts, D, cut, lo, hi):
    """the first sell print t in (lo, hi] with BURST(t) >= cut, by plain counting back from each print (prints with index <= the print only)."""
    for j in range(len(ts)):
        t = int(ts[j])
        if not (lo < t <= hi):
            continue
        n10 = n60 = 0
        k = j
        while k >= 0 and ts[k] > t - 70_000:
            if ts[k] > t - 10_000:
                n10 += 1
            else:
                n60 += 1
            k -= 1
        if (n10 / 10.0 + PT.EPS) / (n60 / 60.0 + PT.EPS) >= cut:
            return t
    return None


def main(r1, cuts_path, bt_path):
    cuts = json.load(open(cuts_path))
    F = {r["id"]: r for r in csv.DictReader(open(f"{r1}/flags52.csv"))}
    bad = 0
    bt = {r["id"]: r for r in csv.DictReader(open(bt_path))}
    n = 0
    for i, b in bt.items():
        n += 1
        if int(F[i]["nb_q30_n60"]) != 1 - int(b["fire"]):
            bad += 1
            print("G1b mismatch", i, F[i]["nb_q30_n60"], b["fire"])
    print(f"G1b: NB(60, q30) = 1 - fire on {n - bad} of {n} rows ->", "PASS" if bad == 0 else "FAIL")
    P = R52.load_prints(f"{r1}/prints.npz")
    ids = sorted(P)
    rng = np.random.default_rng(1052)
    pick = [ids[k] for k in rng.choice(len(ids), 40, replace=False)]
    bad2 = 0
    for i in pick:
        t, p, b = P[i]
        ts = t[~b]
        D = int(F[i]["sig"])
        for q in (20, 30, 40):
            e = brute_first(ts, D, cuts[f"q{q}"]["cut"], D, D + 120_000)
            got = F[i][f"t_q{q}"]
            if (str(e) if e is not None else "") != got:
                bad2 += 1
                print("brute mismatch", i, q, e, got)
        e = brute_first(ts, D, cuts["q30"]["cut"], D + 10_000, D + 120_000)
        if (str(e) if e is not None else "") != F[i]["tpost_q30"]:
            bad2 += 1
            print("brute mismatch post", i, e, F[i]["tpost_q30"])
    print(f"G1 brute force: 40 random rows x 4 first-burst times, {bad2} mismatches ->", "PASS" if bad2 == 0 else "FAIL")
    for fn in ("xe52.csv", "flags52.csv", "cells_a.txt", "cells_b.txt"):
        print("G2 sha256", fn, hashlib.sha256(open(f"{r1}/{fn}", "rb").read()).hexdigest())
    sys.exit(1 if bad or bad2 else 0)


if __name__ == "__main__":
    main(*sys.argv[1:4])
