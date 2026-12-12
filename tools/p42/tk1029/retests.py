#!/usr/bin/env python3
"""TK-1029 retests: descriptive scan of the 615 TK-1024 base trades (cell `x_e25_cn`, K0N, shorts on a support level L) for a retest of the broken level.

Retest (descriptive, one definition, no tuning): band = [L x (1 - 0,3 %), L x (1 + 0,5 %)]. After the lot-0 fill `ent`:
  break  = first tick with price <= L x (1 - D), D = 1,0 % (the brief leaves the depth open; the return must start from a real leg, a 0,3 % «break» is a one-tick bounce on the band edge; D 0,3 / 2 % counted as a side), within 60 min of `ent`;
  retest = first later tick with price >= L x (1 - 0,3 %), within 60 min of `ent` (the band entry `t_in`); the retest peak = the running maximum from `t_in`;
  held   = the price turns down (falls TURN = 0,3 % below the running peak) before it goes above L x (1 + 0,5 %); failed = it goes above L x (1 + 0,5 %) first; open = neither inside the 25 h path.
Windows (% of the reference price): from the entry fill (1 / 4 / 24 h, min and max), from the retest peak (1 / 4 / 24 h), after our exit (24 h min / max, only if the trade lasted <= 6 h).

  srv: PYTHONPATH=/data/tk1029/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python retests.py <out dir>   (one process)
`collect` = tools/p42/tk1026/collect.py copied beside (the proven tick-store reader `path` / `full`).
"""
import csv
import os
import sys
import time

import numpy as np

import lib as L
import collect as C

NEW, BASE = C.NEW, C.BASE
MIN, H = 60_000, 3_600_000
LO, HI = 0.003, 0.005
DEPTH = 0.01
TURN = 0.003
RET_WIN = 60 * MIN
READ = 25 * H


def exit_px(r):
    """price of the last exit fill (rt / stop / take) of the trade, from the engine order log."""
    fills = [o for o in r["orders"] if o[2] == "fill" and o[1] in ("rt", "stop", "take")]
    return fills[-1][4] if fills else 0


def classify(t, p, a, level, depth=DEPTH):
    """-> dict(cls, i_b, i_in, i_peak, i_leave) with indexes into (t, p); cls in nobreak / noreturn / held / failed / open."""
    lo, hi = level * (1 - LO), level * (1 + HI)
    lim = int(np.searchsorted(t, a + RET_WIN, "right"))
    q = p[:lim]
    below = np.nonzero(q <= level * (1 - depth))[0]
    if len(below) == 0:
        return dict(cls="nobreak")
    i_b = int(below[0])
    back = np.nonzero(q[i_b:] >= lo)[0]
    if len(back) == 0:
        return dict(cls="noreturn", i_b=i_b)
    i_in = i_b + int(back[0])
    rest = p[i_in:]
    runmax = np.maximum.accumulate(rest)
    dn = np.nonzero(rest <= runmax * (1 - TURN))[0]
    up = np.nonzero(rest > hi)[0]
    j_dn = int(dn[0]) if len(dn) else None
    j_up = int(up[0]) if len(up) else None
    if j_up is not None and (j_dn is None or j_up <= j_dn):
        cls, j_end = "failed", j_up
    elif j_dn is not None:
        cls, j_end = "held", j_dn
    else:
        cls, j_end = "open", len(rest)
    seg = rest[:j_end] if j_end > 0 else rest[:1]
    i_peak = i_in + int(seg.argmax()) if len(seg) else i_in
    return dict(cls=cls, i_b=i_b, i_in=i_in, i_peak=i_peak, i_leave=i_in + j_end)


def win(t, p, a, b):
    """(min, max) of the ticks a <= t < b, None if empty."""
    i0, i1 = int(np.searchsorted(t, a, "left")), int(np.searchsorted(t, b, "left"))
    if i1 <= i0:
        return None
    q = p[i0:i1]
    return int(q.min()), int(q.max())


def rel(x, ref):
    return "" if x is None or not ref else round((x - ref) / ref * 100.0, 3)


def rec_of(r, per):
    a, b = r["ent"], r["ext"]
    short = (b - a) <= 6 * H
    t, p, okd = C.path(per, r["sym"], a, max(a + READ, b + 24 * H) if short else a + READ)
    e8, lv = r["ent_px"], r["level_e8"]
    xp = exit_px(r)
    rec = dict(period=per, sym=r["sym"], w=r["w"], sig=r["sig"], ent=a, ext=b, kind=r["kind"], pnl_pct=round(r["pnl"] / 25.0, 4), e8=e8, level_e8=lv,
               exit_px=xp, exit_move_pct=round((e8 - xp) / e8 * 100.0, 3) if xp else "", dur_s=round((b - a) / 1000.0, 1))
    rec["lvl_vs_entry_pct"] = rel(lv, e8)
    rec["h1_full"], rec["h4_full"], rec["h24_full"] = (C.full(okd, a, a + k * H) for k in (1, 4, 24))
    for k in (1, 4, 24):
        w = win(t, p, a, a + k * H)
        rec[f"e{k}_min"], rec[f"e{k}_max"] = (rel(w[0], e8), rel(w[1], e8)) if w else ("", "")
    c = classify(t, p, a, lv) if len(t) else dict(cls="notick")
    rec["cls"] = c["cls"]
    for d, nm in ((0.003, "cls_d03"), (0.02, "cls_d2")):
        rec[nm] = classify(t, p, a, lv, d)["cls"] if len(t) else "notick"
    for k in ("t_break", "t_in", "p_in", "t_peak", "p_peak", "t_leave", "p_leave", "break_low_pct", "peak_vs_level_pct", "bounce_pct"):
        rec[k] = ""
    for k in (1, 4, 24):
        rec[f"r{k}_min"] = rec[f"r{k}_max"] = ""
    rec["r24_full"] = ""
    rec["post24_min"] = rec["post24_max"] = rec["post24_full"] = ""
    if c["cls"] in ("held", "failed", "open"):
        ib, ii, ip, il = c["i_b"], c["i_in"], c["i_peak"], c["i_leave"]
        lowp = int(p[:ii].min())
        rec.update(t_break=int(t[ib]), t_in=int(t[ii]), p_in=int(p[ii]), t_peak=int(t[ip]), p_peak=int(p[ip]),
                   break_low_pct=rel(lowp, lv), peak_vs_level_pct=rel(int(p[ip]), lv), bounce_pct=rel(int(p[ip]), lowp))
        if il < len(p):
            rec.update(t_leave=int(t[il]), p_leave=int(p[il]))
        tp = int(t[ip])
        rec["r24_full"] = C.full(okd, tp, tp + 24 * H)
        for k in (1, 4, 24):
            w = win(t, p, tp, tp + k * H)
            if w:
                rec[f"r{k}_min"], rec[f"r{k}_max"] = rel(w[0], int(p[ip])), rel(w[1], int(p[ip]))
    if short and xp:
        w = win(t, p, b, b + 24 * H)
        rec["post24_full"] = C.full(okd, b, b + 24 * H)
        if w:
            rec["post24_min"], rec["post24_max"] = rel(w[0], xp), rel(w[1], xp)
    return rec


def main(out):
    os.makedirs(out, exist_ok=True)
    rows = L.rows(NEW, BASE)
    per_of = lambda r: "2025" if r["mo"] < "2026" else "2026"
    rows = sorted(rows, key=lambda r: (per_of(r), r["sym"], r["ent"]))
    t0, recs = time.time(), []
    for i, r in enumerate(rows):
        recs.append(rec_of(r, per_of(r)))
        if i % 50 == 0:
            print(i, len(rows), round(time.time() - t0, 1), "s", flush=True)
    keys = list(recs[0])
    with open(f"{out}/retests.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(recs)
    print("done", len(recs), round(time.time() - t0, 1), "s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
