#!/usr/bin/env python3
"""TK-954: why the park LOWERS the eat hit rate — train vs test AUC per month (a·w2), feature sets tk950 / park / parknoliq, same rows, same params.
Overfit = the train AUC rises with the park while the test AUC falls; the positives per month bound how many splits the data can support.

  python3 overfit.py <f3 prefix> <join.csv> <park prefix> <out.md> [jobs]
"""
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, "/data/tk954/code")
import models as T  # noqa: E402

M3, G, H = T.M3, T.G, T.H


def one(arg):
    fs, m = arg
    X = H["X"][fs]
    y, use = M3.label("a", "w2")
    lim = M3.month_start(m) - T.DAY
    S, dec = G["S"], G["dec"]
    sel = np.array([si for si, s in enumerate(S) if s["mo"] == m])
    test = np.where(np.isin(dec, sel) & use & G["hasP"] & G["causal"] & (y >= 0))[0]
    tr = (G["wday"] < lim) & use & (y >= 0) & ~G["drop"]
    idx = np.where(tr)[0]
    idx = idx[(y[idx] == 1) | (idx % 4 == 0)]
    if y[idx].sum() < 20 or not len(test):
        return None
    b = T.fit(X[idx], y[idx])
    return fs, m, int(y[idx].sum()), len(idx), T.auc(y[idx] == 1, b.predict(X[idx])), T.auc(y[test] == 1, b.predict(X[test])), int((y[test] == 1).sum())


def main(prefix, join, park, out, jobs=6):
    import os
    os.environ["TK954_PARTS"] = ""
    T.main(prefix, join, park, "/tmp/tk954-overfit", jobs)  # loads G / H only (no parts)
    months = sorted({s["mo"] for s in G["S"]})
    args = [(fs, m) for fs in ("tk950", "park", "parknoliq") for m in months]
    with Pool(jobs) as p:
        R = [r for r in p.map(one, args, chunksize=1) if r]
    with open(out, "w") as fo:
        fo.write("a·w2, per month: positives in training, train AUC, test AUC (causal test frames)\n\n| set | month | train pos | train rows | train AUC | test AUC | test pos |\n|---|---|---|---|---|---|---|\n")
        for r in R:
            fo.write(f"| {r[0]} | {r[1]} | {r[2]} | {r[3]} | {r[4]:.3f} | {r[5]:.3f} | {r[6]} |\n")
        fo.write("\n| set | year | months | mean train AUC | mean test AUC | gap |\n|---|---|---|---|---|---|\n")
        for fs in ("tk950", "park", "parknoliq"):
            for yr in ("2025", "2026"):
                rr = [r for r in R if r[0] == fs and r[1].startswith(yr) and np.isfinite(r[5])]
                a, b = np.mean([r[4] for r in rr]), np.mean([r[5] for r in rr])
                fo.write(f"| {fs} | {yr} | {len(rr)} | {a:.3f} | {b:.3f} | {a - b:+.3f} |\n")
    print(open(out).read().split("| set | year")[1])


if __name__ == "__main__":
    main(*sys.argv[1:5], int(sys.argv[5]) if len(sys.argv) > 5 else 6)
