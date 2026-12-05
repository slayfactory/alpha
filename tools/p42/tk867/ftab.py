#!/usr/bin/env python3
"""TK-867: candidate feature table for the quiet-coin 4 h drift cells (`breakout tick --ftab`), from a signals-only dump of the base (P42_SIGSX + P42_SIGSX_ONLY).

  python3 ftab.py <short-sigsx.csv> <cache dir with <SYM>.b42 and BTCUSDT.b42> <out.csv>        (srv, venv python with numpy; imports dissect.py of TK-863 from the same directory)

One row per candidate (sym, sig_ms — the engine's key). Everything is causal: only 1m bars CLOSED before the signal minute s (e = s − 1 is the last closed minute).
  natr30    TK-863 definition (`dissect.natr`: mean true range of the last 14 closed 30m candles / close, %).
  coin240   100 · ln(c[e] / c[e − 240]) — the coin's own log return over the last 240 closed minutes, %.  c = the 1m close of the engine cache, a hole (no trade in the minute) carries the last close
            (forward fill, as in TK-866); NaN if the coin has no close at e − 240.
  coin_n    coin240 / natr30.
  beta      OLS slope of the coin 1m returns on the BTCUSDT 1m returns (population cov / var) over the 10 080 minutes that END at e − 240 (7 d); if the coin has no close 10 080 min before e − 240 — the
            1 440 minutes (24 h); else NaN (TK-866 `res_240`).
  res_n     [ln(c[e]/c[e−240]) − beta · ln(btc[e]/btc[e−240])] · 100 / natr30  (the BTC residual of H1; NaN if beta is NaN).
  q1..q4    the skip flags of the pre-registered cells: 1 = skip, 0 = keep, empty = the feature is undefined (the engine lets such a candidate pass):
            q1 = natr30 ≤ 3   and coin_n > −0.417     (C1)
            q2 = natr30 ≤ 2.5 and coin_n > −0.2       (C2)
            q3 = natr30 ≤ 3   and coin_n > −0.8       (C3)
            q4 = natr30 ≤ 3   and res_n  > −0.417     (C4)
            natr30 above the cut → 0 whatever the feature; natr30 undefined → empty.
"""
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
import dissect as D  # noqa: E402

N7, N24, W = 10080, 1440, 240
CELLS = {"q1": (3.0, "coin_n", -0.417), "q2": (2.5, "coin_n", -0.2), "q3": (3.0, "coin_n", -0.8), "q4": (3.0, "res_n", -0.417)}
COLS = ["natr30", "coin240", "coin_n", "beta", "res_n", "q1", "q2", "q3", "q4"]


def ffill(c):
    ok = np.isfinite(c)
    idx = np.where(ok, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    return c[idx]  # index 0 holds NaN when the first bar is a hole, so a leading hole stays NaN


def closes(path, cache={}):
    if path not in cache:
        if len(cache) > 8:
            cache.clear()
        cache[path] = ffill(D.Bars.get(path).c)
    return cache[path]


def beta(cf, bf, end):
    """OLS slope (cov / var of the BTC) of the 1m returns over the N7 (else N24) minutes ending at minute `end`; NaN if the coin has no close at the window start."""
    for n in (N7, N24):
        a = end - n
        if a < 0 or not np.isfinite(cf[a]) or not np.isfinite(bf[a]):
            continue
        rc = cf[a + 1:end + 1] / cf[a:end] - 1
        rb = bf[a + 1:end + 1] / bf[a:end] - 1
        if len(rc) < 30 or not (np.isfinite(rc).all() and np.isfinite(rb).all()):
            continue
        sb, sc = rb.std(), rc.std()
        if sb == 0 or sc == 0:
            continue
        return float(((rc - rc.mean()) * (rb - rb.mean())).mean() / sb ** 2)
    return float("nan")


def features(b, cf, bf, s):
    f = {c: float("nan") for c in COLS}
    nat = D.natr(b, 30, s)
    f["natr30"] = nat
    e = s - 1
    a0 = e - W
    if a0 >= 0 and np.isfinite(cf[e]) and np.isfinite(cf[a0]):
        ca = float(np.log(cf[e] / cf[a0]))
        f["coin240"] = 100 * ca
        if np.isfinite(nat) and nat > 0:
            f["coin_n"] = 100 * ca / nat
            bt = beta(cf, bf, a0)
            f["beta"] = bt
            if np.isfinite(bt) and np.isfinite(bf[e]) and np.isfinite(bf[a0]):
                f["res_n"] = 100 * (ca - bt * float(np.log(bf[e] / bf[a0]))) / nat
    for q, (nmax, col, cut) in CELLS.items():
        if not np.isfinite(nat):
            f[q] = float("nan")
        elif nat > nmax:
            f[q] = 0
        elif not np.isfinite(f[col]):
            f[q] = float("nan")
        else:
            f[q] = 1 if f[col] > cut else 0
    return f


def main(dump, cache, out):
    rows = list(csv.DictReader(open(dump)))
    by = {}
    for r in rows:
        by.setdefault(r["sym"], []).append(r)
    bf = closes(f"{cache}/BTCUSDT.b42")
    n = 0
    with open(out, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["sym", "sig_ms"] + COLS)
        for sym in sorted(by):
            path = f"{cache}/{sym}.b42"
            if not os.path.exists(path):
                continue
            b = D.Bars.get(path)
            cf = closes(path)
            for r in by[sym]:
                f = features(b, cf, bf, int(r["sig_ms"]) // 60000)
                w.writerow([sym, r["sig_ms"]] + ["" if not np.isfinite(f[c]) else (f"{f[c]:.10g}" if c not in ("q1", "q2", "q3", "q4") else str(int(f[c]))) for c in COLS])
                n += 1
    sys.stderr.write(f"ftab867: {len(rows)} candidates, {n} rows -> {out}\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
