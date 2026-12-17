#!/usr/bin/env python3
"""TK-1125 pass 2 (seen data, descriptive, NOT a trial, no engine): resting limits under falls / over rises, NO stop, exit by a limit at the centre ARMED at fill + L ms.

Same definitions as `wick_sample.py` (centre = EMA half-life 30 s on a 100-ms grid, d = 1.4826 x rolling median |last - centre| over 300 s, level = centre -/+ k d, k = 4 / 8 / 16, quote <= 0.1-0.2 s old;
virtual fill = the first print STRICTLY through the level after a print not through it; one fill per rung (side, k) at a time AT THE FIRST-PASSAGE (L 0) OUTCOME: the next fill is looked for after the L 0 exit — as pass 1, so the fills
are the same events. THE STACK: a position of a later latency (L 4 ms) can still be open then, so on the L 4 ms line the same rung is refilled while its earlier position is open (pass 4, cell D on set a: 698 of 4 368 fills,
up to 146 positions at once on one coin-day; turbo-critic reading of pass 4, 17.12.2026). `rearm` = the latency index whose exit re-arms the rung: 0 = the first-passage outcome (this stack, the default, pass 1 - 4), 2 = the outcome of
L 4 ms + L, the next fill is looked for at the first print later than the exit print + L ms = one position per rung at the latency of the line (pass 5; `pass5.py`). All definitions are OURS; the owner named none. Data: 2026-06-01 .. 2026-11-13 only (days from 14.11.2026 are never opened).

Per fill, for each latency L in (0, 2, 4, 230) ms (L = 0 is the old instant reading = first passage; the owner's base 4 ms, 2 ms «нормально если в колокации», 230 ms ours):
  exit = a sell (buy fills) / buy (sell fills) limit at the centre frozen at the fill, ARMED at fill + L, filled by the first print STRICTLY through it with dt > L (a print at dt <= L cannot fill it); price = the centre, maker.
  Assumption (not a measurement): if the last print at or before fill + L is already through the centre the order is marketable -> exit taker fee, the price and time stay the later print through it (flag `taker`).
  No hard stop (assumption, the owner named none); time-out = the first print later than 600 s -> exit at that print, taker; a fill still open at the day end is KEPT, class 4, marked to the last print of the day, taker.
  Farthest print against us before the exit (ext) per L.
Capacity in $ (quote notional of the prints; the queue ahead of us is not seen, so these are upper bounds of what the level could absorb):
  capT = notional STRICTLY through the level in the contiguous sweep from the fill print (prints at or through the level, <= 600 s); capA = the same + the notional printed AT the level (the sweep and the prints at the
  level just before it); capA4 / capA230 = at-or-through notional within 4 / 230 ms of the fill print; capX(L) = at-or-through-the-centre notional in the 230 ms after the exit print (the exit side).
Time-shift twin (null of the exit machinery, no wick context): the same fill replayed 3600 s later (3600 s earlier if later runs out of the day), entry = the print at that time (maker), target the same distance in bps, same exits.

  srv: nice -n 19 /data/tk592/venv/bin/python wick_armed.py run <out dir> <shard> <nshards> <deadline s>   |   ... agg <out dir>
"""
import glob
import json
import math
import os
import random
import sys
import time

import numba
import numpy as np
import pandas as pd

import wick_sample as ws

LATS = np.array([0, 2, 4, 230], np.int64)
NLA = 4
KS = ws.KS
TIMEOUT = 600_000
NCOL = 36          # 0 side 1 k 2 ti 3 PL 4 d bps 5 rng60 6 target 7 capT 8 capA 9 capA4 10 capA230 11 sweep ms | per l (x4) at 12 + 6 l: cls, exit_p, exit_dt, taker, ext, capX
NTW = 18           # 0 entry price 1 shift sign | per l (x4) at 2 + 4 l: cls, exit_p, exit_dt, taker
SHIFT = 3_600_000
MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))
MAXEV = 20000


@numba.njit(cache=True)
def armed(t, p, i, target, side, tick, lat, res):
    """Forward from the entry print i. res[l] = cls (1 target, 3 time-out, 4 open at the day end), exit_p, exit_dt, taker flag, ext, exit index. Returns the index where L = 0 resolved (n if never)."""
    n = t.shape[0]
    nl = lat.shape[0]
    ti = t[i]
    parm = np.empty(nl)
    for l in range(nl):
        res[l, 0] = 0.0
        res[l, 1] = np.nan
        res[l, 2] = 0.0
        res[l, 3] = 0.0
        res[l, 4] = p[i]
        res[l, 5] = -1.0
        parm[l] = p[i]
    done = 0
    j0 = n
    j = i + 1
    while j < n and done < nl:
        tj = t[j]
        pj = p[j]
        dtj = tj - ti
        for l in range(nl):
            if res[l, 0] != 0.0:
                continue
            ok = dtj > lat[l] or lat[l] == 0
            if ok and side * (pj - target) > 0.5 * tick:
                res[l, 0] = 1.0
                res[l, 1] = target
                res[l, 2] = dtj
                if side * (parm[l] - target) > 0.5 * tick:
                    res[l, 3] = 1.0
                res[l, 5] = j
                done += 1
                if l == 0:
                    j0 = j
                continue
            if dtj > 600000:
                res[l, 0] = 3.0
                res[l, 1] = pj
                res[l, 2] = dtj
                res[l, 5] = j
                done += 1
                if l == 0:
                    j0 = j
                continue
            if side * (pj - res[l, 4]) < 0:
                res[l, 4] = pj
            if not ok:
                parm[l] = pj
        j += 1
    for l in range(nl):
        if res[l, 0] == 0.0:
            res[l, 0] = 4.0
            res[l, 1] = p[n - 1]
            res[l, 2] = t[n - 1] - ti
            res[l, 5] = n - 1
    return j0


@numba.njit(cache=True)
def scan_armed(t, p, nv, c, d, rng, t0, tick, side, k, lat, out, tw, rearm):
    n = t.shape[0]
    nb = c.shape[0]
    nl = lat.shape[0]
    res = np.empty((nl, 7))
    res2 = np.empty((nl, 7))
    ne = 0
    i = 1
    while i < n and ne < out.shape[0]:
        q = (t[i] - t0) // 100 - 1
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
        j0 = armed(t, p, i, target, side, tick, lat, res)
        # capacity at the level: at-level prints just before the fill + the contiguous at-or-through run from the fill print (<= 600 s)
        capT = 0.0
        capA = 0.0
        capA4 = 0.0
        capA230 = 0.0
        x = i - 1
        while x >= 0 and abs(p[x] - PL) <= 0.5 * tick:
            capA += nv[x]
            x -= 1
        x = i
        while x < n and t[x] - ti <= 600000 and side * (PL - p[x]) >= -0.5 * tick:
            v = nv[x]
            capA += v
            if side * (PL - p[x]) > 0.5 * tick:
                capT += v
            dx = t[x] - ti
            if dx <= 4:
                capA4 += v
            if dx <= 230:
                capA230 += v
            x += 1
        sweep = t[x - 1] - ti
        # capacity at the exit: at-or-through-the-centre notional within 230 ms of the exit print, contiguous
        for l in range(nl):
            res[l, 6] = np.nan
            if res[l, 0] == 1.0:
                jx = int(res[l, 5])
                cx = 0.0
                y = jx
                while y < n and t[y] - t[jx] <= 230 and side * (p[y] - target) >= -0.5 * tick:
                    cx += nv[y]
                    y += 1
                res[l, 6] = cx
        o = out[ne]
        o[0] = side
        o[1] = k
        o[2] = ti
        o[3] = PL
        o[4] = dq / PL * 1e4
        o[5] = rng[q]
        o[6] = target
        o[7] = capT
        o[8] = capA
        o[9] = capA4
        o[10] = capA230
        o[11] = sweep
        for l in range(nl):
            for m in range(5):
                o[12 + 6 * l + m] = res[l, m]
            o[12 + 6 * l + 5] = res[l, 6]
        # time-shift twin
        w = tw[ne]
        for m in range(w.shape[0]):
            w[m] = np.nan
        sgn = 1.0
        idx = np.searchsorted(t, ti + SHIFT)
        if idx >= n - 1:
            sgn = -1.0
            idx = np.searchsorted(t, ti - SHIFT)
        tgt_t = ti + SHIFT * sgn
        if idx > 0 and idx < n - 1 and abs(t[idx] - tgt_t) <= 60000:
            e = p[idx]
            dfrac = side * (target - PL) / PL
            armed(t, p, idx, e * (1.0 + side * dfrac), side, tick, lat, res2)
            w[0] = e
            w[1] = sgn
            for l in range(nl):
                for m in range(4):
                    w[2 + 4 * l + m] = res2[l, m]
        ne += 1
        if rearm == 0:
            i = j0 + 1
        else:
            jx = int(res[rearm, 5])                          # exit print of the latency `rearm`; the rung re-arms L ms after it (the bot learns of the exit L ms late)
            i = np.searchsorted(t, t[jx] + lat[rearm], side="right")
    return ne


def select_new(seed=1126, per_month=(27, 27, 27, 27, 26, 26)):
    """160 new random coin-days: month-stratified (27 / 27 / 27 / 27 / 26 / 26), uniform within the month, not in the 160 of pass 1, bytes >= 20 000."""
    old, _ = ws.select()
    seen = {(r[0], r[1]) for r in old}
    rows = [r for r in ws.day_rows() if (r[0], r[1]) not in seen and r[3] >= 20_000]
    by = {}
    for r in rows:
        by.setdefault(r[1][:7], []).append(r)
    rnd = random.Random(seed)
    new = []
    for mo, q in zip(sorted(by), per_month):
        new += [r + ("new",) for r in rnd.sample(by[mo], q)]
    rnd.shuffle(new)
    return old, new


def x_block(x, n):
    """extra() output as an (n, m) float block; a coin-day with no fills (n = 0) keeps its width (`reshape(0, -1)` is an error in numpy; pass 4 hit it on coin-days with no in-state minute)."""
    x = np.asarray(x, np.float64)
    return x.reshape(n, x.shape[1]) if x.ndim == 2 else x.reshape(n, -1)


def run(out, shard, nsh, deadline, rows=None, extra=None):
    """rows = the coin-day list (sym, date, ratio, bytes, group); default = pass 2's 159 + 160. extra(day dict, events) -> (n events, m) array saved beside E as X (TK-1125 un-picked count)."""
    t_start = time.time()
    if rows is None:
        old, new = select_new()
        rows = old + new
    order = [r for r in rows]
    # interleave old / new across shards by position in the joint list
    order = order[shard::nsh]
    buf = np.empty((MAXEV, NCOL))
    tbuf = np.empty((MAXEV, NTW))
    evs, tws, xs, meta = [], [], [], []
    log = open(os.path.join(out, f"run-{shard}.log"), "w")
    for n, (sym, date, ratio, size, grp) in enumerate(order):
        if time.time() - t_start > deadline:
            break
        t1 = time.time()
        d = ws.prep_day(sym, date)
        if d is None:
            log.write(f"{sym} {date} {grp} skipped\n")
            continue
        parts, tparts, capped = [], [], 0
        for k in KS:
            for side in (1, -1):
                ne = scan_armed(d["t"], d["p"], d["nv"], d["c"], d["dev"], d["rng"], d["t0"], d["tick"], side, k, LATS, buf, tbuf, 0)
                if ne >= MAXEV:
                    capped += 1
                if ne:
                    parts.append(buf[:ne].copy())
                    tparts.append(tbuf[:ne].copy())
        ev = np.concatenate(parts) if parts else np.empty((0, NCOL))
        tw = np.concatenate(tparts) if tparts else np.empty((0, NTW))
        rng = d["rng"]
        hrs = {f"h{x}": round(float(np.nansum(rng >= x)) / 36000.0, 3) for x in (3, 10, 30)}
        last = d["last"]
        meta.append(dict(sym=sym, date=date, grp=grp, ratio=round(ratio, 2), ticks=len(d["t"]), tick=d["tick"], capped=capped,
                         day_rng=round(float((np.nanmax(last) / np.nanmin(last) - 1) * 100), 1), events=len(ev), **hrs))
        evs.append(np.hstack([ev, np.full((len(ev), 1), len(meta) - 1, np.float64)]))
        tws.append(tw)
        if extra is not None:
            xs.append(x_block(extra(d, ev), len(ev)))
        log.write(f"{n} {sym} {date} {grp} ticks {len(d['t'])} events {len(ev)} capped {capped} {time.time() - t1:.1f} s\n")
        log.flush()
    E = np.concatenate(evs) if evs else np.empty((0, NCOL + 1))
    T = np.concatenate(tws) if tws else np.empty((0, NTW))
    if extra is not None:
        X = np.concatenate(xs) if xs else np.empty((0, 1))
        np.savez_compressed(os.path.join(out, f"events-{shard}.npz"), E=E, T=T, X=X)
    else:
        np.savez_compressed(os.path.join(out, f"events-{shard}.npz"), E=E, T=T)
    json.dump(dict(meta=meta, planned=len(order), wall=round(time.time() - t_start, 1)), open(os.path.join(out, f"meta-{shard}.json"), "w"))
    log.write(f"done {len(meta)} of {len(order)} coin-days, events {len(E)}, wall {time.time() - t_start:.0f} s\n")
    log.close()


def load_all(out):
    Es, Ts, meta, planned, wall = [], [], [], 0, 0.0
    for f in sorted(glob.glob(os.path.join(out, "events-*.npz"))):
        z = np.load(f)
        m = json.load(open(f.replace("events-", "meta-").replace(".npz", ".json")))
        E, T = z["E"].copy(), z["T"]
        E[:, NCOL] += len(meta)
        Es.append(E)
        Ts.append(T)
        meta += m["meta"]
        planned += m["planned"]
        wall = max(wall, m["wall"])
    return np.concatenate(Es), np.concatenate(Ts), meta, planned, wall


def outcome(E, l, mk=None, tk=None):
    """gross, net (bps), class, D (target distance bps) for latency index l."""
    mk = MK if mk is None else mk
    tk = TK if tk is None else tk
    side, PL, target = E[:, 0], E[:, 3], E[:, 6]
    cls, xp, tkr = E[:, 12 + 6 * l], E[:, 13 + 6 * l], E[:, 15 + 6 * l]
    D = side * (target - PL) / PL * 1e4
    gross = np.where(cls == 1, D, side * (xp - PL) / PL * 1e4)
    fee = np.where(cls == 1, mk + np.where(tkr == 1, tk, mk), mk + tk)
    return gross, gross - fee, cls, D


def last10(E, cd, L):
    """Return share of the last 10 resolved fills of the rung (coin-day, k, side) as the bot could know it at the fill: only outcomes with end + L < fill time, and a return counts
    only when the first-passage return came LATER than L (a same-ms or within-L return is not a return the bot could take)."""
    side, k, ti = E[:, 0], E[:, 1], E[:, 2]
    cls0, dt0 = E[:, 12], E[:, 14]
    r10 = np.full(len(E), np.nan)
    key = cd.astype(np.int64) * 10 + (k == 8) * 1 + (k == 16) * 2 + (side < 0) * 100000000
    order = np.argsort(key, kind="stable")
    ks = key[order]
    cut = np.flatnonzero(np.diff(ks)) + 1
    for grp in np.split(order, cut):
        g = grp[np.argsort(ti[grp], kind="stable")]
        res_ok = (cls0[g] == 1) | (cls0[g] == 3)
        end = ti[g] + dt0[g]
        succ = ((cls0[g] == 1) & (dt0[g] > L)).astype(float)
        eo = np.argsort(end[res_ok])
        end_s = end[res_ok][eo]
        cs = np.concatenate([[0.0], np.cumsum(succ[res_ok][eo])])
        cnt = np.searchsorted(end_s + L, ti[g], side="left")
        ok = cnt >= 10
        r10[g[ok]] = (cs[cnt[ok]] - cs[cnt[ok] - 10]) / 10
    return r10


def agg(out):
    E, T, meta, planned, wall = load_all(out)
    cd = E[:, NCOL].astype(int)
    side, k, ti, PL, dbps, rng, target = E[:, 0], E[:, 1], E[:, 2], E[:, 3], E[:, 4], E[:, 5], E[:, 6]
    grp = np.array([m["grp"] for m in meta])[cd]
    month = np.array([m["date"][:7] for m in meta])[cd]
    gset = np.where(grp == "new", "new", "old")
    months = sorted(set(m["date"][:7] for m in meta))
    f = open(os.path.join(out, f"armed-mk{MK:g}-tk{TK:g}.md"), "w")
    W = f.write
    nd = {g: sum((m["grp"] == "new") == (g == "new") for m in meta) for g in ("old", "new")}
    W(f"# TK-1125 pass 2: resting limits, no stop, exit armed at fill + L (measured, seen data, descriptive; fees maker {MK:g} / taker {TK:g} bps a side)\n\n"
      f"coin-days done {len(meta)} of {planned} planned (old set of pass 1: {nd['old']}, new random set: {nd['new']}), wall {wall:.0f} s, fills {len(E)}; "
      f"coin-days that hit the per-call event cap: {sum(m['capped'] > 0 for m in meta)}\n\n"
      "Assumptions (not measurements): no hard stop; time-out 600 s then taker at the next print; open at the day end = marked to the last print, taker; "
      "exit limit marketable at arm time (last print already through the centre) pays taker; one fill per rung (side, k) at a time; "
      "capacity = notional printed in the sweep, the queue ahead of us not seen; size has no market impact. Vessels: wins = exit at the centre; small = other exits with net > −D; big = net ≤ −D "
      "(D = the fill's own distance level → centre, bps).\n\n")
    LN = {0: "L 0 (instant, old first passage)", 1: "L 2 ms", 2: "L 4 ms", 3: "L 230 ms"}
    SN = {1: "buy under", -1: "sell over"}

    def vrow(label, m, l):
        gross, net, cls, D = outcome(E, l)
        if not m.any():
            return f"| {label} | 0 |" + " |" * 10 + "\n"
        w = m & (cls == 1)
        big = m & (cls != 1) & (net <= -D)
        sm = m & (cls != 1) & (net > -D)
        tkn = int((m & (cls == 1) & (E[:, 15 + 6 * l] == 1)).sum())
        g = pd.Series(net[m]).groupby(cd[m]).sum()

        def part(x):
            return f"{int(x.sum())} x {net[x].mean():+.1f}" if x.any() else "0"
        return (f"| {label} | {int(m.sum())} | {part(w)} | {part(sm)} | {part(big)} | {net[m].mean():+.1f} | {net[m].sum():+.0f} | {net[m].min():+.0f} | {tkn} | {int((m & (cls == 4)).sum())} | "
                f"{int((g > 0).sum())} of {len(g)} |\n")
    VH = "| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |\n|" + "---|" * 11 + "\n"

    W("## 0. Reconciliation of the first-passage line (L 0) with pass 1 is in `recon.md`\n\n")
    W(f"## 1. The four vessels per depth, side and latency (all {len(meta)} coin-days)\n\n" + VH)
    for kk in KS:
        for sd in (1, -1):
            for l in (0, 1, 2, 3):
                W(vrow(f"k {kk:g} · {SN[sd]} · {LN[l]}", (k == kk) & (side == sd), l))
    W("\n## 2. Old set (pass 1's 160) against new random set (160), buy under and sell over, L 4 ms and L 230 ms\n\n" + VH)
    for kk in KS:
        for sd in (1, -1):
            for g in ("old", "new"):
                for l in (2, 3):
                    W(vrow(f"k {kk:g} · {SN[sd]} · {g} · {LN[l]}", (k == kk) & (side == sd) & (gset == g), l))
    W("\n## 3. By month: net sum bps (fills) — L 4 ms | L 230 ms; months with a positive net sum in the last column\n\n| cut | " + " | ".join(months) + " | positive months L 4 / L 230 |\n|" + "---|" * (len(months) + 2) + "\n")
    for kk in KS:
        for sd in (1, -1):
            for g in ("all", "old", "new"):
                cells, pos = [], [0, 0]
                for mo in months:
                    m = (k == kk) & (side == sd) & (month == mo) & ((gset == g) | (g == "all"))
                    c = []
                    for ci, l in enumerate((2, 3)):
                        net = outcome(E, l)[1]
                        s = net[m].sum()
                        pos[ci] += int(m.any() and s > 0)
                        c.append(f"{s:+.0f}")
                    cells.append(f"{c[0]} / {c[1]} ({int(m.sum())})")
                W(f"| k {kk:g} · {SN[sd]} · {g} | " + " | ".join(cells) + f" | {pos[0]} / {pos[1]} of {len(months)} |\n")
    W("\n## 4. Capacity in $ per fill (notional of the prints; upper bounds, the queue is not seen)\n\n"
      "| cut | fills | capT p50 | capT mean | capA p10 | capA p50 | capA p90 | capA mean | capA >= $100 | >= $1k | >= $10k | >= $100k | capA230 p50 | capX (L 4 ms, wins) p50 | capX p10 | sweep ms p50 |\n|" + "---|" * 16 + "\n")
    for kk in KS:
        for sd in (1, -1):
            m = (k == kk) & (side == sd)
            if not m.any():
                continue
            a, tt, a230, sw = E[m, 8], E[m, 7], E[m, 10], E[m, 11]
            cx = E[m, 12 + 6 * 2 + 5]
            cx = cx[~np.isnan(cx)]
            W(f"| k {kk:g} · {SN[sd]} | {int(m.sum())} | {np.median(tt):,.0f} | {tt.mean():,.0f} | {np.percentile(a, 10):,.0f} | {np.median(a):,.0f} | {np.percentile(a, 90):,.0f} | {a.mean():,.0f} | "
              + " | ".join(f"{(a >= x).mean():.2f}" for x in (1e2, 1e3, 1e4, 1e5)) + f" | {np.median(a230):,.0f} | {np.median(cx) if len(cx) else float('nan'):,.0f} | {np.percentile(cx, 10) if len(cx) else float('nan'):,.0f} | {np.median(sw):.0f} |\n")
    W("\n## 5. Money at a size (модель; net bps x size / 1e4; L 4 ms; no impact, no queue; sums over the sample). Line A: size = min(X, capA) — only the entry capacity limits the size, the exit always completes (optimistic for the exit). "
      "Line B: size = min(X, capA, capX) for exits at the centre — the part of a win that the exit capacity cannot take is dropped, losses stay in full (pessimistic). The truth lies between A and B.\n\n"
      "| cut | fills | A at X = 1k | A at 10k | A at 100k | A at full capA | B at 1k | B at 10k | B at 100k | A per fill at 10k | A per coin-day at 10k (old set) | A per coin-day at 10k (new set) | A positive months at 10k | share of wins whose capX >= min(10k, capA) |\n|" + "---|" * 14 + "\n")
    gross, net, cls, D = outcome(E, 2)
    cxl = E[:, 12 + 6 * 2 + 5]
    for kk in KS:
        for sd in (1, -1):
            m = (k == kk) & (side == sd)
            if not m.any():
                continue
            A, B = {}, {}
            for X in (1e3, 1e4, 1e5, 1e18):
                sa = np.minimum(X, E[:, 8])
                A[X] = net * sa / 1e4
                B[X] = net * np.minimum(sa, np.where(cls == 1, np.nan_to_num(cxl, nan=0.0), 1e18)) / 1e4
            pm = sum(A[1e4][m & (month == mo)].sum() > 0 for mo in months)
            wv = m & (cls == 1)
            sh = (np.nan_to_num(cxl[wv], nan=0.0) >= np.minimum(1e4, E[wv, 8])).mean() if wv.any() else float("nan")
            W(f"| k {kk:g} · {SN[sd]} | {int(m.sum())} | {A[1e3][m].sum():+,.0f} | {A[1e4][m].sum():+,.0f} | {A[1e5][m].sum():+,.0f} | {A[1e18][m].sum():+,.0f} | {B[1e3][m].sum():+,.0f} | {B[1e4][m].sum():+,.0f} | {B[1e5][m].sum():+,.0f} | "
              f"{A[1e4][m].mean():+.2f} | {A[1e4][m & (gset == 'old')].sum() / max(nd['old'], 1):+.1f} | {A[1e4][m & (gset == 'new')].sum() / max(nd['new'], 1):+.1f} | {pm} of {len(months)} | {sh:.2f} |\n")
    W("\n## 6. Tail read, L 4 ms: farthest print against the fill before the exit, in units of the level distance (k d), and the exit timing\n\n"
      "| cut | fills | worst fill, bps | worst 5 coin-days net sum | best 5 coin-days net sum | ext/(kd) p50 | p90 | p99 | share >= 2 | >= 5 | wins: exit within 1 s | within 60 s | time-outs | open at day end |\n|" + "---|" * 14 + "\n")
    ext = E[:, 12 + 6 * 2 + 4]
    ov = side * (PL - ext) / PL * 1e4 / (k * dbps)
    for kk in KS:
        for sd in (1, -1):
            m = (k == kk) & (side == sd)
            if not m.any():
                continue
            g = pd.Series(net[m]).groupby(cd[m]).sum().sort_values()
            dtv = E[:, 12 + 6 * 2 + 2]
            w = m & (cls == 1)
            W(f"| k {kk:g} · {SN[sd]} | {int(m.sum())} | {net[m].min():+.0f} | {g.head(5).sum():+.0f} | {g.tail(5).sum():+.0f} | {np.median(ov[m]):.2f} | {np.percentile(ov[m], 90):.2f} | {np.percentile(ov[m], 99):.2f} | "
              f"{(ov[m] >= 2).mean():.2f} | {(ov[m] >= 5).mean():.2f} | {(dtv[w] <= 1000).mean():.2f} | {(dtv[w] <= 60000).mean():.2f} | {int((m & (cls == 3)).sum())} | {int((m & (cls == 4)).sum())} |\n")
    W("\n## 7. Selector: the causal trailing 60-min range at the fill (the tradable tag), L 4 ms, per side; and the last-10 key on returns later than L (outcomes visible only after L)\n\n" + VH)
    rb = np.where(np.isnan(rng), -1, np.digitize(rng, [3, 10, 30]))
    RB = {-1: "range n/a (first 10 min)", 0: "range < 3 %", 1: "3-10 %", 2: "10-30 %", 3: ">= 30 %"}
    for kk in KS:
        for sd in (1, -1):
            for b in (-1, 0, 1, 2, 3):
                W(vrow(f"k {kk:g} · {SN[sd]} · {RB[b]} · L 4 ms", (k == kk) & (side == sd) & (rb == b), 2))
    for Lk, l in ((4, 2), (230, 3)):
        r10 = last10(E, cd, Lk)
        for sname, sm in (("all sets", np.ones(len(E), bool)), ("new set", gset == "new")):
            for kk in KS:
                for sd in (1, -1):
                    a = (k == kk) & (side == sd) & sm
                    for lo, hi, nm in ((-1, 0.5, "< 0.5"), (0.5, 0.7, "0.5-0.7"), (0.7, 0.85, "0.7-0.8"), (0.85, 2, ">= 0.9")):
                        W(vrow(f"k {kk:g} · {SN[sd]} · {sname} · last-10 return share (later than {Lk} ms) {nm} · L {Lk} ms", a & (r10 >= lo) & (r10 < hi), l))
                    W(vrow(f"k {kk:g} · {SN[sd]} · {sname} · last-10 key n/a (< 10 visible outcomes) · L {Lk} ms", a & np.isnan(r10), l))
    W("\n## 7b. The tradable selector by set: trailing 60-min range >= x % at the fill; old set (picked by same-day size, NOT tradable) against the new random set\n\n" + VH)
    for x in (10, 30):
        for kk in KS:
            for sd in (1, -1):
                for g in ("old", "new"):
                    for l in (2, 3):
                        W(vrow(f"k {kk:g} · {SN[sd]} · range >= {x} % · {g} · {LN[l]}", (k == kk) & (side == sd) & (gset == g) & (rng >= x), l))
    W("\n## 7c. By month, trailing range >= x %: net sum bps (fills), L 4 ms | L 230 ms; positive months in the last column\n\n| cut | " + " | ".join(months) + " | positive months L 4 / L 230 |\n|" + "---|" * (len(months) + 2) + "\n")
    for x in (10, 30):
        for kk in KS:
            for sd in (1, -1):
                for g in ("all", "old", "new"):
                    cells, pos = [], [0, 0]
                    for mo in months:
                        m = (k == kk) & (side == sd) & (month == mo) & ((gset == g) | (g == "all")) & (rng >= x)
                        c = []
                        for ci, l in enumerate((2, 3)):
                            sm_ = outcome(E, l)[1][m].sum()
                            pos[ci] += int(m.any() and sm_ > 0)
                            c.append(f"{sm_:+.0f}")
                        cells.append(f"{c[0]} / {c[1]} ({int(m.sum())})")
                    W(f"| range >= {x} % · k {kk:g} · {SN[sd]} · {g} | " + " | ".join(cells) + f" | {pos[0]} / {pos[1]} of {len(months)} |\n")
    W("\n## 8. Time-shift twin (null of the exit machinery: same fills replayed 3600 s away, entry = the print there, same target distance; no wick context) against the real fills, buy under / sell over\n\n"
      "| cut | real fills | twin fills | real net / fill | twin net / fill | real − twin | twin wins n x bps | twin small n x bps | twin big n x bps |\n|" + "---|" * 9 + "\n")
    for l in (2, 3):
        for kk in KS:
            for sd in (1, -1):
                m = (k == kk) & (side == sd) & ~np.isnan(T[:, 0])
                if not m.any():
                    continue
                tc, txp, ttk = T[m, 2 + 4 * l], T[m, 3 + 4 * l], T[m, 5 + 4 * l]
                ent = T[m, 0]
                Dm = D[m]
                gt = np.where(tc == 1, Dm, side[m] * (txp - ent) / ent * 1e4)
                nt = gt - np.where(tc == 1, MK + np.where(ttk == 1, TK, MK), MK + TK)
                real = net[m] if l == 2 else outcome(E, 3)[1][m]
                wv, bg = tc == 1, (tc != 1) & (nt <= -Dm)
                sm = (tc != 1) & (nt > -Dm)

                def part(x):
                    return f"{int(x.sum())} x {nt[x].mean():+.1f}" if x.any() else "0"
                W(f"| k {kk:g} · {SN[sd]} · {LN[l]} | {int((((k == kk) & (side == sd))).sum())} | {int(m.sum())} | {real.mean():+.1f} | {nt.mean():+.1f} | {real.mean() - nt.mean():+.1f} | {part(wv)} | {part(sm)} | {part(bg)} |\n")
    W("\n## 9. Coin-hours of the sample in the causal states (for the ceiling in `ceiling.md`): hours with trailing 60-min range >= x % on the 100-ms grid\n\n"
      "| set | coin-days | coin-hours >= 3 % | >= 10 % | >= 30 % |\n|---|---|---|---|---|\n")
    for g in ("old", "new"):
        ms = [m for m in meta if (m["grp"] == "new") == (g == "new")]
        W(f"| {g} | {len(ms)} | {sum(m['h3'] for m in ms):.1f} | {sum(m['h10'] for m in ms):.1f} | {sum(m['h30'] for m in ms):.1f} |\n")
    f.close()
    json.dump(dict(n=len(E)), open(os.path.join(out, "agg.json"), "w"))


if __name__ == "__main__":
    if sys.argv[1] == "run":
        run(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), float(sys.argv[5]))
    else:
        agg(sys.argv[2])
