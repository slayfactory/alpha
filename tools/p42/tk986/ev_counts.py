#!/usr/bin/env python3
"""TK-986 item 6 + 8: how often each event of the family occurs on OUR tape (counts only, no price outcome) and what 1-s bars hide.

  python3 ev_counts.py <out csv> <day list file> [--procs N]          (srv, system python3 with numba + pyarrow; <= 2 cores; days >= 2026-11-14 are never opened)

Day list: one `YYYY-MM-DD` per line. Per (coin, day) of the c539 list one CSV row. ONE fixed definition per event (prices from the trade rows, minutes = UTC minute of the trade ms):
  wick_up / wick_dn   (stop-hunt spike through a level): 1-min high >= (1 + 10 bps) x the highest high of the prior 60 minutes AND the same minute closes below that level
                      (down: 1-min low <= (1 - 10 bps) x the lowest low of the prior 60 minutes AND closes above it). Minutes 0-59 of a day are skipped (no prior-day read).
  brk_up / brk_dn     (failed break): a break start = a minute that CLOSES >= (1 + 10 bps) x the prior-60-min high (down: <= (1 - 10 bps) x the prior-60-min low) while the minute before did not;
                      brk_*_eval = starts with 15 more minutes inside the day; fail_* = evaluable starts where a later close within 15 minutes is back below the level (above, for down).
  sweep_buy / sweep_sell (sweep on a thin book, tape version): >= 3 rows of ONE ms and ONE taker side whose price range is >= 20 bps of the lowest price; grp3_* = the same without the range test.
  abs_win / abs_eval  (absorption, V5 E1 tape version): 30-s windows (UTC grid) with taker-sell notional > 0 and >= 2 x the median of the 60 windows before it (median > 0), and the window low
                      not lower than the previous 30 s low by more than 1 bp (low-based, not endpoints); abs_eval = windows with a positive median and trades in the previous window.
Format probes (what a 1-s bar hides): rows, sec_rows (seconds with >= 1 row), sec_mixed (both taker sides), rows_mixed, sec_rng10 (seconds with (hi - lo) >= 10 bps), sec_rng10_hid (of those, |last - first| < half the range),
  ms_groups (distinct ms with rows), rows_multi (rows sharing their ms with >= 1 other row), max_ms_rows.
BTC 3-sigma minutes are counted from BTCUSDT per day in a separate row (sym = BTCUSDT, columns btc_up / btc_dn / btc_n; sigma = std of 1-min log returns of the previous day).
"""
from __future__ import annotations

import csv
import datetime as dt
import os
import re
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ev_tape as et  # noqa: E402  (read-only decoder of the store; isolation line LAST_MS)

import numba  # noqa: E402

ROOT25 = "/data/tk904/w/ticks"
ROOT26 = "/data/p42-tk599/tick-store"
C539 = "/data/p42-tk621/universe/symbols-crypto.txt"
COLS = ["sym", "date", "rows", "wick_up", "wick_dn", "brk_up", "brk_up_eval", "fail_up", "brk_dn", "brk_dn_eval", "fail_dn", "sweep_buy", "sweep_sell", "grp3_buy", "grp3_sell",
        "abs_win", "abs_eval", "sec_rows", "sec_mixed", "rows_mixed", "sec_rng10", "sec_rng10_hid", "ms_groups", "rows_multi", "max_ms_rows", "btc_up", "btc_dn", "btc_n"]


@numba.njit(cache=True)
def kernel(t, p, v, b, day0):
    n = t.shape[0]
    out = np.zeros(23, np.int64)           # rows .. max_ms_rows (without sym, date, btc_*)
    hi = np.zeros(1440, np.int64); lo = np.full(1440, 1 << 62, np.int64); cl = np.zeros(1440, np.int64); has = np.zeros(1440, np.bool_)
    whi = np.zeros(2880, np.int64); wlo = np.full(2880, 1 << 62, np.int64); wsell = np.zeros(2880)
    # per second accumulators
    cur_s = -1; s_buy = 0; s_sell = 0; s_hi = 0; s_lo = 0; s_first = 0; s_last = 0; s_rows = 0
    sec_rows = 0; sec_mixed = 0; rows_mixed = 0; sec_rng = 0; sec_hid = 0
    for i in range(n):
        off = t[i] - day0
        m = off // 60000
        w = off // 30000
        px = p[i]
        if not has[m]:
            has[m] = True; hi[m] = px; lo[m] = px
        if px > hi[m]: hi[m] = px
        if px < lo[m]: lo[m] = px
        cl[m] = px
        if px > whi[w]: whi[w] = px
        if px < wlo[w]: wlo[w] = px
        if not b[i]: wsell[w] += v[i]
        s = off // 1000
        if s != cur_s:
            if cur_s >= 0:
                sec_rows += 1
                if s_buy > 0 and s_sell > 0:
                    sec_mixed += 1; rows_mixed += s_rows
                if s_lo > 0 and (s_hi - s_lo) * 10000 >= 10 * s_lo:
                    sec_rng += 1
                    if abs(s_last - s_first) * 2 < (s_hi - s_lo): sec_hid += 1
            cur_s = s; s_buy = 0; s_sell = 0; s_hi = px; s_lo = px; s_first = px; s_rows = 0
        if b[i]: s_buy += 1
        else: s_sell += 1
        if px > s_hi: s_hi = px
        if px < s_lo: s_lo = px
        s_last = px; s_rows += 1
    if cur_s >= 0:
        sec_rows += 1
        if s_buy > 0 and s_sell > 0:
            sec_mixed += 1; rows_mixed += s_rows
        if s_lo > 0 and (s_hi - s_lo) * 10000 >= 10 * s_lo:
            sec_rng += 1
            if abs(s_last - s_first) * 2 < (s_hi - s_lo): sec_hid += 1
    # wicks and breaks on minute bars
    wick_up = 0; wick_dn = 0; brk_up = 0; brk_up_eval = 0; fail_up = 0; brk_dn = 0; brk_dn_eval = 0; fail_dn = 0
    prev_bu = False; prev_bd = False
    for m in range(60, 1440):
        if not has[m]:
            prev_bu = False; prev_bd = False
            continue
        H = 0; L = 1 << 62; cnt = 0
        for k in range(m - 60, m):
            if has[k]:
                cnt += 1
                if hi[k] > H: H = hi[k]
                if lo[k] < L: L = lo[k]
        if cnt == 0:
            prev_bu = False; prev_bd = False
            continue
        if hi[m] * 10000 >= H * 10010 and cl[m] < H: wick_up += 1
        if lo[m] * 10000 <= L * 9990 and cl[m] > L: wick_dn += 1
        bu = cl[m] * 10000 >= H * 10010
        bd = cl[m] * 10000 <= L * 9990
        if bu and not prev_bu:
            brk_up += 1
            if m + 15 <= 1439:
                brk_up_eval += 1
                for j in range(m + 1, m + 16):
                    if has[j] and cl[j] < H:
                        fail_up += 1; break
        if bd and not prev_bd:
            brk_dn += 1
            if m + 15 <= 1439:
                brk_dn_eval += 1
                for j in range(m + 1, m + 16):
                    if has[j] and cl[j] > L:
                        fail_dn += 1; break
        prev_bu = bu; prev_bd = bd
    # sweeps: ms groups
    sweep_buy = 0; sweep_sell = 0; g3b = 0; g3s = 0; ms_groups = 0; rows_multi = 0; max_ms = 0
    i = 0
    while i < n:
        j = i
        while j < n and t[j] == t[i]:
            j += 1
        ms_groups += 1
        if j - i > max_ms: max_ms = j - i
        if j - i > 1: rows_multi += j - i
        for side in range(2):                              # 0 = taker buy (b True), 1 = taker sell
            c = 0; pmin = 1 << 62; pmax = 0
            for k in range(i, j):
                if (b[k] and side == 0) or ((not b[k]) and side == 1):
                    c += 1
                    if p[k] < pmin: pmin = p[k]
                    if p[k] > pmax: pmax = p[k]
            if c >= 3:
                if side == 0: g3b += 1
                else: g3s += 1
                if (pmax - pmin) * 10000 >= 20 * pmin:
                    if side == 0: sweep_buy += 1
                    else: sweep_sell += 1
        i = j
    # absorption on 30-s windows
    abs_win = 0; abs_eval = 0
    for w in range(60, 2880):
        if wlo[w - 1] == (1 << 62): continue
        med = np.median(wsell[w - 60:w])
        if med <= 0: continue
        abs_eval += 1
        if wsell[w] > 0 and wsell[w] >= 2 * med and wlo[w] != (1 << 62) and wlo[w] * 10000 >= wlo[w - 1] * 9999:
            abs_win += 1
    out[0] = n; out[1] = wick_up; out[2] = wick_dn; out[3] = brk_up; out[4] = brk_up_eval; out[5] = fail_up; out[6] = brk_dn; out[7] = brk_dn_eval; out[8] = fail_dn
    out[9] = sweep_buy; out[10] = sweep_sell; out[11] = g3b; out[12] = g3s; out[13] = abs_win; out[14] = abs_eval
    out[15] = sec_rows; out[16] = sec_mixed; out[17] = rows_mixed; out[18] = sec_rng; out[19] = sec_hid; out[20] = ms_groups; out[21] = rows_multi; out[22] = max_ms
    return out


@numba.njit(cache=True)
def minute_closes(t, p, day0):
    cl = np.zeros(1440, np.int64)
    for i in range(t.shape[0]):
        cl[(t[i] - day0) // 60000] = p[i]
    return cl


def btc_row(date: str):
    d = (dt.date.fromisoformat(date) - dt.date(1970, 1, 1)).days
    cur = read(("BTCUSDT", d)); prev = read(("BTCUSDT", d - 1))
    if cur is None or prev is None:
        return [0, 0, 0]
    def lr(x, d0):
        c = minute_closes(x[0], x[1], d0 * et.DAY_MS).astype(np.float64)
        for i in range(1, 1440):
            if c[i] == 0: c[i] = c[i - 1]
        return c
    cp = lr(prev, d - 1); cc = lr(cur, d)
    cc[0] = cc[0] if cc[0] > 0 else cp[-1]
    rp = np.diff(np.log(cp[cp > 0])); sg = rp.std()
    full = np.concatenate([cp[-1:], cc]); r = np.diff(np.log(full[full > 0]))
    return [int((r >= 3 * sg).sum()), int((r <= -3 * sg).sum()), int(len(r))]


def read(key):
    sym, d = key
    if d * et.DAY_MS >= et.LAST_MS:
        return None
    date = (dt.date(1970, 1, 1) + dt.timedelta(days=int(d))).isoformat()
    for root in (ROOT26, ROOT25):
        path = f"{root}/{sym}/{sym}-{date}.tk"
        if os.path.exists(path):
            x = et.read_day_file(path, d)
            if x is not None:
                return x
    return None


def work(args):
    date, syms = args
    d = (dt.date.fromisoformat(date) - dt.date(1970, 1, 1)).days
    rows = []
    for s in syms:
        x = read((s, d))
        if x is None:
            continue
        t, p, v, bm = x
        o = kernel(t, p, v, bm, d * et.DAY_MS)
        rows.append([s, date] + [int(z) for z in o] + [0, 0, 0])
    try:
        bt = btc_row(date)
    except Exception:
        bt = [0, 0, 0]
    rows.append(["BTCUSDT_3sigma", date] + [0] * 23 + bt)
    return rows


def main():
    out, dayfile = sys.argv[1], sys.argv[2]
    procs = int(sys.argv[sys.argv.index("--procs") + 1]) if "--procs" in sys.argv else 2
    syms = sorted(set(re.split(r"[,\s]+", open(C539).read().strip())))
    days = [x.strip() for x in open(dayfile) if x.strip()]
    w = csv.writer(open(out, "w", newline=""))
    w.writerow(COLS)
    with Pool(procs) as pl:
        for rows in pl.imap(work, [(d, syms) for d in days]):
            w.writerows(rows)
            print(rows[0][1], len(rows) - 1, flush=True)


if __name__ == "__main__":
    main()
