#!/usr/bin/env python3
"""TK-1125, a tape reaction on the return at the D1 touch (path 1 of the turbo-critic's «Reading of coin mode», M2; owner words in `kb/task/TK-1125.md`).

Seen data only (every date of the cache is read before; no date after 13.12.2026), a description, NOT a registered trial, no engine. The object: the D1 touches of the stored samples (buy,
level >= 4 % under the centre, one position per rung, L 4 ms: `coin_mode.py` cache, 7 904 fills on 3 828 coin-days). A resting limit takes every touch (the stored fill). A «virtual» limit takes a real order
only after a tape reaction measured from the touch, computed from the prints up to the instant of the decision and entered 4 ms later:
  reactions (windows end at the deciding print, inclusive: a print is known when it arrives; the cut points are the ones of `pass5.py` / `coin_mode.refill_rows`, no new cut)
    decay   = >= 500 ms after the touch and the notional of the last 500 ms <= 25 % of its peak since the touch (the 500 ms ending at the touch included); evaluated also when a print LEAVES the window (a quiet tape is the signal)
    flip    = >= 5 prints in the last 1 s and the taker-buy share of their notional >= 60 %
    repeat  = >= 500 ms after the touch and the notional of the last 500 ms >= the notional of the 500 ms that ended at the touch (the touch's own volume repeats; the bucket «>= 1» of `pass5.py`)
    turn    = the price alone: retraced >= 25 % of the way from the lowest print since the touch to the centre
  entries (the order arrives 4 ms after the decision; the first print at or after that instant)
    taker   = a buy at the price of the first taker-buy print (the convention of `wick_sample.py`: no book, no impact), fee 3.5 bps
    maker   = a buy limit at the last print known at the decision, filled only by a later print strictly through it (no queue), fee 1.4 bps, entry price = that limit
  exit as registered: a sell limit at the centre of the touch armed 4 ms after the entry, filled by the first print strictly through it (taker exit if the last print at the arming instant is already through it); the time-out is a
  taker exit at the first print later than 600 s AFTER THE TOUCH (the resting limit's own horizon); no stop; fees 1.4 / 3.5 bps. A touch whose centre was passed (the stored exit) before the reaction earns 0.
  twins in the same pass: WAIT = every touch still open at touch + w, no condition (w = 0.5 ... 300 s); SHIFTED = the reaction delay of ANOTHER touch of the same coin-day applied to this touch.
  resting reproduction: the kernel's own exit on the touch print at the level must give the stored class / exit / net (the reference check, printed by `agg`).

  fills   <out-win> <out-p5> <out-p4> <cache.npz> <fills.npz>    PL and centre of every cached fill (aligned with the cache; ti, D checked)
  run     <cache.npz> <fills.npz> <out dir> <shard> <nshards>    one niced process per shard (coin-days with a fill, round robin): reaction delays + 34 variants per touch
  agg     <cache.npz> <fills.npz> <out dir> <report.md> [nperm]  the rows, the twins, the null, the report

  srv: PYTHONPATH=/data/tk1125/code-tape nice -n 19 /data/tk592/venv/bin/python tape_reaction.py run /data/tk1125/coin-mode/cache.npz /data/tk1125/tape-reaction/fills.npz /data/tk1125/tape-reaction/out 0 8
"""
import multiprocessing as mp
import os
import sys
import time
from datetime import date as _date
from datetime import timedelta

import numba
import numpy as np

ROOT = "/data/p42-tk599/tick-store"
LAT = 4                                    # ms from the decision (or the arming) to the exchange
TIMEOUT = 600_000                          # ms after the touch
MK, TK = 1.4, 3.5                          # Bybit VIP 3 maker / taker, bps a leg (В-269), fixed: numba caches the constants
RN = ("decay", "flip", "repeat", "turn")
MN = ("taker", "maker")
WAITS = np.array([500, 1000, 2000, 5000, 10_000, 30_000, 60_000, 120_000, 300_000], np.int64)
NR, NM, NW = len(RN), len(MN), len(WAITS)
NV = NR * NM + NR * NM + NW * NM           # 8 reaction rows, 8 shifted twins, 18 wait twins
NF = 6                                     # per variant: entry time, entry price, class, exit time, net bps, capacity at the exit
STORE0 = _date(2025, 12, 12)
EPOCH0 = _date(1970, 1, 1)
DAY = 86_400_000.0
K_CAP = 25
X500 = 500.0


def vname(v):
    if v < NR * NM:
        return f"{RN[v // NM]} / {MN[v % NM]}"
    if v < 2 * NR * NM:
        u = v - NR * NM
        return f"{RN[u // NM]} / {MN[u % NM]} shifted"
    u = v - 2 * NR * NM
    return f"wait {WAITS[u // NM] / 1000:g} s / {MN[u % NM]}"


# ---------------------------------------------------------------- kernels (every touch is a BUY: D1 is «buy under»)
@numba.njit(cache=True)
def episode_end(t, p, i, target, tick):
    """The first print after the touch that is through the centre (strictly) or later than 600 s after the touch; n when the day ends first."""
    n = t.shape[0]
    ti = t[i]
    j = i + 1
    while j < n:
        if p[j] - target > 0.5 * tick or t[j] - ti > TIMEOUT:
            return j
        j += 1
    return n


@numba.njit(cache=True)
def reactions(t, p, nv, tb, i, jend, target, tick, tr, jr):
    """tr[r] = ms after the touch of the first instant reaction r is true, NaN: never before the episode ends; jr[r] = the last print known at that instant. r: 0 decay, 1 flip, 2 repeat, 3 turn."""
    n = t.shape[0]
    ti = t[i]
    for r in range(4):
        tr[r] = np.nan
        jr[r] = -1
    a5 = i
    while a5 > 0 and t[a5 - 1] > ti - 500:
        a5 -= 1
    s5 = 0.0
    for x in range(a5, i + 1):
        s5 += nv[x]
    v500a = s5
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
        if tb[x]:
            sb += nv[x]
    ext = p[i]
    m = i
    j = i + 1
    while j <= jend and j < n:
        tj = t[j]
        # the 500 ms window loses prints between two arrivals: decay is evaluated at each such instant (a quiet tape is the signal)
        while a5 < j and t[a5] + 500 < tj:
            te = t[a5] + 500
            while a5 < j and t[a5] <= te - 500:
                s5 -= nv[a5]
                a5 += 1
            while m + 1 < j and t[m + 1] <= te:
                m += 1
            if tr[0] != tr[0] and te - ti >= 500 and s5 <= 0.25 * peak:
                tr[0] = te - ti
                jr[0] = m
        if j == jend:
            break
        s5 += nv[j]
        while a5 < j and t[a5] <= tj - 500:
            s5 -= nv[a5]
            a5 += 1
        if s5 > peak:
            peak = s5
        while a10 < j and t[a10] <= tj - 1000:
            sa -= nv[a10]
            cnt -= 1
            if tb[a10]:
                sb -= nv[a10]
            a10 += 1
        sa += nv[j]
        cnt += 1
        if tb[j]:
            sb += nv[j]
        if p[j] < ext:
            ext = p[j]
        dt = tj - ti
        if tr[0] != tr[0] and dt >= 500 and s5 <= 0.25 * peak:
            tr[0] = dt
            jr[0] = j
        if tr[1] != tr[1] and cnt >= 5 and sa > 0.0 and sb >= 0.6 * sa:
            tr[1] = dt
            jr[1] = j
        if tr[2] != tr[2] and dt >= 500 and v500a > 0.0 and s5 >= v500a:
            tr[2] = dt
            jr[2] = j
        if tr[3] != tr[3] and target > ext and p[j] - ext >= 0.25 * (target - ext):
            tr[3] = dt
            jr[3] = j
        j += 1


@numba.njit(cache=True)
def run_exit(t, p, nv, k, te, ti, target, tick, res):
    """A position opened at print k (time te): the sell limit at the centre armed te + 4 ms, the time-out 600 s after the touch ti. res: 0 class (1 centre, 3 time-out, 4 open at the day end), 1 exit price, 2 exit time, 3 taker flag, 4 capacity."""
    n = t.shape[0]
    parm = p[k]
    for x in range(5):
        res[x] = 0.0
    for j in range(k + 1, n):
        tj = t[j]
        pj = p[j]
        ok = tj - te > LAT
        if ok and pj - target > 0.5 * tick:
            res[0] = 1.0
            res[1] = target
            res[2] = tj
            if parm - target > 0.5 * tick:
                res[3] = 1.0
            cx = 0.0
            y = j
            while y < n and t[y] - tj <= 230 and p[y] - target >= -0.5 * tick:
                cx += nv[y]
                y += 1
            res[4] = cx
            return
        if tj - ti > TIMEOUT:
            res[0] = 3.0
            res[1] = pj
            res[2] = tj
            return
        if not ok:
            parm = pj
    res[0] = 4.0
    res[1] = p[n - 1]
    res[2] = t[n - 1]


@numba.njit(cache=True)
def net_bps(pe, res, fee_in):
    gross = (res[1] - pe) / pe * 1e4
    fee_out = (TK if res[3] == 1.0 else MK) if res[0] == 1.0 else TK
    return gross - fee_in - fee_out


@numba.njit(cache=True)
def sim(t, p, nv, tb, ti, target, tick, jd, td, pR, mode, jend, o):
    """One real order decided at td after the print jd (price pR): mode 0 taker (the first taker-buy print at >= td + 4 ms), 1 maker at pR (the first later print strictly under it). o: entry time, entry price, class, exit time, net bps, capacity."""
    for x in range(6):
        o[x] = np.nan
    n = t.shape[0]
    top = jend if jend < n else n
    k = -1
    for x in range(jd + 1, top):
        if t[x] < td + LAT:
            continue
        if mode == 0:
            if tb[x]:
                k = x
                break
        else:
            if p[x] < pR - 0.5 * tick:
                k = x
                break
    if k < 0:
        return
    pe = p[k] if mode == 0 else pR
    res = np.empty(5)
    run_exit(t, p, nv, k, t[k], ti, target, tick, res)
    o[0] = t[k]
    o[1] = pe
    o[2] = res[0]
    o[3] = res[2]
    o[4] = net_bps(pe, res, TK if mode == 0 else MK)
    o[5] = res[4] if res[0] == 1.0 else np.nan


@numba.njit(cache=True)
def day_kernel(t, p, nv, tb, tis, PLs, tgs, tick, st, rest, endi, tr, var):
    """All the touches of one coin-day. st: 0 ok, 1 touch print not found. rest: the kernel's own resting exit (class, exit price, exit time, taker, capacity, net bps). endi: episode end delay ms and its kind (1 centre, 3 time-out, 4 day end)."""
    nt = tis.shape[0]
    n = t.shape[0]
    ii = np.full(nt, -1, np.int64)
    je = np.zeros(nt, np.int64)
    jr = np.full((nt, 4), -1, np.int64)
    res = np.empty(5)
    for q in range(nt):
        ti = tis[q]
        i = np.searchsorted(t, ti)
        found = -1
        while i < n and t[i] == ti:
            if i >= 1 and p[i] < PLs[q] - 0.5 * tick and p[i - 1] > PLs[q] - 0.5 * tick:
                found = i
                break
            i += 1
        if found < 0:
            st[q] = 1
            continue
        ii[q] = found
        je[q] = episode_end(t, p, found, tgs[q], tick)
        if je[q] < n:
            endi[q, 0] = t[je[q]] - ti
            endi[q, 1] = 1.0 if p[je[q]] - tgs[q] > 0.5 * tick else 3.0
        else:
            endi[q, 0] = t[n - 1] - ti
            endi[q, 1] = 4.0
        run_exit(t, p, nv, found, ti, ti, tgs[q], tick, res)
        for x in range(5):
            rest[q, x] = res[x]
        rest[q, 5] = net_bps(PLs[q], res, MK)
        reactions(t, p, nv, tb, found, je[q], tgs[q], tick, tr[q], jr[q])
    o = np.empty(6)
    for q in range(nt):
        if st[q] != 0:
            continue
        i = ii[q]
        ti = t[i]
        jend = je[q]
        lim = t[jend] if jend < n else t[n - 1] + 1
        for r in range(4):
            if tr[q, r] == tr[q, r]:
                jd = jr[q, r]
                td = ti + tr[q, r]
                for m in range(2):
                    sim(t, p, nv, tb, ti, tgs[q], tick, jd, td, p[jd], m, jend, o)
                    for x in range(6):
                        var[q, r * 2 + m, x] = o[x]
            q2 = -1
            for s in range(1, nt):
                c = (q + s) % nt
                if st[c] == 0 and tr[c, r] == tr[c, r]:
                    q2 = c
                    break
            if q2 >= 0:
                td = ti + tr[q2, r]
                if td < lim:
                    jd = np.searchsorted(t, np.int64(td), side="right") - 1
                    if jd >= i:
                        for m in range(2):
                            sim(t, p, nv, tb, ti, tgs[q], tick, jd, td, p[jd], m, jend, o)
                            for x in range(6):
                                var[q, 8 + r * 2 + m, x] = o[x]
        for g in range(WAITS.shape[0]):
            td = ti + WAITS[g]
            if td < lim:
                jd = np.searchsorted(t, np.int64(td), side="right") - 1
                if jd >= i:
                    for m in range(2):
                        sim(t, p, nv, tb, ti, tgs[q], tick, jd, td, p[jd], m, jend, o)
                        for x in range(6):
                            var[q, 16 + g * 2 + m, x] = o[x]


# ---------------------------------------------------------------- the three commands
def date_of(day):
    return (STORE0 + timedelta(days=int(day))).isoformat()


def cmd_fills(out_w, out5, out4, cache, fills):
    import coin_mode as cm
    import critic_window as cw
    import pass5 as p5
    import wick_armed as wa
    import window as win
    N, meta, _, _ = win.load_many([out_w])
    N5, meta5, _, _ = p5.load5(out5)
    U = p5.assemble(N5, meta5, out4)[0]
    grp = np.array([m_["grp"] for m_ in U["meta"]])

    def sel(E, meta_, scd):
        cd = E[:, wa.NCOL].astype(int)
        side, ti = E[:, 0], E[:, 2]
        _, _, cls, D = wa.outcome(E, cm.LI)
        r = np.flatnonzero((side == 1) & (D >= cm.DMIN) & scd[cd])
        r = r[np.argsort(ti[r], kind="stable")]
        return dict(ti=ti[r], PL=E[r, 3], tg=E[r, 6], D=D[r], cls=cls[r], capA=E[r, 8], capX=E[r, 12 + 6 * cm.LI + 5], sym=np.array([meta_[c]["sym"] for c in cd[r]]),
                    day=np.array([cm.day_idx(meta_[c]["date"]) for c in cd[r]], int))
    parts = [sel(U["E"], U["meta"], np.isin(grp, ["i", "b"])), sel(U["E"], U["meta"], grp == "a"), sel(N["E"], meta, np.ones(len(meta), bool))]
    G = {k_: np.concatenate([p_[k_] for p_ in parts]) for k_ in parts[0]}
    z = np.load(cache, allow_pickle=False)
    assert len(G["ti"]) == len(z["f_ti"]), (len(G["ti"]), len(z["f_ti"]))
    assert (G["ti"] == z["f_ti"]).all() and (G["sym"] == z["f_sym"]).all() and (G["day"] == z["f_day"]).all(), "the fills are not aligned with the cache"
    assert np.allclose(G["D"], z["f_D"]) and (G["cls"] == z["f_cls"]).all() and np.allclose(G["capA"], z["f_capA"]) and np.allclose(np.nan_to_num(G["capX"]), np.nan_to_num(z["f_capX"]))
    np.savez_compressed(fills, PL=G["PL"], tg=G["tg"], capA=G["capA"])
    print(f"fills {fills}: {len(G['ti'])} aligned with the cache (ti, sym, day, D, class, capA, capX equal)")


def cmd_run(cache, fills, out, shard, nshards):
    from ev_tape import read_day_file
    t0 = time.time()
    z = np.load(cache, allow_pickle=False)
    ti, sym, day, cdid = z["f_ti"].astype(np.int64), z["f_sym"], z["f_day"].astype(int), z["f_cdid"].astype(int)
    zf = np.load(fills, allow_pickle=False)
    PL, tg = zf["PL"], zf["tg"]
    ucd = np.unique(cdid)
    mine = ucd[np.arange(len(ucd)) % nshards == shard]
    order = np.argsort(cdid, kind="stable")
    cuts = np.flatnonzero(np.diff(cdid[order])) + 1
    groups = {int(cdid[g[0]]): g for g in np.split(order, cuts)}
    n = len(ti)
    ST = np.full(n, 2, np.int8)                 # 2: the coin-day is not in this shard / has no tape
    REST = np.full((n, 6), np.nan)
    ENDI = np.full((n, 2), np.nan)
    TR = np.full((n, 4), np.nan)
    VAR = np.full((n, NV, NF), np.nan)
    done = notape = 0
    for c in mine:
        g = groups[int(c)]
        g = g[np.argsort(ti[g], kind="stable")]
        s, d = str(sym[g[0]]), int(day[g[0]])
        dn = (STORE0 - EPOCH0).days + d
        r = read_day_file(f"{ROOT}/{s}/{s}-{date_of(d)}.tk", dn)
        if r is None:
            notape += 1
            continue
        t, pe8, nv, tbk = r
        u = np.unique(pe8)
        if len(t) < 5000 or len(u) < 3:
            notape += 1
            continue
        tick = float(np.gcd.reduce(np.diff(u))) / 1e8
        p = pe8.astype(np.float64) / 1e8
        st = np.zeros(len(g), np.int8)
        rest = np.full((len(g), 6), np.nan)
        endi = np.full((len(g), 2), np.nan)
        tr = np.full((len(g), 4), np.nan)
        var = np.full((len(g), NV, NF), np.nan)
        day_kernel(t.astype(np.int64), p, nv.astype(np.float64), tbk.astype(np.bool_), ti[g], PL[g].astype(np.float64), tg[g].astype(np.float64), tick, st, rest, endi, tr, var)
        ST[g], REST[g], ENDI[g], TR[g], VAR[g] = st, rest, endi, tr, var
        done += 1
    sel = np.flatnonzero(np.isin(cdid, mine))
    os.makedirs(out, exist_ok=True)
    np.savez_compressed(os.path.join(out, f"shard-{shard}.npz"), idx=sel, st=ST[sel], rest=REST[sel], endi=ENDI[sel], tr=TR[sel], var=VAR[sel], wall=time.time() - t0, done=done, notape=notape)
    print(f"shard {shard}/{nshards}: {len(mine)} coin-days ({done} read, {notape} without tape), {len(sel)} touches, {time.time() - t0:.1f} s")


def load_out(out, n):
    R = dict(st=np.full(n, 2, np.int8), rest=np.full((n, 6), np.nan), endi=np.full((n, 2), np.nan), tr=np.full((n, 4), np.nan), var=np.full((n, NV, NF), np.nan))
    walls = []
    for fn in sorted(os.listdir(out)):
        if fn.startswith("shard-") and fn.endswith(".npz"):
            z = np.load(os.path.join(out, fn))
            ix = z["idx"]
            for k_ in R:
                R[k_][ix] = z[k_]
            walls.append((fn, float(z["wall"]), int(z["done"]), int(z["notape"])))
    return R, walls


# ---------------------------------------------------------------- the rows
SMP = ("P", "H1c", "a", "W")
GROUPS = (("rare", "RARELY FILLED: fewer than 5 own D1 fills in the 30 days before the day (the class known before the day, L = 30, X = 5 of the turbo-critic's reading)"),
          ("often", "OFTEN FILLED: 5 or more"), ("all", "ALL FILLS (the registered row's touches)"))
DEPTH = ("4 – 6 %", "6 – 10 %", ">= 10 %")


def variants(F, capA, R):
    """Per variant: entered flag, entry time and price, class, exit time, net % of the limit, line A / B in $ at 500 $ (the size of the touch's own resting fill: min(500, capA); the exit capacity of a win is the kernel's own)."""
    sa = np.minimum(X500, capA)
    out = []
    for v in range(NV):
        te, pe, cls, xr, nb, cx = (R["var"][:, v, c] for c in range(6))
        ent = ~np.isnan(te)
        xt = np.where(cls == 4, te - te % DAY + DAY, xr)
        cxx = np.where(cls == 1, np.nan_to_num(cx, nan=0.0), 1e18)
        nbz = np.where(ent, nb, 0.0)
        out.append(dict(ent=ent, te=np.where(ent, te, F["ti"]), pe=pe, cls=np.where(ent, cls, 0), xt=np.where(ent, xt, F["ti"]), net=nbz / 100.0, A=nbz * sa / 1e4, B=nbz * np.minimum(sa, cxx) / 1e4))
    return out


def admit_v(F, allowed, te, xt):
    """The first-come cap of 25 per set, in the order of the ENTRY times."""
    import coin_mode as cm
    take = np.zeros(len(te), bool)
    for s_ in range(3):
        r = np.flatnonzero(allowed & (F["set"] == s_))
        if len(r):
            o = np.argsort(te[r], kind="stable")
            take[r[o][cm.cap_fast(te[r][o], xt[r][o], K_CAP, cm.LAG)]] = True
    return take


def f_iv(a, p=2):
    return f"[{a[0]:+.{p}f}, {a[1]:+.{p}f}]"


def row_line(label, o, nu, nrest):
    if o["n"] == 0:
        return f"| {label} | {nu} of {nrest} | 0 | – | – | – | – | – | – |"
    return (f"| {label} | {nu} of {nrest} | {o['n']} | {o['net']:+.3f} % {f_iv(o['netIv']['cd'], 3)} {f_iv(o['netIv']['dt'], 3)} | {o['B']:+.2f} $ {f_iv(o['BIv']['cd'])} {f_iv(o['BIv']['dt'])} | {o['A']:+.2f} $ | "
            f"{o['Bsum']:+,.0f} $ | {o['mpos']} of {o['mN']} | {o['label']} |")


MAIN_HDR = ("| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |\n"
            "|---|---|---|---|---|---|---|---|---|\n")
CONC_HDR = "| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |\n|---|---|---|---|---|---|---|\n"


def conc_line(label, o):
    if o["n"] == 0:
        return f"| {label} | 0 | – | – | – | – | – |"
    bc = "–" if o["bestCd"] is None else f"{o['bestCd']:.0f} %"
    bd = "–" if o["bestDt"] is None else f"{o['bestDt']:.0f} %"
    return f"| {label} | {o['n']} | {bc} | {bd} | {o['worstCoin'][0]} {o['worstCoin'][1]:+,.0f} $ | {o['worstDt']:+,.0f} $ | {o['nu']} · {o.get('uB', float('nan')):+.2f} $ · {o.get('uSum', 0):+,.0f} $ · {o.get('uPeak', 0)} |"


_CTX = {}


def _rowtask(key):
    import coin_mode as cm
    g, vi = key
    V, Sx, x = _CTX["VV"][vi], _CTX["Sx"], _CTX["res"][key]
    S2 = dict(Sx["P"])
    ix = S2["idx"]
    for k_, a in (("ti", V["te"]), ("xt", V["xt"]), ("net", V["net"]), ("B", V["B"]), ("A", V["A"]), ("cls", V["cls"])):
        S2[k_] = a[ix]
    return key, cm.rowstat(S2, x["take"], x["allowed"])


def _nulltask(key):
    """kind 0: a random thinning of the class's RESTING touches to the row's entered size per sample; kind 1: of its wait-only twin's entered touches (the selection the reaction adds beyond the delay)."""
    g, v, kind = key
    F, GR, SM, n, nperm, VV = _CTX["F"], _CTX["GR"], _CTX["SM"], _CTX["n"], _CTX["nperm"], _CTX["VV"]
    rs = _CTX["rs_all"][g]
    rng = np.random.default_rng(1125 + 1000 * (g == "often") + 100 * kind + v)
    r_, m_ = divmod(v - 1, NM)
    Vs = VV[0] if kind == 0 else VV[1 + 2 * NR * NM + _CTX["twin"][(g, r_)] * NM + m_]
    pools = {s_: np.flatnonzero(Vs["ent"] & GR[g] & SM[s_]) for s_ in ("H1c", "a", "W")}
    nu_s = {s_: int((_CTX["res"][(g, v)]["allowed"] & SM[s_]).sum()) for s_ in ("H1c", "a", "W")}
    bpf, bsum, hold = np.zeros(nperm), np.zeros(nperm), np.zeros(nperm, bool)
    for d in range(nperm):
        pick = np.concatenate([rng.choice(pools[s_], size=min(nu_s[s_], len(pools[s_])), replace=False) for s_ in ("H1c", "a", "W")])
        al = np.zeros(n, bool)
        al[pick] = True
        tk = admit_v(F, al, Vs["te"], Vs["xt"])
        sm_ = {s_: float(Vs["B"][tk & SM[s_]].sum()) for s_ in ("H1c", "a", "W")}
        bsum[d] = sum(sm_.values())
        bpf[d] = bsum[d] / max(int(tk.sum()), 1)
        hold[d] = kind == 0 and all(sm_[s_] > rs[s_][1] and sm_[s_] > 0 for s_ in sm_)
    return key, (bpf, bsum, hold)


def cmd_agg(cache, fills, out, report, nperm=500):
    import coin_mode as cm
    import critic_coin_mode as cc
    t0 = time.time()
    cm.setup(cache)
    cc.prep()
    F = cm.G["F"]
    n = len(F["ti"])
    zf = np.load(fills, allow_pickle=False)
    PL, capA = zf["PL"], zf["capA"]
    R, walls = load_out(out, n)
    prior0 = cc.C["prior0"][30][cc.C["cd_inv"]]
    often = prior0 >= 5
    GR = {"rare": ~often, "often": often, "all": np.ones(n, bool)}
    SM = {nm: cm.smask(nm, F["set"], F["day"]) for nm in ("P", "H1c", "a", "W", "seen")}
    Sx = {nm: cm.sample_S(nm) for nm in SMP}
    ok = R["st"] == 0
    # the resting twin: the kernel's own exit on the touch print against the stored fill
    rest_v = dict(ent=np.ones(n, bool), te=F["ti"], pe=PL, cls=F["cls"], xt=F["xt"], net=F["net"], A=F["A"], B=F["B"])
    rk = R["rest"]
    mis_cls = int((ok & (rk[:, 0] != F["cls"])).sum())
    mis_xt = int((ok & (F["cls"] != 4) & (np.abs(rk[:, 2] - F["xt"]) > 0.5)).sum())
    mis_net = int((ok & (np.abs(rk[:, 5] / 100.0 - F["net"]) > 1e-6)).sum())
    cxx = np.where(rk[:, 0] == 1, np.nan_to_num(rk[:, 4], nan=0.0), 1e18)
    Bk = np.where(ok, rk[:, 5] * np.minimum(np.minimum(X500, capA), cxx) / 1e4, 0.0)
    mis_B = int((ok & (np.abs(Bk - F["B"]) > 1e-6)).sum())
    VV = [rest_v] + variants(F, capA, R)
    names = ["resting limit (the stored fill)"] + [vname(v) for v in range(NV)]
    # the rows: the capped lists in this process, the intervals (the bootstrap) in a pool of forked processes
    res = {}
    jobs = []
    for g, _ in GROUPS:
        for vi, V in enumerate(VV):
            allowed = V["ent"] & GR[g]
            take = admit_v(F, allowed, V["te"], V["xt"])
            sums = {nm: (int((take & SM[nm]).sum()), float(V["B"][take & SM[nm]].sum())) for nm in SMP}
            res[(g, vi)] = dict(take=take, allowed=allowed, sums=sums, nu=int((allowed & SM["P"]).sum()))
            jobs.append((g, vi))
    _CTX.update(VV=VV, Sx=Sx, res=res, F=F, GR=GR, SM=SM, n=n)
    with mp.get_context("fork").Pool(min(8, os.cpu_count() or 1)) as pool:
        for key, o in pool.map(_rowtask, jobs, chunksize=1):
            res[key]["o"] = o
    # the wait twin of each reaction row: the grid delay nearest (log) to the median delay of the reaction in the class
    med, twin = {}, {}
    for g, _ in GROUPS:
        for r in range(NR):
            m_ = ok & SM["P"] & GR[g] & ~np.isnan(R["tr"][:, r])
            med[(g, r)] = float(np.median(R["tr"][m_, r])) if m_.any() else float("nan")
            gi = int(np.argmin(np.abs(np.log(WAITS) - np.log(max(med[(g, r)], 1.0))))) if m_.any() else 0
            twin[(g, r)] = gi
    held = {}
    for g in ("rare", "often"):
        for r in range(NR):
            for m in range(NM):
                v = 1 + r * NM + m
                w = 1 + 2 * NR * NM + twin[(g, r)] * NM + m
                rv, rr, rw = res[(g, v)]["sums"], res[(g, 0)]["sums"], res[(g, w)]["sums"]
                c1 = {s: rv[s][1] > rr[s][1] and rv[s][1] > 0 for s in ("H1c", "a", "W")}
                c2 = rv["P"][1] > rw["P"][1]
                held[(g, v)] = (all(c1.values()), c2, c1)
    # ---- the null: random thinning of the resting list of the class to the entered size of the row, per sample (a pool of forked processes, one row each, its own seed)
    rs_all = {g: res[(g, 0)]["sums"] for g in ("rare", "often")}
    _CTX.update(rs_all=rs_all, nperm=nperm, twin=twin)
    nul_jobs = [(g, 1 + r * NM + m, kd) for g in ("rare", "often") for kd in (0, 1) for r in range(NR) for m in range(NM)]
    nul = {}
    with mp.get_context("fork").Pool(min(8, os.cpu_count() or 1)) as pool:
        for key, val in pool.map(_nulltask, nul_jobs, chunksize=1):
            nul[key] = val
    for g in ("rare", "often"):
        nul[(g, "count")] = sum(nul[(g, 1 + r * NM + m, 0)][2].astype(float) for r in range(NR) for m in range(NM))
    # ---- write
    W = []
    w = W.append
    w("# TK-1125: a tape reaction on the return at the D1 touch, by coin class (executor, 17.12.2026) — a count on the Binance tape of srv\n")
    w("Owner words: «скорее всего без реакций на возврат это будет чудовищно плохо» · «можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать» · «проверить можно ли движком например эмулировать движение лимиток, \"виртуально\", и подсовывать лимитки ТОЛЬКО на возврат».\n")
    w("**Scope.** Seen data only: the D1 touches of the three stored samples (12.12.2025 – 13.12.2026; the window 14.11 – 13.12.2026 is no longer blind for this family, as the card says); no date after 13.12.2026 is read; **nothing is registered** (a description and a lead, not a trial; the Chronicle counter of P-TK1125 stays 5). "
      "Binance tape on srv only (`/data/p42-tk599/tick-store`), no book, no queue, no impact; the data see the object for the tape reactions; Bybit and the book are not seen.\n")
    w("**Thesis.** At the D1 touch (buy >= 4 % under the centre, one position per rung) a tape reaction measured right after the touch (repeated volume, tape speed, decay of the fall) separates fills that return from fills that keep falling, by coin class.\n")
    w("**Reading rule (written before the numbers; a label, not a closure).** A reaction row LEADS on a coin class when, under the cap of 25 and line B at 500 $, its money sum is above the resting row's sum of the same class AND above zero in each of H1c, a and W, AND on P above the sum of its wait-only twin "
      "(the grid delay nearest to the median delay of the reaction in the class); otherwise NOT HELD. A skipped touch earns 0; the measure is the money sum of the row on the class, against the resting sum and against zero. A per-fill lift without the sum is a description.\n")
    w("**Definitions (ours; the owner named none).** Reactions are computed from the prints up to the decision instant (windows end at the deciding print, inclusive), the order reaches the exchange 4 ms later; the cut points are the ones of `pass5.py` / `coin_mode.refill_rows`: "
      "decay = >= 500 ms after the touch and the notional of the last 500 ms <= 25 % of its peak since the touch (also evaluated when a print leaves the window); flip = >= 5 prints in the last 1 s and the taker-buy share of their notional >= 60 %; "
      "repeat = >= 500 ms after the touch and the last 500 ms >= the notional of the 500 ms that ended at the touch (the bucket «>= 1» of the repeating-volume column of `pass5.py`); turn = the price retraced >= 25 % of the way from the lowest print since the touch to the centre (the price-alone twin). "
      "Entry: taker = the first taker-buy print at >= decision + 4 ms (price of that print, fee 3.5 bps); maker = a limit at the last print known at the decision, filled only by a later print strictly through it (fee 1.4 bps, no queue). "
      "Exit as registered: a sell limit at the centre of the touch armed 4 ms after the entry, the time-out a taker exit at the first print later than 600 s after the touch; no stop; 1.4 / 3.5 bps. "
      "Size: the touch's own resting size min(500 $, capA) (the capacity at the entry instant is not seen: an upper bound, as line A / B); a win's exit capacity is the kernel's own (at-or-through-the-centre notional within 230 ms after the exit print). "
      "Twins: WAIT = every touch still open at touch + w (w = 0.5 … 300 s, nine delays), no condition; SHIFTED = the reaction delay of another touch of the same coin-day.\n")
    nvar = 2 * NR * NM + NW * NM
    w(f"**Rows tried (the counter of the family).** {NR} reactions × {NM} entries = {NR * NM} reaction rows + {NR * NM} shifted twins + {NW} × {NM} = {NW * NM} wait twins = {nvar + NR * NM} rows per class group, three groups (all, rarely, often) = {3 * (nvar + NR * NM)} cells + the resting row of each; "
      f"the family of the reading rule = the {NR * NM} reaction rows of each of the two classes ({2 * NR * NM}); the class is the cut «count before the day under 5, L = 30» of the coin-mode reading, not re-chosen here. Shuffle null: {nperm} random thinnings of the class's resting touches to each row's entered size per sample, the cap applied.\n")
    w(f"## 0. The data sheet and the reference check\n")
    w(f"- Touches: {n} stored D1 fills ({[int((F['set'] == s).sum()) for s in range(3)]} by set), {len(np.unique(F['cdid']))} coin-days with a fill; read here: {int(ok.sum())} touches with the tape (status ok), {int((R['st'] == 1).sum())} touch print not found, {int((R['st'] == 2).sum())} without a tape. "
      f"Shards: {len(walls)}, wall per shard " + ", ".join(f"{w_[1]:.0f} s" for w_ in walls) + f" (coin-days read {sum(w_[2] for w_ in walls)}, without tape {sum(w_[3] for w_ in walls)}).")
    w(f"- **Reference check (the resting limit replayed by this kernel against the stored fill, {int(ok.sum())} touches):** class differs {mis_cls}, exit time differs {mis_xt}, net % differs {mis_net}, line B differs {mis_B}.")
    w(f"- P = {int(SM['P'].sum())} touches, {len(np.unique(F['cdid'][SM['P']]))} coin-days; rarely filled {int((SM['P'] & GR['rare']).sum())}, often filled {int((SM['P'] & GR['often']).sum())} (the coin-mode reading: 3 395 and 3 349).")
    w(f"- Class used: the coin's own D1 fills in the 30 days before its first fill of the day (the critic's `prior0`); the history of the seen samples is cut by the frame, as the coin-mode card says.\n")
    w("## 1. The reaction instants (P, touches with the tape)\n")
    w("| class | reaction | touches | fired before the episode ended | median delay | 10th – 90th percentile |\n|---|---|---|---|---|---|")
    for g, _ in GROUPS[:2]:
        for r in range(NR):
            m_ = ok & SM["P"] & GR[g]
            f_ = m_ & ~np.isnan(R["tr"][:, r])
            q = np.percentile(R["tr"][f_, r], [10, 90]) if f_.any() else (float("nan"),) * 2
            w(f"| {g} | {RN[r]} | {int(m_.sum())} | {int(f_.sum())} ({f_.sum() / max(m_.sum(), 1) * 100:.0f} %) | {med[(g, r)] / 1000:.1f} s | {q[0] / 1000:.1f} – {q[1] / 1000:.1f} s |")
    w("\nThe episode of a touch ends at the first print through the centre or 600 s after the touch; share of the touches whose episode ended within the time (all touches of P): " + ", ".join(
        f"{lab} {float(np.mean(R['endi'][ok & SM['P'], 0] <= ms) * 100):.0f} %" for lab, ms in (("1 s", 1000), ("10 s", 10_000), ("60 s", 60_000), ("600 s", 600_000))) + ".\n")

    w("## 1b. Does a reaction separate the fills that return from the fills that keep falling? (P; the resting limit's own outcome of each touch; the reaction as known BEFORE the exit)\n")
    w("| class | reaction | exits at the centre: touches · reaction fired · median delay | exits at the centre later than 10 s: touches · fired | time-outs: touches · fired · median delay | time-outs at net <= −10 %: touches · fired · median delay |\n|---|---|---|---|---|---|")
    for g, _ in GROUPS[:2]:
        for r in range(NR):
            cells = []
            for lab, mk_ in (("win", (F["cls"] == 1)), ("slow", (F["cls"] == 1) & ((F["xt"] - F["ti"]) > 10_000)), ("to", (F["cls"] == 3)), ("deep", (F["cls"] == 3) & (F["net"] <= -10.0))):
                m_ = mk_ & SM["P"] & GR[g] & ok
                f_ = m_ & ~np.isnan(R["tr"][:, r])
                md_ = f"{np.median(R['tr'][f_, r]) / 1000:.1f} s" if f_.any() else "–"
                cells.append(f"{int(m_.sum())} · {int(f_.sum())} ({f_.sum() / max(m_.sum(), 1) * 100:.0f} %)" + (f" · {md_}" if lab in ("win", "to", "deep") else ""))
            w(f"| {g} | {RN[r]} | " + " | ".join(cells) + " |")
    w("\nA reaction that fires on nearly every touch of both groups does not separate them; a share that differs between the exits at the centre and the time-outs is the separation (the resting limit's outcome is the label, known only after the exit).\n")

    def table(g, idxs, hdr=MAIN_HDR, fn=None):
        w(hdr.rstrip("\n"))
        for vi in idxs:
            x = res[(g, vi)]
            w((fn or (lambda lab, o, nu, nr: row_line(lab, o, nu, nr)))(names[vi], x["o"], x["nu"], res[(g, 0)]["nu"]))
        w("")

    sec = 2
    for g, text in GROUPS:
        w(f"## {sec}. {g.upper()} — {text}: P, cap 25, line B at 500 $ (измерено for the tape; line B is модель)\n")
        sec += 1
        react = [1 + r * NM + m for r in range(NR) for m in range(NM)]
        shifted = [1 + NR * NM + r * NM + m for r in range(NR) for m in range(NM)]
        waits = list(dict.fromkeys(1 + 2 * NR * NM + twin[(g, r)] * NM + m for r in range(NR) for m in range(NM)))
        w("**The resting limit, the reaction rows, their wait-only twins (the grid delay nearest to the median delay of the reaction) and their shifted twins**\n")
        table(g, [0] + react)
        w("Wait-only twins (the delay of the grid nearest to the reaction's median: " + ", ".join(f"{RN[r]} {WAITS[twin[(g, r)]] / 1000:g} s" for r in range(NR)) + "):\n")
        table(g, waits)
        w("Shifted twins (the reaction delay of another touch of the same coin-day):\n")
        table(g, shifted)
        w("Concentration and the uncapped list (resting, reaction rows):\n")
        w(CONC_HDR.rstrip("\n"))
        for vi in [0] + react:
            w(conc_line(names[vi], res[(g, vi)]["o"]))
        w("")
        tkr = res[(g, 0)]["take"] & SM["P"]
        cds = np.bincount(F["cdid"][tkr], weights=F["B"][tkr], minlength=int(F["cdid"].max()) + 1)
        top = np.argsort(-cds)[:3]
        nm_ = {int(c): f"{F['sym'][np.flatnonzero(F['cdid'] == c)[0]]} {date_of(F['day'][np.flatnonzero(F['cdid'] == c)[0]])}" for c in top}
        w(f"Without the best coin-days of the RESTING row ({', '.join(f'{nm_[int(c)]} {cds[c]:+,.0f} $' for c in top)}): B sums of the capped lists of P, the fills of those coin-days taken out (no re-admission):\n")
        w("| row | all | without the best | without the best 3 | without its own best 3 coin-days |\n|---|---|---|---|---|")
        for vi in [0] + react + waits:
            tk_ = res[(g, vi)]["take"] & SM["P"]
            Bv = VV[vi]["B"]
            cdv = np.bincount(F["cdid"][tk_], weights=Bv[tk_], minlength=int(F["cdid"].max()) + 1)
            own3 = np.sort(cdv)[::-1][:3].sum()
            tot = float(Bv[tk_].sum())
            w1 = float(Bv[tk_ & ~np.isin(F["cdid"], top[:1])].sum())
            w3 = float(Bv[tk_ & ~np.isin(F["cdid"], top)].sum())
            w(f"| {names[vi]} | {tot:+,.0f} $ | {w1:+,.0f} $ | {w3:+,.0f} $ | {tot - own3:+,.0f} $ |")
        w("")
        if g != "all":
            w("**The reading rule on each reaction row** (B sums under the cap of 25, $; the resting row of the class: " + ", ".join(f"{s} {res[(g, 0)]['sums'][s][1]:+,.0f}" for s in ("H1c", "a", "W", "P")) + "):\n")
            w("| row | H1c | a | W | P | its wait-only twin, P | above the resting sum and above zero in H1c, a, W | above the twin on P | held |\n|---|---|---|---|---|---|---|---|---|")
            for v in react:
                rv = res[(g, v)]["sums"]
                r_ = (v - 1) // NM
                wv = 1 + 2 * NR * NM + twin[(g, r_)] * NM + (v - 1) % NM
                h1, h2, c1 = held[(g, v)]
                w(f"| {names[v]} | " + " | ".join(f"{rv[s][1]:+,.0f} ({rv[s][0]})" for s in ("H1c", "a", "W", "P")) + f" | {res[(g, wv)]['sums']['P'][1]:+,.0f} | {'yes' if h1 else 'no'} ({', '.join(s + (' y' if c1[s] else ' n') for s in c1)}) | {'yes' if h2 else 'no'} | **{'LEADS' if h1 and h2 else 'not held'}** |")
            w(f"\nRows held: {sum(1 for v in react if held[(g, v)][0] and held[(g, v)][1])} of {len(react)}; without the twin condition {sum(1 for v in react if held[(g, v)][0])} of {len(react)}.\n")
    # depth
    w(f"## {sec}. By depth of the level (uncapped lists of P: touches entered · line B a fill · B sum)\n")
    sec += 1
    dc = cm.depth_cls(F["D"])
    for g in ("rare", "often"):
        w(f"**{g}**\n")
        w("| row | " + " | ".join(DEPTH) + " |\n|---|---|---|---|")
        for vi in [0] + [1 + r * NM + m for r in range(NR) for m in range(NM)]:
            al = res[(g, vi)]["allowed"] & SM["P"]
            cells = []
            for d in range(3):
                m_ = al & (dc == d)
                cells.append(f"{int(m_.sum())} · {VV[vi]['B'][m_].mean():+.2f} $ · {VV[vi]['B'][m_].sum():+,.0f} $" if m_.any() else "0")
            w(f"| {names[vi]} | " + " | ".join(cells) + " |")
        w("")
    # item 5
    w(f"## {sec}. What a reaction keeps and what it lets in (uncapped lists of P)\n")
    sec += 1
    for g in ("rare", "often"):
        deep = (F["cls"] == 3) & (F["net"] <= -10.0) & SM["P"] & GR[g]
        slow = (F["cls"] == 1) & ((F["xt"] - F["ti"]) > 10_000) & SM["P"] & GR[g]
        w(f"**{g}**: the resting limit has {int(deep.sum())} time-outs at net <= −10 % of the limit ({F['B'][deep].sum():+,.0f} $) and {int(slow.sum())} exits at the centre later than 10 s after the fill ({F['B'][slow].sum():+,.0f} $).\n")
        w("| row | deep time-outs still entered · their B sum | slow wins kept · their B sum | entry price against the level, slow wins kept (bps: median · mean) | all entered · B sum |\n|---|---|---|---|---|")
        for vi in range(1, NR * NM + 1):
            V = VV[vi]
            kd, ks = V["ent"] & deep, V["ent"] & slow
            ep = (V["pe"][ks] / PL[ks] - 1.0) * 1e4 if ks.any() else np.array([np.nan])
            al = res[(g, vi)]["allowed"] & SM["P"]
            w(f"| {names[vi]} | {int(kd.sum())} · {V['B'][kd].sum():+,.0f} $ | {int(ks.sum())} · {V['B'][ks].sum():+,.0f} $ | {np.nanmedian(ep):+.0f} · {np.nanmean(ep):+.0f} | {int(al.sum())} · {V['B'][al].sum():+,.0f} $ |")
        w("")
    # null
    w(f"## {sec}. The shuffle nulls ({nperm} random thinnings of the class's touches to each row's entered size per sample, cap of 25)\n")
    sec += 1
    w("**Null 1 — the class's RESTING touches thinned at random (the resting entry at the level): does the row beat a random sample of the same size of what the resting limit takes?**\n")
    w("| class | row | observed B a fill · P sum | null: B a fill mean · share at or above | null: P sum mean · share at or above | the null holds the rule (above the resting sum and zero in H1c, a, W) |\n|---|---|---|---|---|---|")
    for g in ("rare", "often"):
        for r in range(NR):
            for m in range(NM):
                v = 1 + r * NM + m
                o = res[(g, v)]["o"]
                bpf, bsum, hold = nul[(g, v, 0)]
                ob, os_ = (o["B"], o["Bsum"]) if o["n"] else (float("nan"), 0.0)
                w(f"| {g} | {names[v]} | {ob:+.2f} $ · {os_:+,.0f} $ | {bpf.mean():+.2f} $ · {float((bpf >= ob).mean()) * 100:.1f} % | {bsum.mean():+,.0f} $ · {float((bsum >= os_).mean()) * 100:.1f} % | {float(hold.mean()) * 100:.1f} % of the draws |")
        cnt = nul[(g, "count")]
        obs = sum(1 for r in range(NR) for m in range(NM) if held[(g, 1 + r * NM + m)][0])
        w(f"| {g} | rows holding the rule's sum conditions: observed {obs} of {NR * NM} | | | | the null holds {cnt.mean():.2f} rows on average, {float((cnt >= max(obs, 1)).mean()) * 100:.1f} % of the draws hold at least {max(obs, 1)} |")
    w("")
    w("**Null 2 — the row's wait-only twin (the same delay, no condition) thinned at random: does the reaction pick better touches than a random sample of the same size of the touches the wait takes?**\n")
    w("| class | row | observed B a fill · P sum | its wait twin, all its fills: B a fill · P sum | null: B a fill mean · share at or above | null: P sum mean · share at or above |\n|---|---|---|---|---|---|")
    for g in ("rare", "often"):
        for r in range(NR):
            for m in range(NM):
                v = 1 + r * NM + m
                wv = 1 + 2 * NR * NM + twin[(g, r)] * NM + m
                o, ow = res[(g, v)]["o"], res[(g, wv)]["o"]
                bpf, bsum, _ = nul[(g, v, 1)]
                ob, os_ = (o["B"], o["Bsum"]) if o["n"] else (float("nan"), 0.0)
                w(f"| {g} | {names[v]} | {ob:+.2f} $ · {os_:+,.0f} $ | {ow['B']:+.2f} $ · {ow['Bsum']:+,.0f} $ | {bpf.mean():+.2f} $ · {float((bpf >= ob).mean()) * 100:.1f} % | {bsum.mean():+,.0f} $ · {float((bsum >= os_).mean()) * 100:.1f} % |")
    w("")
    # per coin (the owner's correction: no pooled average as the headline; the per-coin fit in the moment is a separate count)
    w(f"## {sec}. Per coin (P, cap 25, line B at 500 $; shared parameters, the baseline; **the per-coin fit in the moment is NOT in this count**)\n")
    sec += 1
    syms, inv = np.unique(F["sym"], return_inverse=True)
    react_all = [1 + r * NM + m for r in range(NR) for m in range(NM)]

    def per_coin(g, vi):
        tk_ = res[(g, vi)]["take"] & SM["P"]
        return np.bincount(inv[tk_], weights=VV[vi]["B"][tk_], minlength=len(syms)), np.bincount(inv[tk_], minlength=len(syms))
    for g, _ in GROUPS:
        r0, n0 = per_coin(g, 0)
        has = n0 > 0
        w(f"**{g}**: {int(has.sum())} coins with a resting fill; coins UP / DOWN / equal against the resting limit (the reaction row's B sum on the coin above / below / equal to the resting row's, over the coins with a resting fill), and the coins above zero:\n")
        w("| row | coins up | coins down | equal | coins above zero (resting: " + str(int(((r0 > 0) & has).sum())) + ") | coins entered |\n|---|---|---|---|---|---|")
        for vi in react_all:
            rv, nv_ = per_coin(g, vi)
            up, dn = int(((rv > r0 + 1e-9) & has).sum()), int(((rv < r0 - 1e-9) & has).sum())
            w(f"| {names[vi]} | {up} | {dn} | {int(has.sum()) - up - dn} | {int(((rv > 0) & has).sum())} | {int((nv_ > 0).sum())} |")
        w("")
    r0, n0 = per_coin("all", 0)
    rd, nd = per_coin("all", 1)
    rf, nf = per_coin("all", 1 + 1 * NM)
    o_ = np.argsort(-n0)[:25]
    w("The 25 coins with the most resting fills (all fills; the class of a coin changes from day to day): fills · resting B sum | decay / taker | flip / taker | flip / taker against resting\n")
    w("| coin | resting fills · B sum | decay / taker fills · B sum | flip / taker fills · B sum | flip / taker vs resting |\n|---|---|---|---|---|")
    for c in o_:
        w(f"| {syms[c]} | {int(n0[c])} · {r0[c]:+,.0f} $ | {int(nd[c])} · {rd[c]:+,.0f} $ | {int(nf[c])} · {rf[c]:+,.0f} $ | {'up' if rf[c] > r0[c] + 1e-9 else ('down' if rf[c] < r0[c] - 1e-9 else 'equal')} ({rf[c] - r0[c]:+,.0f} $) |")
    w("")
    # wait grid
    w(f"## {sec}. The whole wait-only grid (every touch still open at touch + w, no condition; P, cap 25, B sum · fills · B a fill)\n")
    sec += 1
    w("| class | delay | taker | maker |\n|---|---|---|---|")
    for g, _ in GROUPS:
        for gi in range(NW):
            cells = []
            for m in range(NM):
                x = res[(g, 1 + 2 * NR * NM + gi * NM + m)]["o"]
                cells.append(f"{x['Bsum']:+,.0f} $ · {x['n']} · {x['B']:+.2f} $" if x["n"] else "0")
            w(f"| {g} | {WAITS[gi] / 1000:g} s | {cells[0]} | {cells[1]} |")
    w("")
    w(f"\nWall of this aggregation {time.time() - t0:.0f} s.")
    open(report, "w", encoding="utf-8", newline="").write("\n".join(W) + "\n")
    print(f"report {report}: {len(W)} lines, resting reference differences: class {mis_cls}, exit {mis_xt}, net {mis_net}, B {mis_B}")


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "fills":
        cmd_fills(a[2], a[3], a[4], a[5], a[6])
    elif a[1] == "run":
        cmd_run(a[2], a[3], a[4], int(a[5]), int(a[6]))
    elif a[1] == "agg":
        cmd_agg(a[2], a[3], a[4], a[5], int(a[6]) if len(a) > 6 else 500)
    else:
        sys.exit(__doc__)
