"""TK-872 step 1: tape burst features right BEFORE each base entry (436 trades of B25 = base В-254 + s 2.5, engine rows /data/tk861/b25). No P&L is read here.

Entry moment = the engine's lot-1 `entry_ms` (= signal ms + 4 ms latency; the page `entry_px` is a fill VWAP, not a print, so the print cannot be matched).
Window end (exclusive) = `entry_ms - CUT_MS`, CUT_MS = 4 by default = the trigger (signal) print and everything after it is EXCLUDED (v2, verifier fix; v1 used 0 and included the trigger).
EXTRA_MS > 0 = the old 200 ms diagnostic: window end = entry_ms - CUT_MS + EXTRA_MS, POST-entry prints (look-ahead for a skip filter), robustness only.
For W in 3/5/10 s and zone Z in 0.6 (and 0.3 for reference): n of prints in the W seconds before the entry print, price <= level * (1 + Z %),
side = seller aggressor (bm true; PRIMARY, the owner's «taker-sell burst») and all sides (secondary, TK-849 definition).
Baseline rate = prints per second in [entry - 24 h, entry - 60 s) of the same side (the whole tape of the coin, no zone).
pace = n / (W * rate); a cell fires at pace >= K.
Usage: burst_feat.py <index.json> <out.csv>   (venv /data/tk592/venv/bin/python; tape reader /data/tk856/code/tape.py, tick store proven, no zip check)
"""
import json
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/tk856/code")
import tape as T  # noqa: E402

T.ZIP_DIRS.append("/data/p42-tk803/w-2026-12-03/n2/tree/aggtrades")  # forward days 25.11 - 03.12 (the tick store ends 22.11, n1 / wc zips 23-24.11)
T.ZIP_DIRS.extend(f"/data/p42-tk621/{w}/aggtrades" for w in ("m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb"))  # days missing in the store
DAY = 86_400_000
CUT_MS = int(os.environ.get("CUT_MS", "4"))  # window ends before the trigger print (signal ms = entry_ms - 4)
EXTRA_MS = int(os.environ.get("EXTRA_MS", "0"))  # 196 = the 200 ms regime next to the 4 ms one (п. 45): entry moment = entry_ms + EXTRA_MS
WS = (3, 5, 10)
ZS = (0.6, 0.3)


def feat(tp, sym, ems, epx, lvl):
    ts, ps, _, bm = tp.span(ems - DAY - 2000, ems + 2000 + EXTRA_MS)
    out = dict(tape=0)
    if len(ts) == 0:
        return out
    near = np.searchsorted(ts, ems, "right") - np.searchsorted(ts, ems - 60_000, "left")
    out["n_last_min"] = int(near)
    if near == 0:
        return out
    lv = int(round(lvl * 1e8))
    t_e = ems - CUT_MS + EXTRA_MS
    k = int(np.searchsorted(ts, t_e, "left"))
    base_lo = np.searchsorted(ts, ems - DAY, "left")
    base_hi = np.searchsorted(ts, ems - 60_000, "left")
    span_s = (ems - 60_000 - max(ems - DAY, int(ts[0]))) / 1000.0
    n_all = base_hi - base_lo
    n_sell = int(bm[base_lo:base_hi].sum())
    out.update(tape=1, entry_dist_bp=(ps[min(k, len(ps) - 1)] / lv - 1) * 1e4, cov_h=span_s / 3600.0,
               rate_all=n_all / span_s if span_s > 0 else np.nan, rate_sell=n_sell / span_s if span_s > 0 else np.nan)
    for W in WS:
        lo = np.searchsorted(ts, t_e - W * 1000, "left")
        seg_t, seg_p, seg_b = ts[lo:k], ps[lo:k], bm[lo:k]
        for Z in ZS:
            inz = seg_p <= lv + lv * Z / 100.0
            out[f"ns_W{W}_Z{Z}"] = int((inz & seg_b).sum())
            out[f"na_W{W}_Z{Z}"] = int(inz.sum())
    return out


if __name__ == "__main__":
    d = json.load(open(sys.argv[1]))
    cols = d["cols"]
    tr = pd.DataFrame(d["trades"], columns=cols)
    rows = []
    for sym, g in tr.sort_values("entry_ms").groupby("sym"):
        tp = T.Tape(sym, keep=3)
        for r in g.itertuples():
            f = feat(tp, sym, int(r.entry_ms), float(r.entry_px), float(r.lvl))
            f.update(i=int(r.i), sym=sym, entry_ms=int(r.entry_ms))
            rows.append(f)
    df = pd.DataFrame(rows).sort_values("i")
    df.to_csv(sys.argv[2], index=False)
    print("trades", len(df), "tape", int(df.tape.sum()), "no_tape_i", list(df[df.tape == 0].i)[:30])
