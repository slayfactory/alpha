"""TK-872 step 1: tape burst features right BEFORE each base entry (436 trades of B25 = base В-254 + s 2.5, engine rows /data/tk861/b25). No P&L is read here.

Entry print = the print at ms `entry_ms` with the entry price on the seller-aggressor side (engine `old_entry`); if none matches, the first seller-aggressor
print at or after `entry_ms` (counted in `entry_match`). Causal: only prints with index strictly BEFORE the entry print are counted.
For W in 3/5/10 s and zone Z in 0.6 (and 0.3 for reference): n of prints in the W seconds before the entry print, price <= level * (1 + Z %),
side = seller aggressor (bm true; PRIMARY, the owner's «taker-sell burst») and all sides (secondary, TK-849 definition).
Baseline rate = prints per second in [entry - 24 h, entry - 60 s) of the same side (the whole tape of the coin, no zone).
pace = n / (W * rate); a cell fires at pace >= K.
Usage: burst_feat.py <index.json> <out.csv>   (venv /data/tk592/venv/bin/python; tape reader /data/tk856/code/tape.py, tick store proven, no zip check)
"""
import json
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/tk856/code")
import tape as T  # noqa: E402

T.ZIP_DIRS.append("/data/p42-tk803/w-2026-12-03/n2/tree/aggtrades")  # forward days 25.11 - 03.12 (the tick store ends 22.11, n1 / wc zips 23-24.11)
DAY = 86_400_000
WS = (3, 5, 10)
ZS = (0.6, 0.3)


def feat(tp, sym, ems, epx, lvl):
    ts, ps, _, bm = tp.span(ems - DAY - 2000, ems + 2000)
    out = dict(tape=0)
    if len(ts) == 0:
        return out
    near = np.searchsorted(ts, ems, "right") - np.searchsorted(ts, ems - 60_000, "left")
    out["n_last_min"] = int(near)
    if near == 0:
        return out
    px = int(round(epx * 1e8))
    lv = int(round(lvl * 1e8))
    i0, i1 = np.searchsorted(ts, ems, "left"), np.searchsorted(ts, ems, "right")
    cand = [i for i in range(i0, i1) if bm[i] and ps[i] == px]
    if cand:
        k, match = cand[0], 1
    else:
        c2 = [i for i in range(i0, len(ts)) if bm[i]]
        if not c2:
            return out
        k, match = c2[0], 0
    t_e = int(ts[k])
    base_lo = np.searchsorted(ts, ems - DAY, "left")
    base_hi = np.searchsorted(ts, ems - 60_000, "left")
    span_s = (ems - 60_000 - max(ems - DAY, int(ts[0]))) / 1000.0
    n_all = base_hi - base_lo
    n_sell = int(bm[base_lo:base_hi].sum())
    out.update(tape=1, entry_match=match, entry_t=t_e, entry_dist_bp=(ps[k] / lv - 1) * 1e4, cov_h=span_s / 3600.0,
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
    print("trades", len(df), "tape", int(df.tape.sum()), "entry_match", int(df.entry_match.sum()) if "entry_match" in df else 0,
          "no_tape_i", list(df[df.tape == 0].i)[:20])
