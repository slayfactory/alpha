#!/usr/bin/env python3
"""TK-956 mechanical test of the step-1 read chain on a synthetic pool (no real data, no outcome): model.py fit (forward rows → pipe.log) +
a fitm-style backward month → model.py merge → eps_t0.py → read_s1.py refit950 → read_s1.py read. Checks: merge and read reproduce the
logged AUCs, read reproduces fit.json years, refit950 reproduces auc_950, the clean mask equals a direct recomputation, the 2025 gap days
cut their late episodes. Planted: the w2 label depends on a non-rule feature (model > rule).

  python3 synth_s1.py <work dir>
"""
import contextlib
import io
import json
import os
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import model as M  # noqa: E402
from walls import FEATS, FI  # noqa: E402

WARM = 30 * 60_000


def build(wd):
    rng = np.random.default_rng(7)
    syms = ["AAAUSDT", "BBBUSDT", "CCCUSDT"]
    days = np.arange(M.dnum("2025-08-01"), M.dnum("2026-12-01"))
    F = 120
    Xs, labs, wts, ds, ss, taus, eps, E, meta = [], [], [], [], [], [], [], [], []
    for si, sym in enumerate(syms):
        for d in days:
            d0 = int(d) * 86_400_000
            ep = np.arange(F) // 4
            t0 = d0 + ep * 2_400_000  # an episode every 40 min from 00:00 UTC (30 episodes → 20 h)
            tau = t0 + 1000
            X = rng.normal(size=(F, len(FEATS))).astype(np.float32)
            X[:, FI["dist_ticks"]] = rng.integers(0, 6, F)
            X[:, FI["towL1_P"]] = rng.random(F)
            z = 1.5 * X[:, FI["ZL_norm"]] + 0.8 * X[:, FI["towL1_P"]] * (X[:, FI["dist_ticks"]] <= 2) - 1.0
            p = 1 / (1 + np.exp(-z))
            lab = np.stack([rng.random(F) < p, rng.random(F) < p * 0.5, rng.random(F) < p * 0.7], 1).astype(np.int8)
            lab[rng.random((F, 3)) < 0.05] = -1
            wt = np.where(lab.max(1) == 1, 1.0, float(M.NEG))
            Xs.append(X), labs.append(lab), wts.append(wt), ds.append(np.full(F, d, np.int32)), ss.append(np.full(F, si, np.int32))
            taus.append(tau), eps.append(ep)
            ds_ = str(np.datetime64(int(d), "D"))
            for e in np.unique(ep):
                E.append(dict(sym=sym, day=ds_, id=int(e), t0=int(d0 + e * 2_400_000)))
            gaps, unv = [], []
            if ds_ < "2026" and (int(d) + si) % 2 == 0:  # 2025: unrepaired gap at 06:00 → episodes from 06:30 are not clean
                gaps.append(d0 + 6 * 3_600_000), unv.append([d0 + 6 * 3_600_000, d0 + 6 * 3_600_000 + WARM])
            if (int(d) + si) % 7 == 0:  # a repaired gap (10 min) at 03:00 — does not cut
                gaps.append(d0 + 3 * 3_600_000), unv.append([d0 + 3 * 3_600_000, d0 + 3 * 3_600_000 + 600_000])
            meta.append(dict(sym=sym, day=ds_, status="ok", cov=dict(gaps=gaps, unv=unv)))
    os.makedirs(f"{wd}/model", exist_ok=True)
    np.savez(f"{wd}/model/pool.npz", X=np.concatenate(Xs), lab=np.concatenate(labs), wt=np.concatenate(wts), day=np.concatenate(ds),
             sym=np.concatenate(ss), tau=np.concatenate(taus), ep=np.concatenate(eps).astype(np.int64), syms=np.array(syms))
    with open(f"{wd}/episodes.jsonl", "w") as f:
        for e in E:
            f.write(json.dumps(e) + "\n")
    with open(f"{wd}/meta.jsonl", "w") as f:
        for m in meta:
            f.write(json.dumps(m) + "\n")


def main(wd):
    os.makedirs(wd, exist_ok=True)
    build(wd)
    md = f"{wd}/model"
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        M.fit(md, threads=1)
    ref = json.load(open(f"{md}/fit.json"))
    open(f"{wd}/pipe.log", "w").write(buf.getvalue())
    # backward months: 2026-10 / 11 as fitm writes them (same month_fit), forward rows of those months dropped from the log
    X, lab, wt, day, cols, cols950 = M.load_pool(md)
    os.makedirs(f"{md}/months", exist_ok=True)
    for mo in ("2026-11", "2026-10"):
        r, k = M.month_fit(md, X, lab, wt, day, cols, cols950, mo, 1)
        np.savez(f"{md}/months/{mo}.npz", s=k[0], sr=k[1], y=k[2], w=k[3], d=k[4])
        json.dump(r, open(f"{md}/months/{mo}.json", "w"), default=float)
    del X
    with open(f"{wd}/pipe.log", "w") as f:
        f.writelines(ln + "\n" for ln in buf.getvalue().splitlines() if not ('"month": "2026-1' in ln and ln.startswith('{"month"')))
    os.remove(f"{md}/fit.json")
    py = sys.executable
    run = lambda *a: subprocess.run([py, *a], check=True, capture_output=True, text=True).stdout  # noqa: E731
    run(f"{HERE}/model.py", "merge", md, f"{wd}/pipe.log")
    mg = json.load(open(f"{md}/fit.json"))
    assert mg["years"] == json.loads(json.dumps(ref["years"], default=float)), "merge years != fit years"
    print("merge == fit years: ok", mg["merge"]["source"])
    run(f"{HERE}/eps_t0.py", f"{wd}/episodes.jsonl", md, f"{wd}/eps_t0.npz")
    o = run(f"{HERE}/read_s1.py", "refit950", md, f"{wd}/s950", "1")
    print(o)
    assert all(float(ln.split("diff ")[1]) == 0 for ln in o.splitlines() if "diff" in ln), "refit950 != logged auc_950"
    os.makedirs(f"{wd}/s1", exist_ok=True)
    o = run(f"{HERE}/read_s1.py", "read", md, f"{wd}/eps_t0.npz", f"{wd}/meta.jsonl", f"{wd}/s1/read.json", f"{wd}/s950")
    print(o)
    R = np.load(f"{wd}/s1/s1rows.npz")
    # direct clean check: 2025 rows on gap days with t0 ≥ 06:30 must be unclean, everything else clean
    z = np.load(f"{md}/pool.npz")
    y = z["lab"][:, 0]
    idx = np.concatenate([np.flatnonzero((z["day"] >= M.dnum(mo + "-01")) & (z["day"] < M.dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str)))
                                         & (y >= 0)) for mo in M.TEST_MONTHS])  # read_s1 order: month by month, pool order inside
    t0 = z["tau"][idx]  # frame-level clean (τ = t0 + 1 s in the synthetic pool)
    gapday = (z["day"][idx] < M.dnum("2026-01-01")) & ((z["day"][idx] + z["sym"][idx]) % 2 == 0)
    exp = ~(gapday & (t0 - z["day"][idx].astype(np.int64) * 86_400_000 >= 6 * 3_600_000 + WARM))
    assert len(R["clean"]) == len(idx) and (R["clean"] == exp).all(), "clean mask != direct recomputation"
    print(f"clean mask ok: 2025 clean share {exp[z['day'][idx] < M.dnum('2026-01-01')].mean():.3f}, 2026 {exp[z['day'][idx] >= M.dnum('2026-01-01')].mean():.3f}")
    j = json.load(open(f"{wd}/s1/read.json"))
    print("verdict", j["verdict"])


if __name__ == "__main__":
    main(sys.argv[1])
