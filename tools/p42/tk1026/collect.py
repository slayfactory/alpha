#!/usr/bin/env python3
"""TK-1026 collect: MFE / MAE (МПП / МПУ) of the TK-1024 base trades from the proven tick store (shorts: MAE = max move UP from the lot-0 entry fill, MFE = max move DOWN).

Source: the engine's own rows carry no high / low after entry, so the price path is the tick store read by `ev_tape.Store.span` (the TK-985 reader; days >= 14.11.2026 are never opened, no zip check, no store verify).
Base = cell `x_e25_cn` (stop 2,5 %, M 1), first-come rows of the TK-1024 reader `lib.rows`, entries 01.08.2025 - 13.11.2026.
Windows per trade (entry = lot-0 fill ms `ent`, e = lot-0 fill price): life = [ent, ext]; fixed horizons 4 h and 24 h after `ent` with NO stop and NO take (raw coin path).
Stored per window: max / min price (e8), minute of the first max / min, price at the last tick of the window; `full` = every day file read OK and the window ends before the 14.11.2026 isolation line.
Extras: (1) a random-time twin on the SAME coin (3 draws per trade, uniform in the trade's calendar month, 24 h / 4 h windows, seed 1026) — what a short entered at a random moment sees;
(2) matched trades of the stop-alone cells cn_s<S>_m1 (S = 4, 5, 6, 8, 10, 15, 25) for the base trades that ended on the 2,5 % stop: life path of the matched trade + its engine P&L.

  srv: PYTHONPATH=/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python collect.py <out dir>   (one process, systemd-run)
"""
import csv
import os
import sys
import time

import numpy as np

import lib as L

T = L.T
NEW = "/data/tk1024/run"
BASE = "x_e25_cn"
WIDE = (4, 5, 6, 8, 10, 15, 25)
H4, H24 = 4 * 3_600_000, 24 * 3_600_000
DRAWS = 3
SEED = 1026
STORES = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}


def path(per, sym, a, b):
    """ticks of [a, b) -> (t, p, okd): okd = {day: file read OK} (days up to the 14.11.2026 isolation line only)."""
    t, p, _v, _b, okd = STORES[per].span(sym, a, b)
    return t, p, okd


def full(okd, a, b):
    """the window [a, b) is complete: ends before the isolation line and every day file in it was read."""
    return int(b <= T.LAST_MS and all(okd.get(d, False) for d in range(a // T.DAY_MS, (b - 1) // T.DAY_MS + 1)))


def ext(t, p, a, b, e8):
    """(pmax, pmin, t_max_min, t_min_min, pend) over ticks with a <= t < b; None if no tick."""
    i1 = int(np.searchsorted(t, b, "left"))
    i0 = int(np.searchsorted(t, a, "left"))
    if i1 <= i0:
        return None
    q = p[i0:i1]
    jx, jn = int(q.argmax()), int(q.argmin())
    return int(q[jx]), int(q[jn]), (int(t[i0 + jx]) - a) / 60000.0, (int(t[i0 + jn]) - a) / 60000.0, int(q[-1])


def row_of(prefix, x):
    if x is None:
        return {f"{prefix}_{k}": "" for k in ("pmax", "pmin", "tmax", "tmin", "pend")}
    return {f"{prefix}_{k}": v for k, v in zip(("pmax", "pmin", "tmax", "tmin", "pend"), x)}


def trade_rec(r, per):
    a, b_life = r["ent"], r["ext"]
    t, p, okd = path(per, r["sym"], a, max(a + H24, b_life + 1))
    e8 = r["ent_px"]
    rec = dict(period=per, w=r["w"], sym=r["sym"], level=r["level"], sig=r["sig"], ent=a, ext=b_life, mo=r["mo"], kind=r["kind"], pnl_pct=r["pnl"] / 25.0, e8=e8)
    rec["life_full"], rec["h24_full"], rec["h4_full"] = full(okd, a, b_life + 1), full(okd, a, a + H24), full(okd, a, a + H4)
    rec.update(row_of("life", ext(t, p, a, b_life + 1, e8)))
    rec.update(row_of("h24", ext(t, p, a, a + H24, e8)))
    rec.update(row_of("h4", ext(t, p, a, a + H4, e8)))
    return rec


def null_recs(r, per, rng):
    """DRAWS random entries on the same coin in the trade's calendar month; entry price = first tick at / after the random time (must be within 10 min)."""
    mo = r["mo"]
    m0 = T.ms_of(mo + "-01")
    y, m = int(mo[:4]), int(mo[5:])
    m1 = T.ms_of(f"{y + (m == 12)}-{1 if m == 12 else m + 1:02d}-01")
    hi = min(m1, T.LAST_MS - H24)
    out = []
    for d in range(DRAWS):
        for _try in range(6):
            a = int(rng.integers(m0, hi))
            t, p, okd = path(per, r["sym"], a, a + H24)
            if not full(okd, a, a + H24) or len(t) == 0 or int(t[0]) - a > 600_000:
                continue
            e8 = int(p[0])
            rec = dict(period=per, sym=r["sym"], mo=mo, draw=d, a=a, e8=e8, h24_full=1, h4_full=1)
            rec.update(row_of("h24", ext(t, p, a, a + H24, e8)))
            rec.update(row_of("h4", ext(t, p, a, a + H4, e8)))
            out.append(rec)
            break
    return out


def wide_recs(base, per_of):
    """for each base trade ended on the 2,5 % stop: the matched trade of each stop-alone cell (same window / coin / level / signal) with its life path."""
    out = []
    for S in WIDE:
        cell = L.name("K0N", S, 1)
        rr = {L.skey(r): r for r in L.rows(NEW, cell)}
        for b in base:
            if b["kind"] != "stop":
                continue
            r = rr.get(L.skey(b))
            per = per_of(b)
            rec = dict(S=S, period=per, w=b["w"], sym=b["sym"], level=b["level"], sig=b["sig"], mo=b["mo"], base_pnl_pct=b["pnl"] / 25.0, matched=int(r is not None))
            if r is not None:
                t, p, okd = path(per, r["sym"], r["ent"], r["ext"] + 1)
                rec.update(kind=r["kind"], pnl_pct=r["pnl"] / 25.0, ent=r["ent"], ext=r["ext"], e8=r["ent_px"], base_e8=b["ent_px"], life_full=full(okd, r["ent"], r["ext"] + 1))
                rec.update(row_of("life", ext(t, p, r["ent"], r["ext"] + 1, r["ent_px"])))
                t2, p2, okd2 = path(per, r["sym"], r["ent"], r["ent"] + H24)
                rec.update(row_of("h24", ext(t2, p2, r["ent"], r["ent"] + H24, r["ent_px"])))
                rec["h24_full"] = full(okd2, r["ent"], r["ent"] + H24)
            out.append(rec)
    return out


def dump(path_, recs):
    keys = []
    for r in recs:
        for k in r:
            if k not in keys:
                keys.append(k)
    with open(path_, "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(recs)


def main(out):
    os.makedirs(out, exist_ok=True)
    rows = L.rows(NEW, BASE)
    per_of = lambda r: "2025" if r["mo"] < "2026" else "2026"
    rows = sorted(rows, key=lambda r: (per_of(r), r["sym"], r["ent"]))
    t0 = time.time()
    recs, nulls = [], []
    rng = np.random.default_rng(SEED)
    for i, r in enumerate(rows):
        per = per_of(r)
        recs.append(trade_rec(r, per))
        nulls.extend(null_recs(r, per, rng))
        if i % 50 == 0:
            print(i, len(rows), round(time.time() - t0, 1), "s", flush=True)
    dump(f"{out}/trades.csv", recs)
    dump(f"{out}/null.csv", nulls)
    w = wide_recs(rows, per_of)
    dump(f"{out}/wide.csv", w)
    print("done", len(recs), "trades", len(nulls), "null draws", len(w), "wide rows", round(time.time() - t0, 1), "s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
