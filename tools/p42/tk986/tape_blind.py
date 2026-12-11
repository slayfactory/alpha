#!/usr/bin/env python3
"""TK-986 part 04 (tape + counts): what a 1-s bar hides inside a second, and the tick of each coin. ONE probe, read-only, no price outcome.

  python3 tape_blind.py <out dir> <days csv "2025-10-10,2025-11-05,..."> <liq dirs csv> <N hours> <seed> <per-hour coin cap> <cascade dl dir> <cascade day> <cascade hours csv> <cascade syms csv>
  (srv, system python3 with numba + pyarrow; 1 core; days >= 2026-11-14 are never opened: ev_tape.LAST_MS)

Part A (per c539 coin-day of the listed days; `<out>/tape_blind_days.csv`; ev_counts.py kernels reused, one new kernel):
  tick_g / tick_bps  = GCD of the price steps of the day (price e8) and GCD / median price in bps (the tick, or a multiple of it on a thin day).
  ft_*  FIRST TOUCH of the 60-min extreme (same level as the stop-hunt / break counts of ev_counts.py): minute m (>= 60) whose high is ABOVE the highest high of the 60 minutes before it (down: low BELOW the lowest low),
        the previous minute not so; first-touch second = the second of the first trade of that minute priced beyond the level. Counted per direction, pooled.
        same side = taker buy for an up touch (taker sell for a down touch), opposite side = the other. In the first-touch second: ft_both = rows of both sides; ft_o25 / o50 / o100 = opposite rows >= 3 AND
        opposite notional >= 25 % / 50 % / 100 % of the same-side notional (an opposite BURST); ft_rng10 = range >= 10 bps and ft_rng10_hid = of those |last - first| < half the range; ft_one = one row only.
  c_*   control: every second that has >= 1 same-side row (a second with buy rows counts for the up direction, one with sell rows for the down direction), the same tests (c_both, c_o25, c_o50, c_o100).
  grp3 / sw20 / swt3 / swt5 / swt10: >= 3 rows of ONE ms and ONE taker side (grp3); with price range >= 20 bps of the lowest price (sw20, as ev_counts.py); with range >= 3 / 5 / 10 TICKS (swt*; tick = GCD of the day).
Part B (liquidation prints, `<out>/tape_blind_liq.json`): a random sample of compact hour files (seed, cap = the busiest coins per hour) + the raw cascade hours; per print the 1-s bar of the tape holding T
  (same side = the print's side: BUY = taker buy): no_same (no same-side row in that second), both, o25 / o50 / o100 as above, bar_shift = the second of the latest same-side row at or before T differs from the second of T;
  ctrl_* = the same test on a RANDOM same-side second of the same coin-hour (mean over prints of the per-(coin, hour) fraction), prints grouped by regime (old < 2026-04-14 <= new), cascade, size.
"""
from __future__ import annotations

import csv
import datetime as dt
import glob
import json
import os
import random
import re
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ev_tape as et  # noqa: E402

import numba  # noqa: E402
import pyarrow.parquet as pq  # noqa: E402

ROOT25 = "/data/tk904/w/ticks"
ROOT26 = "/data/p42-tk599/tick-store"
C539 = "/data/p42-tk621/universe/symbols-crypto.txt"
COLS = ["rows", "ft", "ft_both", "ft_o25", "ft_o50", "ft_o100", "ft_rng10", "ft_rng10_hid", "ft_one", "c_n", "c_both", "c_o25", "c_o50", "c_o100", "grp3", "sw20", "swt3", "swt5", "swt10"]


@numba.njit(cache=True)
def gcd_steps(p):
    g = np.int64(0)
    for i in range(1, p.shape[0]):
        d = p[i] - p[i - 1]
        if d < 0:
            d = -d
        if d != 0:
            if g == 0:
                g = d
            else:
                a = d
                b = g
                while b != 0:
                    t = b
                    b = a % b
                    a = t
                g = a
    return g


@numba.njit(cache=True)
def test_sec(sn, sv, on, ov, o):
    """o[0..3] += both, o25, o50, o100 for one second (same side: n, v; opposite side: n, v)."""
    if sn > 0 and on > 0:
        o[0] += 1
    if sn > 0 and on >= 3:
        if ov * 4 >= sv:
            o[1] += 1
        if ov * 2 >= sv:
            o[2] += 1
        if ov >= sv:
            o[3] += 1


@numba.njit(cache=True)
def kern(t, p, v, b, day0, g):
    n = t.shape[0]
    out = np.zeros(19, np.int64)
    hi = np.zeros(1440, np.int64)
    lo = np.full(1440, 1 << 62, np.int64)
    has = np.zeros(1440, np.bool_)
    for i in range(n):
        m = (t[i] - day0) // 60000
        if not has[m]:
            has[m] = True
            hi[m] = p[i]
            lo[m] = p[i]
        if p[i] > hi[m]:
            hi[m] = p[i]
        if p[i] < lo[m]:
            lo[m] = p[i]
    Hm = np.zeros(1440, np.int64)
    Lm = np.zeros(1440, np.int64)
    up_start = np.zeros(1440, np.bool_)
    dn_start = np.zeros(1440, np.bool_)
    prev_u = False
    prev_d = False
    for m in range(60, 1440):
        if not has[m]:
            prev_u = False
            prev_d = False
            continue
        H = 0
        L = 1 << 62
        cnt = 0
        for k in range(m - 60, m):
            if has[k]:
                cnt += 1
                if hi[k] > H:
                    H = hi[k]
                if lo[k] < L:
                    L = lo[k]
        if cnt == 0:
            prev_u = False
            prev_d = False
            continue
        Hm[m] = H
        Lm[m] = L
        tu = hi[m] > H
        td = lo[m] < L
        if tu and not prev_u:
            up_start[m] = True
        if td and not prev_d:
            dn_start[m] = True
        prev_u = tu
        prev_d = td
    done_u = np.zeros(1440, np.bool_)
    done_d = np.zeros(1440, np.bool_)
    tmp = np.zeros(4, np.int64)
    for i in range(n):
        m = (t[i] - day0) // 60000
        if m < 60:
            continue
        hu = up_start[m] and (not done_u[m]) and p[i] > Hm[m]
        hd = dn_start[m] and (not done_d[m]) and p[i] < Lm[m]
        if not (hu or hd):
            continue
        if hu:
            done_u[m] = True
        else:
            done_d[m] = True
        s = (t[i] - day0) // 1000
        j0 = i
        while j0 > 0 and (t[j0 - 1] - day0) // 1000 == s:
            j0 -= 1
        j1 = i
        while j1 + 1 < n and (t[j1 + 1] - day0) // 1000 == s:
            j1 += 1
        bn = 0
        sn = 0
        bv = 0.0
        sv = 0.0
        phi = p[j0]
        plo = p[j0]
        for j in range(j0, j1 + 1):
            if b[j]:
                bn += 1
                bv += v[j]
            else:
                sn += 1
                sv += v[j]
            if p[j] > phi:
                phi = p[j]
            if p[j] < plo:
                plo = p[j]
        tmp[:] = 0
        if hu:
            test_sec(bn, bv, sn, sv, tmp)
        else:
            test_sec(sn, sv, bn, bv, tmp)
        out[1] += 1
        out[2] += tmp[0]
        out[3] += tmp[1]
        out[4] += tmp[2]
        out[5] += tmp[3]
        if plo > 0 and (phi - plo) * 10000 >= 10 * plo:
            out[6] += 1
            if abs(p[j1] - p[j0]) * 2 < (phi - plo):
                out[7] += 1
        if j1 == j0:
            out[8] += 1
    out[0] = n
    # control over every second
    i = 0
    while i < n:
        s = (t[i] - day0) // 1000
        j = i
        bn = 0
        sn = 0
        bv = 0.0
        sv = 0.0
        while j < n and (t[j] - day0) // 1000 == s:
            if b[j]:
                bn += 1
                bv += v[j]
            else:
                sn += 1
                sv += v[j]
            j += 1
        for d in range(2):
            if d == 0:
                sa = bn
                sva = bv
                oa = sn
                ova = sv
            else:
                sa = sn
                sva = sv
                oa = bn
                ova = bv
            if sa > 0:
                out[9] += 1
                tmp[:] = 0
                test_sec(sa, sva, oa, ova, tmp)
                out[10] += tmp[0]
                out[11] += tmp[1]
                out[12] += tmp[2]
                out[13] += tmp[3]
        i = j
    # same-ms same-side groups
    i = 0
    while i < n:
        j = i
        while j < n and t[j] == t[i]:
            j += 1
        if j - i >= 3:
            for side in range(2):
                c = 0
                pmin = 1 << 62
                pmax = 0
                for k in range(i, j):
                    if (b[k] and side == 0) or ((not b[k]) and side == 1):
                        c += 1
                        if p[k] < pmin:
                            pmin = p[k]
                        if p[k] > pmax:
                            pmax = p[k]
                if c >= 3:
                    out[14] += 1
                    r = pmax - pmin
                    if r * 10000 >= 20 * pmin:
                        out[15] += 1
                    if g > 0:
                        if r >= 3 * g:
                            out[16] += 1
                        if r >= 5 * g:
                            out[17] += 1
                        if r >= 10 * g:
                            out[18] += 1
        i = j
    return out


def read(sym, d):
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


def part_a(out_dir, days, syms):
    w = csv.writer(open(f"{out_dir}/tape_blind_days.csv", "w", newline=""))
    w.writerow(["sym", "date", "tick_g", "tick_bps"] + COLS)
    for date in days:
        d = (dt.date.fromisoformat(date) - dt.date(1970, 1, 1)).days
        k = 0
        for s in syms:
            x = read(s, d)
            if x is None:
                continue
            t, p, v, bm = x
            g = int(gcd_steps(p))
            tb = g / float(np.median(p)) * 1e4 if g > 0 else 0.0
            o = kern(t, p, v, bm, d * et.DAY_MS, g)
            w.writerow([s, date, g, f"{tb:.4f}"] + [int(z) for z in o])
            k += 1
        print("A", date, k, flush=True)


# ───────────────────────────── part B ─────────────────────────────

ST = et.Store(ROOT25, ROOT26, keep=4)


def sec_arrays(T, B, V):
    if len(T) == 0:
        z = np.zeros(0)
        return z.astype(np.int64), z.astype(np.int64), z.astype(np.int64), z, z
    sec = T // 1000
    starts = np.concatenate(([0], np.flatnonzero(np.diff(sec)) + 1))
    n = np.diff(np.append(starts, len(T)))
    bn = np.add.reduceat(B.astype(np.int64), starts)
    bv = np.add.reduceat(np.where(B, V, 0.0), starts)
    sv = np.add.reduceat(np.where(B, 0.0, V), starts)
    return sec[starts], bn, n - bn, bv, sv


def ctrl(bn, sn, bv, sv, want):
    """Fractions over seconds that have >= 1 same-side row: [both, o25, o50, o100]; None when there is none."""
    sa, sva, oa, ova = (bn, bv, sn, sv) if want else (sn, sv, bn, bv)
    m = sa > 0
    if not m.any():
        return None
    sa, sva, oa, ova = sa[m], sva[m], oa[m], ova[m]
    return [float((oa > 0).mean()), float(((oa >= 3) & (ova * 4 >= sva)).mean()), float(((oa >= 3) & (ova * 2 >= sva)).mean()), float(((oa >= 3) & (ova >= sva)).mean())]


def prints_of(sym, prs, tag, out):
    """prs = [(side, notional, T, E, recv)] of one coin. Tape slice per (coin, hour of T)."""
    by_hour = {}
    for pr in prs:
        by_hour.setdefault(pr[2] // 3_600_000, []).append(pr)
    for h, lst in by_hour.items():
        a, b = h * 3_600_000 - 6000, (h + 1) * 3_600_000 + 1500
        T, P, V, B, okd = ST.span(sym, a, b)
        if len(T) == 0:
            continue
        sid, bn, sn, bv, sv = sec_arrays(T, B, V)
        cb, cs = ctrl(bn, sn, bv, sv, True), ctrl(bn, sn, bv, sv, False)
        for side, nt, t, e, rc in lst:
            want = side == "BUY"
            if not okd.get(t // et.DAY_MS, False):
                continue
            c = cb if want else cs
            if c is None:
                continue
            s = t // 1000
            j = int(np.searchsorted(sid, s))
            sa = on = 0
            sva = ova = 0.0
            if j < len(sid) and sid[j] == s:
                if want:
                    sa, sva, on, ova = int(bn[j]), float(bv[j]), int(sn[j]), float(sv[j])
                else:
                    sa, sva, on, ova = int(sn[j]), float(sv[j]), int(bn[j]), float(bv[j])
            k = int(np.searchsorted(T, t, "right")) - 1
            shift = None
            while k >= 0 and t - T[k] <= 5000:
                if B[k] == want:
                    shift = int(T[k] // 1000 != s)
                    break
                k -= 1
            out.append(dict(tag=tag, nt=nt, no_same=int(sa == 0), both=int(sa > 0 and on > 0), o25=int(sa > 0 and on >= 3 and ova * 4 >= sva), o50=int(sa > 0 and on >= 3 and ova * 2 >= sva),
                            o100=int(sa > 0 and on >= 3 and ova >= sva), shift=shift, c=c))


def summ(rs):
    if not rs:
        return dict(n=0)
    f = lambda a: round(float(np.mean(a)), 4)  # noqa: E731
    sh = [x["shift"] for x in rs if x["shift"] is not None]
    cc = np.array([x["c"] for x in rs])
    return dict(n=len(rs), no_same=f([x["no_same"] for x in rs]), both=f([x["both"] for x in rs]), o25=f([x["o25"] for x in rs]), o50=f([x["o50"] for x in rs]), o100=f([x["o100"] for x in rs]),
                bar_shift=f(sh) if sh else None, n_shift=len(sh), ctrl_both=round(float(cc[:, 0].mean()), 4), ctrl_o25=round(float(cc[:, 1].mean()), 4), ctrl_o50=round(float(cc[:, 2].mean()), 4), ctrl_o100=round(float(cc[:, 3].mean()), 4))


def part_b(out_dir, dirs, nh, seed, cap, cdl, cday, chours, csyms):
    import vlib  # noqa: E402
    allr = []
    for s in csyms.split(","):
        a = vlib.load(cdl, [(cday, int(h)) for h in chours.split(",")], s, "liquidations")
        if a is None:
            continue
        pr = list(zip(a["side"], a["filled_quantity"] * a["average_price"], a["trade_time"], a["event_time"], vlib.recv_ms(a)))
        prints_of(s, pr, "casc", allr)
        print("B casc", s, len(pr), flush=True)
    files = sorted({os.path.basename(f): f for dd in dirs.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values(), key=os.path.basename)
    files = [f for f in files if os.path.basename(f)[:10] < "2026-11-14"]
    random.Random(seed).shuffle(files)
    used = []
    for f in files[:nh]:
        h = os.path.basename(f)[:-8]
        used.append(h)
        tag = "old" if h < "2026-04-14" else "new"
        tb = pq.read_table(f, columns=["sym", "side", "trade_time", "event_time", "recv_ms", "notional"]).to_pydict()
        by = {}
        for i, s in enumerate(tb["sym"]):
            by.setdefault(s, []).append((tb["side"][i], tb["notional"][i], tb["trade_time"][i], tb["event_time"][i], tb["recv_ms"][i]))
        for s in sorted(by, key=lambda s: -len(by[s]))[:cap]:
            prints_of(s, by[s], tag, allr)
    res = {"hours": used}
    for tag in sorted({x["tag"] for x in allr}):
        sub = [x for x in allr if x["tag"] == tag]
        res[f"{tag} all"] = summ(sub)
        res[f"{tag} >=10k"] = summ([x for x in sub if x["nt"] >= 1e4])
        res[f"{tag} >=100k"] = summ([x for x in sub if x["nt"] >= 1e5])
    json.dump(res, open(f"{out_dir}/tape_blind_liq.json", "w"), indent=1)
    for k, v in res.items():
        if k != "hours":
            print(k, v, flush=True)


def main():
    out_dir, days, dirs, nh, seed, cap, cdl, cday, chours, csyms = sys.argv[1:11]
    syms = sorted(set(re.split(r"[,\s]+", open(C539).read().strip())))
    part_a(out_dir, days.split(","), syms)
    part_b(out_dir, dirs, int(nh), int(seed), int(cap), cdl, cday, chours, csyms)
    print("DONE")


if __name__ == "__main__":
    main()
