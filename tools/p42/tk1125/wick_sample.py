#!/usr/bin/env python3
"""TK-1125 first descriptive sample (seen data, NOT a trial, no engine): resting limits at k x MAD from a causal centre, on the Binance futures tape.

Object (owner): spikes with long wicks on high-NATR coins; limits spread by deviations, following the price; exit on the return; a return reaction gates the entry.
All definitions below are OURS (he named none): centre = EMA of the last price on a 100-ms grid, half-life 30 s (a constant-gain Kalman); d = 1.4826 x rolling median of |last - centre| over 300 s,
floored at 2 bps and one tick; quote of a 100-ms bin = centre / d of the bin BEFORE the previous one minus `lag` bins (lag 0: <= 0.1-0.2 s old, lag 2: 0.3-0.4 s old); level = centre -/+ k d rounded to the tick, k = 4 / 8 / 16.
Virtual fill (limit alone, line A) = the first print STRICTLY through the level while the previous print was not through (a resting order is filled for sure, whatever the queue; a touch is not counted).
Outcome by first passage from the fill, frozen at the fill: return = a print through the centre (exit by limit at the centre), continuation = a print at / beyond level -/+ k d (exit at that print), else 600 s time-out.
Reactions after the virtual fill (<= 60 s, before the outcome), all causal on the tape: turn = price retraced 25 % of (centre - running extreme) (the price-alone twin); decay = notional of the last 500 ms <= 25 % of its peak since
the 500 ms that ended at the fill; flip = with-us taker share of the notional of the last 1 s >= 60 %, >= 5 prints. Real entry of the gated ("virtual limits") variant = the first with-us taker print at >= reaction + L ms,
L = 2 / 4 / 230 / 1000 (taker), same exits; maker twin: a limit at the reaction print price, filled only by a later print through it (L = 4 ms).
Reverse (continuation) = at the first against-us taker print >= W s after the virtual fill (W = 1 / 5) while unresolved: enter WITH the move, take = the continuation level (limit), stop = the centre.
Day sample: 2026-06-01 .. 2026-11-13 (days >= 14.11.2026 are never opened); enriched = per month the 20 coin-days with the largest file size / the coin's median size (<= 2 per coin; a same-day pick, NOT a tradable selector),
control = 40 random coin-days. The tradable selector is the tag on each event: the range of the trailing 60 min (causal), in %.
Fees (model): env FEE_MK / FEE_TK, default Bybit VIP 3 maker 1.4 / taker 3.5 bps a side (В-269), side row VIP 0 2.0 / 5.5; no slippage beyond the exit print; exits are placed with no latency. One unit of notional per fill; overlapping k rungs are separate lines.

  srv: nice -n 19 /data/tk592/venv/bin/python wick_sample.py run <out dir> <deadline s>   |   ... agg <out dir>
"""
import datetime as dt
import json
import math
import os
import random
import sys
import time

import numba
import numpy as np
import pandas as pd

from ev_tape import DAY_MS, read_day_file

ROOT = "/data/p42-tk599/tick-store"
FIRST_DAY, LAST_DAY = "2026-06-01", "2026-11-13"
KS = (4.0, 8.0, 16.0)
LAGS = tuple(int(x) for x in os.environ.get("LAGS", "0,2").split(","))
SM = float(os.environ.get("STOP_MULT", "1"))   # continuation level = level -/+ SM x k d; 1e9 = no stop (time-out only)
LAT = np.array([2, 4, 230, 1000], np.int64)
BIN, HL, MADW, RNGW = 100, 300, 3000, 36000
NL = 4
NCOL = 36
RN = ("turn", "decay", "flip")
MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))   # default: Bybit VIP 3 (В-269); side row VIP 0 = 2.0 / 5.5
# columns: 0 side 1 k 2 lag 3 ti 4 PL 5 d bps 6 rng60 % 7 cls 8 exit_p 9 exit_dt 10 extreme 11 pW1 12 pW5 13..15 tR 16..27 ent[r][l] 28 target 29..31 pR 32..34 maker fill flag 35 stop level


@numba.njit(cache=True)
def scan(t, p, nv, tb, c, d, rng, t0, tick, side, k, lag, lat, sm, out):
    n = t.shape[0]
    nb = c.shape[0]
    nl = lat.shape[0]
    ne = 0
    i = 1
    ent = np.empty((3, nl))
    tR = np.empty(3)
    pR = np.empty(3)
    mk = np.empty(3)
    while i < n and ne < out.shape[0]:
        q = (t[i] - t0) // 100 - 1 - lag
        if q < 0 or q >= nb:
            i += 1
            continue
        cq = c[q]
        dq = d[q]
        if not (cq == cq and dq == dq):
            i += 1
            continue
        if side > 0:
            PL = math.floor((cq - k * dq) / tick + 1e-9) * tick
            hit = p[i] < PL - 0.5 * tick and p[i - 1] > PL - 0.5 * tick
        else:
            PL = math.ceil((cq + k * dq) / tick - 1e-9) * tick
            hit = p[i] > PL + 0.5 * tick and p[i - 1] < PL + 0.5 * tick
        if not hit or PL <= 0.0:
            i += 1
            continue
        ti = t[i]
        target = cq
        stop = PL - side * k * dq * sm
        ext = p[i]
        cls = 0
        exit_p = np.nan
        exit_dt = 0
        for r in range(3):
            tR[r] = np.nan
            pR[r] = np.nan
            mk[r] = 0.0
            for l in range(nl):
                ent[r, l] = np.nan
        pW1 = np.nan
        pW5 = np.nan
        a5 = i
        while a5 > 0 and t[a5 - 1] > ti - 500:
            a5 -= 1
        s5 = 0.0
        for x in range(a5, i + 1):
            s5 += nv[x]
        peak = s5
        a10 = i
        while a10 > 0 and t[a10 - 1] > ti - 1000:
            a10 -= 1
        sa = 0.0
        sb = 0.0
        cnt = 0
        for x in range(a10, i + 1):
            sa += nv[x]
            cnt += 1
            if (tb[x] and side > 0) or ((not tb[x]) and side < 0):
                sb += nv[x]
        j = i + 1
        while j < n:
            tj = t[j]
            pj = p[j]
            dtj = tj - ti
            with_us = (tb[j] and side > 0) or ((not tb[j]) and side < 0)
            if not with_us:
                if pW1 != pW1 and dtj >= 1000:
                    pW1 = pj
                if pW5 != pW5 and dtj >= 5000:
                    pW5 = pj
            for r in range(3):
                if tR[r] == tR[r]:
                    if with_us:
                        for l in range(nl):
                            if ent[r, l] != ent[r, l] and dtj >= tR[r] + lat[l]:
                                ent[r, l] = pj
                    if mk[r] == 0.0 and dtj >= tR[r] + 4 and side * (pj - pR[r]) < -0.5 * tick:
                        mk[r] = 1.0
            if side * (pj - stop) <= 0:
                cls = 2
                exit_p = pj
                exit_dt = dtj
                break
            if side * (pj - target) > 0.5 * tick:
                cls = 1
                exit_p = target
                exit_dt = dtj
                break
            if dtj > 600000:
                cls = 3
                exit_p = pj
                exit_dt = dtj
                break
            if side * (pj - ext) < 0:
                ext = pj
            while a5 < j and t[a5] <= tj - 500:
                s5 -= nv[a5]
                a5 += 1
            if dtj <= 60000 and tR[1] != tR[1] and dtj >= 500 and s5 <= 0.25 * peak:
                tR[1] = dtj
                pR[1] = pj
            s5 += nv[j]
            if s5 > peak:
                peak = s5
            while a10 < j and t[a10] <= tj - 1000:
                sa -= nv[a10]
                cnt -= 1
                if (tb[a10] and side > 0) or ((not tb[a10]) and side < 0):
                    sb -= nv[a10]
                a10 += 1
            sa += nv[j]
            cnt += 1
            if with_us:
                sb += nv[j]
            if dtj <= 60000:
                if tR[0] != tR[0] and side * (pj - ext) >= 0.25 * side * (target - ext):
                    tR[0] = dtj
                    pR[0] = pj
                if tR[2] != tR[2] and cnt >= 5 and sb >= 0.6 * sa:
                    tR[2] = dtj
                    pR[2] = pj
            j += 1
        if cls != 0:
            o = out[ne]
            o[0] = side
            o[1] = k
            o[2] = lag
            o[3] = ti
            o[4] = PL
            o[5] = dq / PL * 1e4
            o[6] = rng[q]
            o[7] = cls
            o[8] = exit_p
            o[9] = exit_dt
            o[10] = ext
            o[11] = pW1
            o[12] = pW5
            for r in range(3):
                o[13 + r] = tR[r]
                o[29 + r] = pR[r]
                o[32 + r] = mk[r]
                for l in range(nl):
                    o[16 + r * nl + l] = ent[r, l]
            o[28] = target
            o[35] = stop
            ne += 1
        i = j + 1
    return ne


def day_rows():
    """All coin-days of the window FIRST_DAY .. LAST_DAY with >= 60 days of the coin: (sym, date, size / the coin's median size, bytes)."""
    rows = []
    for sym in sorted(os.listdir(ROOT)):
        try:
            ents = [(e.name, e.stat().st_size) for e in os.scandir(os.path.join(ROOT, sym)) if e.name.endswith(".tk")]
        except OSError:
            continue
        if len(ents) < 60:
            continue
        med = float(np.median([s for _, s in ents]))
        for name, s in ents:
            date = name[len(sym) + 1:-3]
            if FIRST_DAY <= date <= LAST_DAY:
                rows.append((sym, date, s / med, s))
    return rows


def select(seed=1125):
    rnd = random.Random(seed)
    rows = day_rows()
    by_month = {}
    for r in rows:
        by_month.setdefault(r[1][:7], []).append(r)
    enr = []
    for mo in sorted(by_month):
        rs = sorted(by_month[mo], key=lambda r: -r[2])
        per, n = {}, 0
        for r in rs:
            if r[3] < 50_000 or per.get(r[0], 0) >= 2:
                continue
            per[r[0]] = per.get(r[0], 0) + 1
            enr.append(r + ("enr",))
            n += 1
            if n >= 20:
                break
    chosen = {(r[0], r[1]) for r in enr}
    pool = [r for r in rows if (r[0], r[1]) not in chosen and r[3] >= 20_000]
    ctl = [r + ("ctl",) for r in rnd.sample(pool, 40)]
    order = enr + ctl
    rnd.shuffle(order)
    return order, len(rows)


def prep_day(sym, date):
    """One coin-day -> dict(t, p, nv, tb, c, dev, rng, t0, tick, last) or None; the centre / deviation / trailing-range definitions of the header."""
    day = (dt.date.fromisoformat(date) - dt.date(1970, 1, 1)).days
    r = read_day_file(f"{ROOT}/{sym}/{sym}-{date}.tk", day)
    if r is None:
        return None
    t, pe8, nv, tb = r
    if len(t) < 5000:
        return None
    u = np.unique(pe8)
    if len(u) < 3:
        return None
    tick = float(np.gcd.reduce(np.diff(u))) / 1e8
    p = pe8.astype(np.float64) / 1e8
    t0 = day * DAY_MS
    nb = DAY_MS // BIN
    b = (t - t0) // BIN
    li = np.searchsorted(b, np.arange(nb), side="right") - 1
    last = np.where(li >= 0, p[np.maximum(li, 0)], np.nan)
    s = pd.Series(last)
    c = s.ewm(halflife=HL, adjust=False, ignore_na=True).mean()
    dev = (s - c).abs().rolling(MADW, min_periods=MADW).median().to_numpy() * 1.4826
    dev = np.maximum(dev, np.maximum(2e-4 * last, tick))
    rng = ((s.rolling(RNGW, min_periods=6000).max() / s.rolling(RNGW, min_periods=6000).min() - 1) * 100).to_numpy()
    return dict(t=t, p=p, nv=nv, tb=tb.astype(np.bool_), c=c.to_numpy(), dev=dev, rng=rng, t0=t0, tick=tick, last=last)


def process(sym, date, buf):
    d = prep_day(sym, date)
    if d is None:
        return None
    parts = []
    for lag in LAGS:
        for k in KS:
            for side in (1, -1):
                ne = scan(d["t"], d["p"], d["nv"], d["tb"], d["c"], d["dev"], d["rng"], d["t0"], d["tick"], side, k, lag, LAT, SM, buf)
                if ne:
                    parts.append(buf[:ne].copy())
    day_rng = (np.nanmax(d["last"]) / np.nanmin(d["last"]) - 1) * 100
    return (np.concatenate(parts) if parts else np.empty((0, NCOL))), len(d["t"]), d["tick"], day_rng


def run(out, deadline):
    t_start = time.time()
    order, npool = select()
    buf = np.empty((5000, NCOL))
    evs, meta = [], []
    log = open(os.path.join(out, "run.log"), "w")
    for n, (sym, date, ratio, size, grp) in enumerate(order):
        if time.time() - t_start > deadline:
            break
        t1 = time.time()
        r = process(sym, date, buf)
        if r is None:
            log.write(f"{sym} {date} {grp} skipped\n")
            continue
        ev, nt, tick, day_rng = r
        meta.append(dict(sym=sym, date=date, grp=grp, ratio=round(ratio, 2), ticks=nt, tick=tick, day_rng=round(float(day_rng), 1), events=len(ev)))
        idx = np.full((len(ev), 1), len(meta) - 1, np.float64)
        evs.append(np.hstack([ev, idx]))
        log.write(f"{n} {sym} {date} {grp} ratio {ratio:.1f} ticks {nt} range {day_rng:.0f} % events {len(ev)} {time.time() - t1:.1f} s\n")
        log.flush()
    E = np.concatenate(evs) if evs else np.empty((0, NCOL + 1))
    np.savez_compressed(os.path.join(out, "events.npz"), E=E)
    json.dump(dict(meta=meta, planned=len(order), pool=npool, wall=round(time.time() - t_start, 1)), open(os.path.join(out, "meta.json"), "w"))
    log.write(f"done {len(meta)} of {len(order)} coin-days, events {len(E)}, wall {time.time() - t_start:.0f} s\n")
    log.close()


HEAD = "| cut | n | wins n x bps | time-outs n x bps | stops n x bps | gross / trade | net / trade | net sum, bps |\n|---|---|---|---|---|---|---|---|\n"


def line(f, label, gross, cls, fee_w, fee_o):
    n = len(gross)
    if n == 0:
        f.write(f"| {label} | 0 | | | | | | |\n")
        return
    net = gross - np.where(cls == 1, fee_w, fee_o)

    def part(m):
        return f"{int(m.sum())} x {net[m].mean():+.1f}" if m.any() else "0"
    f.write(f"| {label} | {n} | {part(cls == 1)} | {part(cls == 3)} | {part(cls == 2)} | {gross.mean():+.1f} | {net.mean():+.1f} | {net.sum():+.0f} |\n")


def agg(out):
    E = np.load(os.path.join(out, "events.npz"))["E"]
    M = json.load(open(os.path.join(out, "meta.json")))
    meta = M["meta"]
    side, k, lag, PL, dbps, rng, cls = E[:, 0], E[:, 1], E[:, 2], E[:, 4], E[:, 5], E[:, 6], E[:, 7]
    exit_p, exit_dt, ext, target, stop = E[:, 8], E[:, 9], E[:, 10], E[:, 28], E[:, 35]
    cd = E[:, NCOL].astype(int)
    grp = np.array([m["grp"] for m in meta])[cd]
    month = np.array([m["date"][:7] for m in meta])[cd]
    gA = side * (exit_p - PL) / PL * 1e4
    rb = np.where(np.isnan(rng), -1, np.digitize(rng, [3, 10, 30]))
    RB = {-1: "range n/a (first 10 min)", 0: "range < 3 %", 1: "3-10 %", 2: "10-30 %", 3: ">= 30 %"}
    f = open(os.path.join(out, f"report-mk{MK:g}-tk{TK:g}.md"), "w")
    f.write(f"# TK-1125 wick sample (measured, seen data, descriptive; fees maker {MK:g} / taker {TK:g} bps)\n\ncoin-days done {len(meta)} of {M['planned']} planned (pool {M['pool']}), wall {M['wall']} s, events {len(E)}\n\n")
    for g in ("enr", "ctl"):
        ms = [m for m in meta if m["grp"] == g]
        if ms:
            f.write(f"- {g}: {len(ms)} coin-days, day range p50 {np.median([m['day_rng'] for m in ms]):.0f} %, p90 {np.percentile([m['day_rng'] for m in ms], 90):.0f} %, ticks p50 {int(np.median([m['ticks'] for m in ms]))}, "
                    f"by month {dict(sorted(pd.Series([m['date'][:7] for m in ms]).value_counts().items()))}\n")
    L0 = lag == 0
    f.write("\n## 1. Limit alone (A), quote lag 0, both sides, by trailing 60-min range x k\n\n" + HEAD)
    for kk in KS:
        for b in (-1, 0, 1, 2, 3):
            m = L0 & (k == kk) & (rb == b)
            line(f, f"k {kk:g} · {RB[b]}", gA[m], cls[m], 2 * MK, MK + TK)
        m = L0 & (k == kk)
        line(f, f"k {kk:g} · all", gA[m], cls[m], 2 * MK, MK + TK)
    f.write("\n## 1b. A by side (buy under = fade a fall, sell over = fade a rise), lag 0, all ranges\n\n" + HEAD)
    for kk in KS:
        for sd, nm in ((1, "buy under"), (-1, "sell over")):
            m = L0 & (k == kk) & (side == sd)
            line(f, f"k {kk:g} · {nm}", gA[m], cls[m], 2 * MK, MK + TK)
    f.write("\n## 2. A: quote lag 0 (<= 0.2 s old) against lag 2 (0.3-0.4 s old)\n\n" + HEAD)
    for kk in KS:
        for lg in LAGS:
            m = (lag == lg) & (k == kk)
            line(f, f"k {kk:g} · lag {lg}", gA[m], cls[m], 2 * MK, MK + TK)
    f.write("\n## 3. A: enriched against control coin-days, lag 0\n\n" + HEAD)
    for kk in KS:
        for g in ("enr", "ctl"):
            m = L0 & (k == kk) & (grp == g)
            line(f, f"k {kk:g} · {g}", gA[m], cls[m], 2 * MK, MK + TK)
    f.write("\n## 4. Limit alone against the reaction-gated real entry (virtual limits), lag 0; the same events; extra columns: virtual level -> real entry (bps), share of the return left\n\n")
    for b, nm in ((None, "all ranges"), (2, "range >= 10 %")):
        f.write(f"### {nm}\n\n| cut | n | wins n x bps | time-outs n x bps | stops n x bps | gross / trade | net / trade | net sum, bps | level -> entry, bps | return left, share |\n|---|---|---|---|---|---|---|---|---|---|\n")
        for kk in KS:
            m0 = L0 & (k == kk) & ((rb >= b) if b is not None else True)
            n0 = int(m0.sum())
            if n0 == 0:
                continue
            netA = gA[m0] - np.where(cls[m0] == 1, 2 * MK, MK + TK)
            f.write(f"| k {kk:g} · A limit alone | {n0} | {int((cls[m0] == 1).sum())} | {int((cls[m0] == 3).sum())} | {int((cls[m0] == 2).sum())} | {gA[m0].mean():+.1f} | {netA.mean():+.1f} | {netA.sum():+.0f} | 0 | 1.00 |\n")
            for r in range(3):
                for l in range(NL):
                    e = E[:, 16 + r * NL + l]
                    m = m0 & ~np.isnan(e)
                    if not m.any():
                        continue
                    g = side[m] * (exit_p[m] - e[m]) / e[m] * 1e4
                    net = g - np.where(cls[m] == 1, TK + MK, 2 * TK)
                    slip = side[m] * (e[m] - PL[m]) / PL[m] * 1e4
                    left = side[m] * (target[m] - e[m]) / (side[m] * (target[m] - PL[m]))
                    c_ = cls[m]

                    def part(mm):
                        return f"{int(mm.sum())} x {net[mm].mean():+.1f}" if mm.any() else "0"
                    f.write(f"| k {kk:g} · {RN[r]} + {int(LAT[l])} ms taker | {int(m.sum())} | {part(c_ == 1)} | {part(c_ == 3)} | {part(c_ == 2)} | {g.mean():+.1f} | {net.mean():+.1f} | {net.sum():+.0f} | {slip.mean():+.1f} | {left.mean():.2f} |\n")
                pr = E[:, 29 + r]
                m = m0 & (E[:, 32 + r] == 1)
                if m.any():
                    g = side[m] * (exit_p[m] - pr[m]) / pr[m] * 1e4
                    net = g - np.where(cls[m] == 1, 2 * MK, MK + TK)
                    slip = side[m] * (pr[m] - PL[m]) / PL[m] * 1e4
                    left = side[m] * (target[m] - pr[m]) / (side[m] * (target[m] - PL[m]))
                    c_ = cls[m]

                    def part(mm):
                        return f"{int(mm.sum())} x {net[mm].mean():+.1f}" if mm.any() else "0"
                    f.write(f"| k {kk:g} · {RN[r]} + 4 ms maker (through) | {int(m.sum())} | {part(c_ == 1)} | {part(c_ == 3)} | {part(c_ == 2)} | {g.mean():+.1f} | {net.mean():+.1f} | {net.sum():+.0f} | {slip.mean():+.1f} | {left.mean():.2f} |\n")
        f.write("\n")
    f.write("## 5. One count, two strategies: W s after the virtual fill, still unresolved — reaction seen / not seen by W; fade (taker here, exits as A) against reverse (taker with the move, take = continuation level by limit, stop = centre)\n\n"
            "| cut | n | return share | continuation share | fade net / trade | fade net sum | reverse net / trade | reverse net sum |\n|---|---|---|---|---|---|---|---|\n")
    for kk in KS:
        for W, col in ((1, 11), (5, 12)):
            pw = E[:, col]
            base = L0 & (k == kk) & ~np.isnan(pw)
            cuts = [("all unresolved", base)]
            for r in range(3):
                seen = E[:, 13 + r] <= W * 1000
                cuts.append((f"{RN[r]} seen", base & seen))
                cuts.append((f"{RN[r]} not seen", base & ~seen))
            for nm, m in cuts:
                if not m.any():
                    continue
                gf = side[m] * (exit_p[m] - pw[m]) / pw[m] * 1e4
                nf = gf - np.where(cls[m] == 1, TK + MK, 2 * TK)
                xr = np.where(cls[m] == 2, stop[m], exit_p[m])
                gr = -side[m] * (xr - pw[m]) / pw[m] * 1e4
                nr = gr - np.where(cls[m] == 2, TK + MK, 2 * TK)
                f.write(f"| k {kk:g} · W {W} s · {nm} | {int(m.sum())} | {(cls[m] == 1).mean():.2f} | {(cls[m] == 2).mean():.2f} | {nf.mean():+.1f} | {nf.sum():+.0f} | {nr.mean():+.1f} | {nr.sum():+.0f} |\n")
    f.write("\n## 6. How fast the outcome comes (A, lag 0): share of returns / continuations resolved within\n\n| cut | n | <= 2 ms | <= 4 ms | <= 100 ms | <= 230 ms | <= 1 s | <= 10 s | <= 60 s |\n|---|---|---|---|---|---|---|---|---|\n")
    for kk in KS:
        for cc, nm in ((1, "return"), (2, "continuation")):
            m = L0 & (k == kk) & (cls == cc)
            if m.any():
                f.write(f"| k {kk:g} · {nm} | {int(m.sum())} | " + " | ".join(f"{(exit_dt[m] <= x).mean():.2f}" for x in (2, 4, 100, 230, 1000, 10000, 60000)) + " |\n")
    f.write("\n## 6b. Time from the virtual fill to the reaction (lag 0, events where it fired): share within\n\n| cut | fired of n | <= 4 ms | <= 100 ms | <= 230 ms | <= 1 s | <= 10 s |\n|---|---|---|---|---|---|---|\n")
    for kk in KS:
        m0 = L0 & (k == kk)
        for r in range(3):
            tr = E[m0, 13 + r]
            ok = ~np.isnan(tr)
            if ok.any():
                f.write(f"| k {kk:g} · {RN[r]} | {int(ok.sum())} of {int(m0.sum())} | " + " | ".join(f"{(tr[ok] <= x).mean():.2f}" for x in (4, 100, 230, 1000, 10000)) + " |\n")
    f.write("\n## 7. How far through the level the price goes before the outcome (A, lag 0), in units of the level distance k d, and d in bps\n\n| cut | n | d bps p50 | level distance bps p50 | overshoot / (k d): mean | p50 | p90 | share >= 0.5 |\n|---|---|---|---|---|---|---|---|\n")
    for kk in KS:
        m = L0 & (k == kk)
        if m.any():
            ov = side[m] * (PL[m] - ext[m]) / PL[m] * 1e4 / (kk * dbps[m])
            f.write(f"| k {kk:g} | {int(m.sum())} | {np.median(dbps[m]):.1f} | {np.median(kk * dbps[m]):.0f} | {ov.mean():.2f} | {np.median(ov):.2f} | {np.percentile(ov, 90):.2f} | {(ov >= 0.5).mean():.2f} |\n")
    f.write("\n## 8. By month (lag 0): A net sum (n) · flip + 4 ms taker net sum (n) · decay + 4 ms taker net sum (n)\n\n| month | " + " | ".join(f"k {kk:g}: A" + f" | k {kk:g}: flip 4 ms | k {kk:g}: decay 4 ms" for kk in KS) + " |\n|---|" + "---|" * 9 + "\n")
    for mo in sorted(set(month)):
        cells = []
        for kk in KS:
            m = L0 & (k == kk) & (month == mo)
            netA = gA[m] - np.where(cls[m] == 1, 2 * MK, MK + TK)
            cells.append(f"{netA.sum():+.0f} ({int(m.sum())})")
            for r in (2, 1):
                e = E[:, 16 + r * NL + 1]
                mm = m & ~np.isnan(e)
                net = side[mm] * (exit_p[mm] - e[mm]) / e[mm] * 1e4 - np.where(cls[mm] == 1, TK + MK, 2 * TK)
                cells.append(f"{net.sum():+.0f} ({int(mm.sum())})")
        f.write(f"| {mo} | " + " | ".join(cells) + " |\n")
    f.write("\n## 9. Concentration by coin-day (A, lag 0)\n\n| k | coin-days with events | positive | net sum | best 5 coin-days | worst 5 coin-days | events / coin-day mean | net bps / coin-day mean |\n|---|---|---|---|---|---|---|---|\n")
    for kk in KS:
        m = L0 & (k == kk)
        netA = gA[m] - np.where(cls[m] == 1, 2 * MK, MK + TK)
        s = pd.Series(netA).groupby(cd[m]).sum().sort_values()
        cn = pd.Series(netA).groupby(cd[m]).count()
        if len(s):
            f.write(f"| {kk:g} | {len(s)} | {int((s > 0).sum())} | {s.sum():+.0f} | {s.tail(5).sum():+.0f} | {s.head(5).sum():+.0f} | {cn.mean():.0f} | {s.mean():+.0f} |\n")
    f.close()


if __name__ == "__main__":
    if sys.argv[1] == "run":
        run(sys.argv[2], float(sys.argv[3]))
    agg(sys.argv[2])
