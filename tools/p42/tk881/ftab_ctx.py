#!/usr/bin/env python3
"""TK-881: 3-day context columns for the size-up cells (TK-807 definitions, cache 1m bars), one row per base candidate of an existing TK-878 ftab.

  python3 ftab_ctx.py <ftab in.csv (TK-878 columns: sym, sig_ms, natr30, res_n, ...)> <cache dir with <SYM>.b42> <out.csv> [--gate]     (srv, venv python with numpy; imports dissect.py of TK-863)

Causal: only 1m bars CLOSED before the signal minute s = sig_ms // 60000 (e = s − 1 is the last closed minute); a hole (no trade in the minute) carries the last close (forward fill, as TK-867 / TK-866).
  m3   100 · (c[e] / c[e − 4320] − 1)                                  — the coin's 3-day move, % (TK-807 `mv_3d`: close[m−1] / close[m−1−4320] − 1)
  rg3  100 · (max high − min low over minutes e − 4319 … e) / c[e]       — the coin's 3-day range, % (TK-807 `rng_3d`)
  s1   1 if 13.5 ≤ m3 ≤ 33.8                       (size-up S1: the 3-day rise band, TK-807 L-589; fixed, not refitted)
  s2   1 if rg3 ≥ 83.4                              (size-up S2: the 3-day range top 15 % = the 85th percentile of the 431 covered base trades, TK-880b critic; fixed)
  s3   1 if natr30 ≤ 3 and res_n ≤ −1.111          (size-up S3 = TK-866 H4: calm coin that fell most against its BTC-explained 4 h path; natr30 / res_n are the TK-867 columns of the input table)
An undefined feature -> empty flag (no size-up). --gate: every row is also recomputed on `Bars.cut(s)` (a copy that knows nothing from minute s on); the columns must be identical (look-ahead gate).
"""
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
import dissect as D  # noqa: E402

W3 = 4320
S1 = (13.5, 33.8)
S2 = 83.4
S3 = (3.0, -1.111)


def ffill(c):
    ok = np.isfinite(c)
    idx = np.where(ok, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    return c[idx]


def feats(b, cf, s):
    e = s - 1
    j = e - W3
    out = {"m3": float("nan"), "rg3": float("nan")}
    if j < 0 or not (np.isfinite(cf[e]) and np.isfinite(cf[j])):
        return out
    c1 = cf[e]
    hi = np.where(np.isfinite(b.h[j + 1:e + 1]), b.h[j + 1:e + 1], cf[j + 1:e + 1])
    lo = np.where(np.isfinite(b.l[j + 1:e + 1]), b.l[j + 1:e + 1], cf[j + 1:e + 1])
    if not (np.isfinite(hi).any() and np.isfinite(lo).any()):
        return out
    out["m3"] = 100 * (c1 / cf[j] - 1)
    out["rg3"] = 100 * (np.nanmax(hi) - np.nanmin(lo)) / c1
    return out


def num(x):
    try:
        v = float(x)
        return v if np.isfinite(v) else float("nan")
    except (TypeError, ValueError):
        return float("nan")


def flags(f, natr30, res_n):
    m3, rg3 = f["m3"], f["rg3"]
    s1 = "" if not np.isfinite(m3) else str(int(S1[0] <= m3 <= S1[1]))
    s2 = "" if not np.isfinite(rg3) else str(int(rg3 >= S2))
    s3 = "" if not (np.isfinite(natr30) and np.isfinite(res_n)) else str(int(natr30 <= S3[0] and res_n <= S3[1]))
    return s1, s2, s3


def main(fin, cache, out, gate=False):
    rows = list(csv.DictReader(open(fin)))
    bad = 0
    n_undef = 0
    with open(out, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["sym", "sig_ms", "m3", "rg3", "natr30", "res_n", "s1", "s2", "s3"])
        for r in rows:
            path = f"{cache}/{r['sym']}.b42"
            s = int(r["sig_ms"]) // 60000
            if not os.path.exists(path):
                f = {"m3": float("nan"), "rg3": float("nan")}
            else:
                b = D.Bars.get(path)
                cf = ffill(b.c)
                f = feats(b, cf, s)
                if gate:
                    bc = b.cut(s)
                    g = feats(bc, ffill(bc.c), s)
                    for k in ("m3", "rg3"):
                        if not (np.isnan(f[k]) and np.isnan(g[k])) and f[k] != g[k]:
                            bad += 1
            nat, res = num(r.get("natr30")), num(r.get("res_n"))
            s1, s2, s3 = flags(f, nat, res)
            if not np.isfinite(f["m3"]):
                n_undef += 1
            w.writerow([r["sym"], r["sig_ms"], "" if not np.isfinite(f["m3"]) else f"{f['m3']:.10g}", "" if not np.isfinite(f["rg3"]) else f"{f['rg3']:.10g}",
                        r.get("natr30", ""), r.get("res_n", ""), s1, s2, s3])
    sys.stderr.write(f"ftab_ctx: {len(rows)} candidates, undefined m3/rg3 {n_undef}" + (f", look-ahead gate mismatches {bad}" if gate else "") + f" -> {out}\n")
    return bad


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if x != "--gate"]
    sys.exit(1 if main(*a[:3], gate="--gate" in sys.argv) else 0)
