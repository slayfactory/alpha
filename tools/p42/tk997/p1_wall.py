#!/usr/bin/env python3
"""TK-997 count 1 (PS-1365 § 1): wall − no-wall for the three book entries (M / L / I), plain exits P, θ = 1 %, pricing a, on the STORED TK-988 records. No re-run.

  python3 p1_wall.py /data/tk988/out2 /data/tk997/p1.json        (srv; needs tools/p42/tk988/read.py on the path: TK988_CODE)

D = Σ_cells w · (wall mean − base mean) / Σ w over (coin × band) cells, bps net, as `read.wall_minus_base`. Populations: filled (the recorded rows) and full (every placed moment, an unfilled order = 0 bps);
scopes: gap-clean and full. Interval: bootstrap by CALENDAR DAY (all coins of a day drawn together; the by-coin-day block beside). By year 2025 / 2026. Needed trades for THIS difference: n_wall × (2,8·SE/D)².
"""
import json
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.environ.get("TK988_CODE", "/data/tk997/code"))
import read as RD  # noqa: E402

KINDS = ("M", "L", "I")
REC = {"M": 41.7, "L": 52.9, "I": 31.9}      # the recorded wall − base, gap-clean θ = 1 %, filled (findings TK-988)
B_DRAWS, SEED = 2000, 5


def placed_rows(R, kind, clean, base):
    """every placed moment of the row (th1 flag, tag a); unfilled / holes = 0 bps (population b)."""
    S = R[(R.kind == kind) & (R.tag == "a") & (R.base == base) & R["th1"]]
    if clean:
        S = S[S.clean]
    S = S.copy()
    S["netP"] = np.where((S.status == "ok") & S["netP"].notna(), S["netP"], 0.0)
    return S


def prep(Tw, B):
    """group codes for the weighted difference: cell = (sym, band)."""
    W = Tw[["sym", "band", "day", "netP"]].copy()
    Bb = B[["sym", "band", "day", "netP"]].copy()
    cells = {c: i for i, c in enumerate(sorted(set(zip(W.sym, W.band)) | set(zip(Bb.sym, Bb.band))))}
    W["c"] = [cells[c] for c in zip(W.sym, W.band)]
    Bb["c"] = [cells[c] for c in zip(Bb.sym, Bb.band)]
    return W, Bb, len(cells)


def diff(W, Bb, nc, wd=None, bd=None):
    """weighted difference; wd / bd = per-row weights (bootstrap multiplicities) or None."""
    ww = np.ones(len(W)) if wd is None else wd
    bw = np.ones(len(Bb)) if bd is None else bd
    cw = np.bincount(W.c.to_numpy(), ww, nc)
    sw = np.bincount(W.c.to_numpy(), ww * W.netP.to_numpy(), nc)
    cb = np.bincount(Bb.c.to_numpy(), bw, nc)
    sb = np.bincount(Bb.c.to_numpy(), bw * Bb.netP.to_numpy(), nc)
    ok = (cw > 0) & (cb > 0)
    if not ok.any():
        return np.nan
    return float((sw[ok] - cw[ok] * sb[ok] / cb[ok]).sum() / cw[ok].sum())


def boot(W, Bb, nc, block):
    """bootstrap of D by `block` ('day' = calendar day of all coins; 'cd' = coin-day)."""
    if block == "day":
        kw, kb = W.day.to_numpy(), Bb.day.to_numpy()
    else:
        kw, kb = (W.sym + "|" + W.day).to_numpy(), (Bb.sym + "|" + Bb.day).to_numpy()
    keys = sorted(set(kw) | set(kb))
    ix = {k: i for i, k in enumerate(keys)}
    iw = np.array([ix[k] for k in kw])
    ib = np.array([ix[k] for k in kb])
    rng = np.random.default_rng(SEED)
    out = []
    for _ in range(B_DRAWS):
        m = np.bincount(rng.integers(0, len(keys), len(keys)), minlength=len(keys)).astype(float)
        d = diff(W, Bb, nc, m[iw], m[ib])
        if not np.isnan(d):
            out.append(d)
    return (float(np.percentile(out, 2.5)), float(np.percentile(out, 97.5))) if len(out) > 50 else (np.nan, np.nan)


def one(Tw, B, label):
    W, Bb, nc = prep(Tw, B)
    d = diff(W, Bb, nc)
    r = dict(label=label, n_wall=len(W), n_base=len(Bb), D=d)
    if len(W) >= 5 and len(Bb) >= 5:
        r["day_ci"] = boot(W, Bb, nc, "day")
        r["cd_ci"] = boot(W, Bb, nc, "cd")
        lo, hi = r["day_ci"]
        r["se"] = (hi - lo) / 3.92 if np.isfinite(hi) else np.nan
        for nm, dv in (("D", d), ("lo", lo)):
            r["need_" + nm] = (len(W) * (2.8 * r["se"] / dv) ** 2) if dv and dv > 0 and np.isfinite(r["se"]) else None
    return r


def main(out, outp):
    R, _ = RD.load(out)
    res = []
    for kind in KINDS:
        for pop in ("filled", "full"):
            for clean in (True, False):
                if pop == "filled":
                    Tw, _, _ = RD.trades_of(R, kind, 1.0, "P", "a", clean)
                    B = RD.cell_base(R, kind, 1.0, clean, "a")
                else:
                    Tw = placed_rows(R, kind, clean, 0)
                    B = placed_rows(R, "M" if kind == "I" else kind, clean, 1)
                scope = "gap-clean" if clean else "full"
                for y in ("all", "2025", "2026"):
                    a = Tw if y == "all" else Tw[Tw.day.str[:4] == y]
                    b = B if y == "all" else B[B.day.str[:4] == y]
                    r = one(a, b, f"{kind} {pop} {scope} {y}")
                    r.update(kind=kind, pop=pop, scope=scope, year=y)
                    if pop == "filled" and clean and y == "all":
                        r["recorded"] = REC[kind]
                        r["gate"] = bool(abs(r["D"] - REC[kind]) < 0.06)
                    res.append(r)
                    print(r["label"], {k: (round(v, 1) if isinstance(v, float) else v) for k, v in r.items() if k in ("n_wall", "n_base", "D", "day_ci", "cd_ci", "need_D", "need_lo", "gate")}, flush=True)
    json.dump(res, open(outp, "w"), default=lambda o: None if o != o else o)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
