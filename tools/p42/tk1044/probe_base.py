#!/usr/bin/env python3
"""TK-1044 lever A (H-381 / H-382): base-quality scores NW (narrow), LB (long), BV (quiet) of the 6-hour base under the level, from the 1-minute bars known at the signal time D.
Label-blind: reads `rows_in.csv` (id, sym, sig, ent, mo, vol30, liq30, rng24: the units of the coin's own 30 days and the price twin; no outcome column) and the bar store; never joins a pnl / class.

  srv: /data/tk592/venv/bin/python -I probe_base.py scores <rows_in.csv> <out dir>      -> scores_base.csv
Definitions (protocol 6.2; minute bars, only minutes CLOSED before the signal minute: <= floor(D / 60000) - 1):
  NW = (max high - min low over the last 360 closed minutes) / min low * 100 / vol30          smaller = tighter
  LB = the longest trailing window of k closed minutes, k <= 1440, whose range / min low * 100 <= 0.25 * vol30 (0 if even the last 30 minutes exceed it); minutes without a trade count as inside the range
  BV = quote volume of the last 360 closed minutes / (liq30 / 4)                                smaller = quieter
No value (never a zero): vol30 / liq30 missing; a UTC day of the 1440-minute look-back ABSENT from the bar store (an absent day is not a minute without a trade); no minute with a trade in the 360.
Bar columns of one day (bars42.decode_day): open, high, low, close (1e8 ints, 0 = no trade in the minute), quote volume (1e5 ints, as tools/p42/tk1003/feat.py `dsum`).
"""
import csv
import os
import sys

import numpy as np

LB_CAP, NB, LB_MIN, LB_K = 1440, 360, 30, 0.25


def a_scores(day_fn, present_fn, sig_ms, vol30, liq30):
    """-> (nw, lb, bv, reason): reason '' when valid. `day_fn(d)` -> int array (5, 1440) of UTC day d, `present_fn(d)` -> the day exists in the store."""
    if not (vol30 == vol30 and liq30 == liq30 and vol30 > 0 and liq30 > 0):
        return float("nan"), float("nan"), float("nan"), "no_unit"
    m = sig_ms // 60000                                   # the signal minute; the last closed minute is m - 1
    m0, m1 = m - LB_CAP, m - 1
    ds = list(range(m0 // 1440, m1 // 1440 + 1))
    if not all(present_fn(d) for d in ds):
        return float("nan"), float("nan"), float("nan"), "absent_day"
    cols = np.concatenate([day_fn(d) for d in ds], axis=1)
    off = m0 - ds[0] * 1440
    a = cols[:, off:off + LB_CAP]                          # minutes m0 .. m1 inclusive
    ok = (a[3] > 0) & (a[0] > 0)
    hi, lo, vq = a[1] / 1e8, a[2] / 1e8, a[4] / 1e5
    h6, l6, o6 = hi[-NB:], lo[-NB:], ok[-NB:]
    if not o6.any():
        return float("nan"), float("nan"), float("nan"), "no_trade_6h"
    mn = l6[o6].min()
    nw = (h6[o6].max() - mn) / mn * 100.0 / vol30
    bv = float(vq[-NB:].sum()) / (liq30 / 4.0)
    hr = np.where(ok, hi, -np.inf)[::-1]
    lr = np.where(ok, lo, np.inf)[::-1]
    cmax, cmin = np.maximum.accumulate(hr), np.minimum.accumulate(lr)
    fin = np.isfinite(cmin)
    rng = np.where(fin, (cmax - np.where(fin, cmin, 1.0)) / np.where(fin, cmin, 1.0) * 100.0, 0.0)
    n_le = int((rng <= LB_K * vol30).sum())              # the range is non-decreasing in k, so the count = the longest k
    lb = n_le if n_le >= LB_MIN else 0
    return float(nw), float(lb), bv, ""


def cmd_scores(src, out):
    sys.path[:0] = ["/data/tk985/code-s1b-a3", "/data/tk1001/code", "/data/tk1044/code"]
    import feat as F
    R = list(csv.DictReader(open(src)))
    os.makedirs(out, exist_ok=True)
    coins, res = {}, []
    for r in R:
        co = coins.get(r["sym"]) or coins.setdefault(r["sym"], F.Coin(r["sym"]))

        def present(d, co=co):
            k = d - F.CACHE_T0
            if co.cm is not None and 0 <= k and (k + 1) * 1440 <= co.cn and (co.cm[3, k * 1440:(k + 1) * 1440] > 0).sum() >= 1:
                return True
            return d in co.idx
        v30 = float(r["vol30"]) if r["vol30"] not in ("", "nan") else float("nan")
        l30 = float(r["liq30"]) if r["liq30"] not in ("", "nan") else float("nan")
        nw, lb, bv, why = a_scores(co.day, present, int(r["sig"]), v30, l30)
        res.append(dict(id=r["id"], sym=r["sym"], sig=r["sig"], nw=nw, lb=lb, bv=bv, a_why=why))
    with open(f"{out}/scores_base.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=["id", "sym", "sig", "nw", "lb", "bv", "a_why"])
        w.writeheader()
        w.writerows(res)
    print("done", len(res), "valid", sum(1 for o in res if not o["a_why"]), "no value:", {k: sum(1 for o in res if o["a_why"] == k) for k in ("no_unit", "absent_day", "no_trade_6h")})


if __name__ == "__main__":
    if sys.argv[1] == "scores":
        cmd_scores(sys.argv[2], sys.argv[3])
