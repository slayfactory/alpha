#!/usr/bin/env python3
"""TK-956 step-2 reading condition (PS-1288 item 6, critic review 11): the step-1 score at the setup signal (sigscores.csv s_wf, s_rule)
p10 / p50 / p90 per year next to the step-1 test-month scores of frames 17–30 bps from the wall (Fable U9) (s1rows.npz of read_s1.py, frame weights;
w2 population; also the clean subset). No outcome.

  python3 sigcond.py <s1rows.npz> <sigscores.csv> <out.json>
"""
import csv
import json
import sys

import numpy as np

sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from model import TEST_MONTHS  # noqa: E402


def wq(x, w, qs):
    o = np.argsort(x)
    c = np.cumsum(w[o])
    return [float(x[o][min(np.searchsorted(c, q * c[-1]), len(x) - 1)]) for q in qs]


def main(rows, sig, outp):
    R = np.load(rows)
    yr = np.array([TEST_MONTHS[i][:4] for i in range(len(TEST_MONTHS))])[R["mi"]]
    band = (R["dist_bps"] >= 17) & (R["dist_bps"] <= 30)  # U9: signals p10 17, p50 28 bps
    S = [r for r in csv.DictReader(open(sig)) if r["s_wf"] not in ("", "nan")]
    out = {}
    print("| year | set | n | s_wf p10 / p50 / p90 | s_rule p10 / p50 / p90 |")
    print("|---|---|---|---|---|")
    for y in ("2025", "2026"):
        o = {}
        for nm, m in (("step-1 frames 17–30 bps", band & (yr == y)), ("… clean", band & (yr == y) & R["clean"])):
            o[nm] = dict(n=int(m.sum()), s=wq(R["s"][m], R["w"][m], (0.1, 0.5, 0.9)) if m.any() else None,
                         sr=wq(R["sr"][m], R["w"][m], (0.1, 0.5, 0.9)) if m.any() else None)
        ss = np.array([float(r["s_wf"]) for r in S if r["month"][:4] == y])
        sr = np.array([float(r["s_rule"]) for r in S if r["month"][:4] == y])
        o["signal"] = dict(n=len(ss), s=[float(v) for v in np.percentile(ss, [10, 50, 90])] if len(ss) else None,
                           sr=[float(v) for v in np.percentile(sr, [10, 50, 90])] if len(sr) else None,
                           ties_s=int(len(ss) - len(np.unique(ss))), ties_sr=int(len(sr) - len(np.unique(sr))))
        out[y] = o
        for nm, v in o.items():
            f = lambda a: "—" if a is None else " / ".join(f"{x:.4f}" for x in a)  # noqa: E731
            print(f"| {y} | {nm} | {v['n']:,} | {f(v['s'])} | {f(v['sr'])} |")
    json.dump(out, open(outp, "w"), indent=1)


if __name__ == "__main__":
    main(*sys.argv[1:4])
