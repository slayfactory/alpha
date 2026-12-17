#!/usr/bin/env python3
"""TK-1125 trailing stops and exits at the return to the live Kalman centre (owner words in `kb/task/TK-1125.md`; this module is a DESCRIPTION on seen data, NOT a registered trial, no engine).
Owner: «трейлы надо сделать и какие нибудь выходы по возврату к калману или под него» · «некоторые открывают сделки, уходят в плюс и потом обратно в минус. это хуета какая то» · «что значит висели 600 секунд?))) зачем?)» ·
«раньше центра и позже центра» · «10% тоже сделай». Turbo-critic on the 13 protect exits (record `t3/tk1125-break-signal-critic-review`): they lost because the stops fire in the FIRST SECOND (breakeven at +10 bps: 5 412 of 7 195 stops
give up 10 925 $; armed after 10 s: -145 .. +633 $), profit in bps is the wrong unit (median way to the centre 139 bps), a partial take filled inside 4 ms on 2 020 of 7 346 takes -> every rule below is written BEFORE its first run:
  (1) every threshold is in the fill's own units: X = a share of the way from the fill to the LIVE centre at the fill, Y = a share of the best profit given back, Z = sigma of the coin (MAD, from the same filter);
  (2) every stop is armed by AGE too: 0 / 1 / 3 / 10 / 30 s after the fill (age 0 = from the first print >= 4 ms after the fill);
  (3) nothing is armed before fill + 4 ms (the order cannot exist earlier); a target that is already marketable when it is placed is a TAKER at the first print (3.5 bps), never a maker inside the latency.

Same fills as `breaks.py` (8 533 fills, 99 coins, 563 episodes, the 600-s base +16 765.91 $; frozen variant, 500 $ a position, maker 1.4 / taker 3.5 bps, latency 4 ms), read from `fills-sorted.pkl` + `hold.pkl` of that run (no later fill of a freed rung).
The LIVE centre = the Kalman filter of `coin_fit.grid_filter` (1-s grid, gain 0.05, innovation clipped at 4 sigma, sigma = MAD) re-run here on the tape of the fill's own days from >= 1 h before the fill: c[s] is decided at u_s from prints
BEFORE u_s and is active from u_s + 4 ms (the same second as the stored `centre`: reconciled in the log, `reconcile.csv`).

Every exit is a primitive of ONE replay pass over the tape of the fill (prints after the fill up to the end of the horizon):
  TARGET q   a limit at p_in + q (c_s - p_in) with c_s the live centre of the second s (the order is REPLACED each second), D = sd (c_s - p_in) > 0 required (no order while the centre is not ahead of the fill), rounded to the tick in favour of
             the passive side; q = 0.10 0.25 0.50 0.75 (short of the centre, «раньше центра»), 1.00 (at it), 1.10 1.25 1.50 2.00 (past it, «позже центра»). Filled by the first print strictly through it by half a tick (maker 1.4, at the price);
             at arming (fill + 4 ms) and at every new order, when the last print known is already through it -> taker at the first print at or after (3.5). The first order exists from fill + 4 ms.
  TRAIL  fix(x, Y, A)  armed once the best open profit (gross bps, prints before the current) >= x * D_fill (x = 0.10 0.25 0.50 of the way from the fill to the live centre at the fill, D_fill = the distance in bps; no such way = never armed) and
                       age >= A; stop when the open profit <= (1 - Y) x the best (Y = 0.25 0.50 0.75). Decision on a print, the exit order arrives 4 ms later: taker at the first print at or after (3.5).
         centre(Z, A)  armed (age >= A, open profit >= the taker break-even fee_in + 3.5 bps) when the price is within Z sigma of the live centre or past it (a return to the Kalman, Z = 0.5 1 2); the stop S = c_s -/+ Z sigma_s only moves toward
                       profit (ratchet), the decision when the price is through S. (the stop «moves with the centre, Z sigma behind»)
         cross(Y, A)   armed (age >= A, open profit >= break-even) when the price crosses the live centre («once the centre is crossed»); then the stop at (1 - Y) x the best profit, Y = 0.25 0.50 0.75.
         A = 0 1 3 10 30 s. 5 x (9 + 3 + 3) = 75 trails. A trail is ADDED to the base exit (the static target of the variant and the horizon) and counts only when its exit print is before the base exit.
  COMBO (q, trail)     half of the position at TARGET q, the other half as the base + the trail; the trail stops whatever is still open (it kills the target half if it fires first). 9 x 75 = 675.
Horizons: h600 = the position is cut by the base 600-s time-out (taker at the first print later than 600 s after the fill) = the row `600-s hold`; hend = no time-out: held to the end of the armed episode (the last wick known + 24 h, not
shorter than the base's own exit and not shorter than 601 s after the fill), marked at taker at the last print = the row `no time-out` (base reference = `hold.pkl`).
Options per horizon: 1 reference + 9 targets + 75 trails + 675 combos = 760; all are written in `rules-<horizon>.csv` (a count of trials: 1 520 rows, none of them chosen by the money of this tape except the per-coin walk-forward).
Per-coin walk-forward («fitted per coin on its earlier bursts only»): at a fill the coin's option with the highest sum of the gain over the reference on the coin's EARLIER fills whose close under BOTH the option and the reference is at or before the
fill's entry time; >= NMIN = 20 such fills, gain > 0 and >= the margin (0 / 100 $) else the reference; families: targets (9), trails (75), combos (675), everything (759).
The 1 805 «in plus then minus» = the fills whose best open profit before the 600-s base exit was >= +10 bps after fees (taker exit) and that closed in minus under the 600-s base (reproduced here: count and $).
Vessels: win > 0 $, small minus -5 .. 0 $, tail < -5 $ (500 $ a position). No average is a result: sums, counts, coins / episodes up / down.
"""
import multiprocessing as mp
import os
import sys
import time

import numba
import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import breaks as bk
import coin_fit as cf
from coin_fit import DAY0, DAY1, DAY_MS, LAT, MK, POS, STEP, TIMEOUT, TK

Q_GRID = (0.10, 0.25, 0.50, 0.75, 1.00, 1.10, 1.25, 1.50, 2.00)
AGES = (0, 1, 3, 10, 30)
FIX_X = (0.10, 0.25, 0.50)
FIX_Y = (0.25, 0.50, 0.75)
CT_Z = (0.5, 1.0, 2.0)
CR_Y = (0.25, 0.50, 0.75)
NMIN = 20
MARGINS = (0.0, 100.0)
WARM_F = 3_600_000                               # ms of tape before the first fill of a stretch (the filter warm-up)
T_END_MS = float((DAY1 + 1) * DAY_MS - 1)        # the last instant of the seen tape (13.11.2026)
MIN_PATH_MS = 601_000                            # the path of a fill reaches at least the 600-s time-out print
MFE_X = 10.0                                     # bps after fees (the 1 805)
HORIZONS = ("h600", "hend")
HNAME = {"h600": "600-s time-out (as the base)", "hend": "no time-out: hold to the target or to the end of the armed episode (mark to the last print)"}


# ---------------------------------------------------------------------------------------------- the rule family
def trail_specs():
    """[(kind, a, b, age_s)]: kind 0 fix (a = x share of the way, b = Y given back), 1 centre (a = Z sigma), 2 cross (b = Y given back)."""
    sp = []
    for A in AGES:
        for x in FIX_X:
            for y in FIX_Y:
                sp.append((0, x, y, A))
        for z in CT_Z:
            sp.append((1, z, 0.0, A))
        for y in CR_Y:
            sp.append((2, 0.0, y, A))
    return sp


def target_name(q):
    if q < 1.0 - 1e-9:
        return f"target {int(round(q * 100))} % of the way to the live centre (short of it)"
    if q < 1.0 + 1e-9:
        return "target at the live centre"
    return f"target past the live centre by {int(round((q - 1) * 100))} % of the way"


def trail_name(sp):
    kind, a, b, age = sp
    if kind == 0:
        return f"trail: armed at {int(round(a * 100))} % of the way to the live centre, {int(round(b * 100))} % of the best profit given back, age >= {age} s"
    if kind == 1:
        return f"centre trail: armed on the return to within {a:g} sigma of the live centre, stop {a:g} sigma behind it (ratchet), age >= {age} s"
    return f"cross trail: armed when the live centre is crossed, {int(round(b * 100))} % of the best profit given back, age >= {age} s"


def build_options():
    """The 760 options: index 0 = the reference (the base of the horizon), then 9 targets, 75 trails, 9 x 75 combos. -> DataFrame (opt, family, name, q, trail, age, tkind)."""
    sp = trail_specs()
    rows = [dict(opt=0, family="ref", name="reference", q=np.nan, trail=-1, age=-1, tkind=-1)]
    for qi, q in enumerate(Q_GRID):
        rows.append(dict(opt=len(rows), family="target", name=target_name(q), q=q, trail=-1, age=-1, tkind=-1))
    for ri, s in enumerate(sp):
        rows.append(dict(opt=len(rows), family="trail", name=trail_name(s), q=np.nan, trail=ri, age=s[3], tkind=s[0]))
    for qi, q in enumerate(Q_GRID):
        for ri, s in enumerate(sp):
            rows.append(dict(opt=len(rows), family="combo", name=f"half at {target_name(q)} + rest on {trail_name(s)}", q=q, trail=ri, age=s[3], tkind=s[0]))
    return pd.DataFrame(rows)


# ---------------------------------------------------------------------------------------------- the replay of one fill
@numba.njit(cache=True)
def replay(t, p, i0, n, sd, p_in, tick, fee_in, t_out, w0, c, sg, qs, tr_kind, tr_a, tr_b, tr_age):
    """All exits of ONE fill in one pass over the prints t[i0:n] (i0 = the entry print, prints are sorted by time); c, sg = the live centre / sigma on the 1-s grid with origin w0 (the order of the second s is active
    from w0 + 1000 s + LAT). tr_age in ms. -> (mfe gross bps before t_out, t600, p600, D_fill bps, tq_t, tq_x, tq_k (0 none, 1 maker at the target, 2 taker), st_t, st_g (gross bps at the exit print), last t, last p)."""
    nq = qs.shape[0]
    nr = tr_kind.shape[0]
    ns = c.shape[0]
    half = 0.5 * tick
    be = fee_in + TK
    tq_t = np.full(nq, np.nan)
    tq_x = np.full(nq, np.nan)
    tq_k = np.zeros(nq, np.int64)
    st_t = np.full(nr, np.nan)
    st_g = np.full(nr, np.nan)
    st_d = np.zeros(nr, np.int64)
    arm = np.zeros(nr, np.int64)
    S = np.zeros(nr)
    te = t[i0]
    ta = te + LAT
    j = i0
    while j < n and t[j] < ta:
        j += 1
    i1 = i0 + 1
    while i1 < n and t[i1] <= te:
        i1 += 1
    s_f = (te - LAT - w0) // STEP
    dbps = 0.0
    if s_f >= 0 and s_f < ns:
        dbps = sd * (c[s_f] - p_in) / p_in * 1e4
    M = -1e18
    mfe = 0.0
    mfe_done = False
    t600 = np.nan
    p600 = np.nan
    s_prev = -1
    ntq = nq
    ntr = nr
    for k in range(i1, n):
        tk = t[k]
        pk = p[k]
        g = sd * (pk - p_in) / p_in * 1e4
        if (not mfe_done) and tk > t_out:
            mfe = M if M > 0.0 else 0.0
            mfe_done = True
        if t600 != t600 and k >= j and tk - te > TIMEOUT:
            t600 = float(tk)
            p600 = pk
        s = (tk - LAT - w0) // STEP
        sok = s >= 0 and s < ns
        if k >= j and ntq > 0 and sok:
            newsec = (k == j) or (s != s_prev)
            s_prev = s
            D = sd * (c[s] - p_in)
            if D > 0.0:
                for q in range(nq):
                    if tq_k[q] != 0:
                        continue
                    L = p_in + sd * qs[q] * D
                    if sd > 0:
                        L = np.ceil(L / tick - 1e-9) * tick
                    else:
                        L = np.floor(L / tick + 1e-9) * tick
                    if newsec and sd * (p[k - 1] - L) > half:
                        tq_k[q] = 2
                        tq_t[q] = float(tk)
                        tq_x[q] = pk
                        ntq -= 1
                    elif sd * (pk - L) > half:
                        tq_k[q] = 1
                        tq_t[q] = float(tk)
                        tq_x[q] = L
                        ntq -= 1
        if ntr > 0:
            age = tk - te
            okc = sok and sg[s] == sg[s]
            for r in range(nr):
                if st_d[r] != 0 or age < tr_age[r]:
                    continue
                kind = tr_kind[r]
                trig = False
                if kind == 0:
                    if dbps > 0.0 and M >= tr_a[r] * dbps and g <= (1.0 - tr_b[r]) * M:
                        trig = True
                elif kind == 1:
                    if okc:
                        if arm[r] == 1:
                            cand = c[s] - sd * tr_a[r] * sg[s]
                            if sd * cand > sd * S[r]:
                                S[r] = cand
                            if sd * (pk - S[r]) <= 0.0:
                                trig = True
                        elif g >= be and sd * (c[s] - pk) <= tr_a[r] * sg[s]:
                            arm[r] = 1
                            S[r] = c[s] - sd * tr_a[r] * sg[s]
                else:
                    if okc:
                        if arm[r] == 1:
                            if g <= (1.0 - tr_b[r]) * M:
                                trig = True
                        elif g >= be and sd * (pk - c[s]) >= 0.0:
                            arm[r] = 1
                if trig:
                    jx = k + 1
                    lim = tk + LAT
                    while jx < n and t[jx] < lim:
                        jx += 1
                    if jx < n:
                        st_t[r] = float(t[jx])
                        st_g[r] = sd * (p[jx] - p_in) / p_in * 1e4
                    st_d[r] = 1
                    ntr -= 1
        if g > M:
            M = g
        if ntq == 0 and ntr == 0 and mfe_done and t600 == t600:
            break
    if not mfe_done:
        mfe = M if M > 0.0 else 0.0
    return mfe, t600, p600, dbps, tq_t, tq_x, tq_k, st_t, st_g, float(t[n - 1]), p[n - 1]


# ---------------------------------------------------------------------------------------------- the tape of one coin
def coin_replay(job):
    """One coin: its fills (dict of arrays, sorted by time) -> the primitives of every fill; the tape days are read once, the filter runs once per stretch of consecutive days."""
    sym, F = job
    n = len(F["t_in"])
    sp = trail_specs()
    qs = np.array(Q_GRID)
    tk_ = np.array([s[0] for s in sp], np.int64)
    ta_ = np.array([s[1] for s in sp])
    tb_ = np.array([s[2] for s in sp])
    tg_ = np.array([max(int(s[3] * 1000), LAT) for s in sp], np.int64)
    nq, nr = len(qs), len(sp)
    R = dict(ok=np.zeros(n, bool), mfe=np.zeros(n), t600=np.full(n, np.nan), p600=np.full(n, np.nan), dbps=np.zeros(n), ln=np.full(n, np.nan), lp=np.full(n, np.nan), endkind=np.zeros(n, np.int64),
             warm=np.zeros(n, bool), tq_t=np.full((n, nq), np.nan), tq_x=np.full((n, nq), np.nan), tq_k=np.zeros((n, nq), np.int64), st_t=np.full((n, nr), np.nan), st_g=np.full((n, nr), np.nan),
             s_f_c=np.full(n, np.nan), nprint=np.zeros(n, np.int64))
    t_in = F["t_in"]
    path_end = np.maximum(np.maximum(F["ep_end"], F["t_out"]), t_in + MIN_PATH_MS)
    need = set()
    for i in range(n):
        a, b = t_in[i] - WARM_F, min(path_end[i], T_END_MS)
        for d in range(int(a // DAY_MS), int(b // DAY_MS) + 1):
            need.add(d)
    tape = cf.CoinTape(sym)
    days = {}
    for d in sorted(need):
        r = tape.day(d)
        if r is not None:
            days[d] = (np.asarray(r[0], dtype=np.int64), np.asarray(r[1], dtype=np.float64) / 1e8)
    runs, cur = [], []
    for d in sorted(days):
        if cur and d != cur[-1] + 1:
            runs.append(cur)
            cur = []
        cur.append(d)
    if cur:
        runs.append(cur)
    for run in runs:
        d_a, d_b = run[0], run[-1]
        a_ms, b_ms = d_a * DAY_MS, (d_b + 1) * DAY_MS - 1
        mine = [i for i in range(n) if d_a <= int(t_in[i] // DAY_MS) <= d_b]
        if not mine:
            continue
        t = np.concatenate([days[d][0] for d in run])
        p = np.concatenate([days[d][1] for d in run])
        w0 = a_ms
        ns = (b_ms + 1 - w0) // STEP
        y, c, sg = cf.grid_filter(t, p, w0, ns)
        for i in mine:
            te = int(t_in[i])
            i0 = int(np.searchsorted(t, te, side="left"))
            if i0 >= len(t) or t[i0] != te:
                continue
            end_eff = min(float(path_end[i]), float(b_ms))
            nn = int(np.searchsorted(t, end_eff, side="right"))
            if nn <= i0 + 1:
                continue
            res = replay(t, p, i0, nn, float(F["sd"][i]), float(F["p_in"][i]), float(F["tick"][i]), float(F["fee_in"][i]), float(F["t_out"][i]), w0, c, sg, qs, tk_, ta_, tb_, tg_)
            R["ok"][i] = True
            R["mfe"][i], R["t600"][i], R["p600"][i], R["dbps"][i] = res[0], res[1], res[2], res[3]
            R["tq_t"][i], R["tq_x"][i], R["tq_k"][i], R["st_t"][i], R["st_g"][i] = res[4], res[5], res[6], res[7], res[8]
            R["ln"][i], R["lp"][i] = res[9], res[10]
            R["endkind"][i] = 0 if path_end[i] <= b_ms else (1 if b_ms >= T_END_MS - 1 else 2)
            R["warm"][i] = (te - a_ms) >= WARM_F or a_ms <= DAY0 * DAY_MS
            sf = (te - LAT - w0) // STEP
            R["s_f_c"][i] = c[sf] if 0 <= sf < len(c) else np.nan
            R["nprint"][i] = nn - i0
    return sym, R


def fills_arrays(fl, hd):
    keys = ("t_in", "p_in", "t_out", "sd", "tick", "fee_in", "ep_end")
    F = {k: fl[k].to_numpy(dtype=np.float64) for k in keys}
    F["t_exit_nt"] = hd["t_exit_nt"].to_numpy(dtype=np.float64)
    return F


def stage_replay(out, nproc, only=None):
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl").reset_index(drop=True)
    hd = pd.read_pickle(f"{out}/hold.pkl").reset_index(drop=True)
    assert len(fl) == len(hd)
    jobs = []
    for s, g in fl.groupby("sym"):
        if only and s not in only:
            continue
        ix = g.index.to_numpy()
        F = fills_arrays(g, hd.loc[ix])
        jobs.append((s, F, ix))
    jobs.sort(key=lambda j: -len(j[2]))
    t0 = time.time()
    n = len(fl)
    sp = trail_specs()
    P = dict(ok=np.zeros(n, bool), mfe=np.zeros(n), t600=np.full(n, np.nan), p600=np.full(n, np.nan), dbps=np.zeros(n), ln=np.full(n, np.nan), lp=np.full(n, np.nan), endkind=np.zeros(n, np.int64),
             warm=np.zeros(n, bool), tq_t=np.full((n, len(Q_GRID)), np.nan), tq_x=np.full((n, len(Q_GRID)), np.nan), tq_k=np.zeros((n, len(Q_GRID)), np.int64), st_t=np.full((n, len(sp)), np.nan),
             st_g=np.full((n, len(sp)), np.nan), s_f_c=np.full(n, np.nan), nprint=np.zeros(n, np.int64))
    ixs = {s: ix for s, _, ix in jobs}
    with mp.Pool(nproc) as pool:
        for k, (s, R) in enumerate(pool.imap_unordered(coin_replay, [(s, F) for s, F, _ in jobs])):
            ix = ixs[s]
            for key in P:
                P[key][ix] = R[key]
            if k % 10 == 0:
                print(f"replay {k + 1} / {len(jobs)} coins, {time.time() - t0:.0f} s", flush=True)
    np.savez_compressed(f"{out}/primitives{'-smoke' if only else ''}.npz", **P)
    print(f"replay done: fills {n}, tape ok {int(P['ok'].sum())}, prints scanned {int(P['nprint'].sum())}, warm-up short for {int((P['ok'] & ~P['warm']).sum())}, wall {time.time() - t0:.0f} s", flush=True)


# ---------------------------------------------------------------------------------------------- the options of one horizon, from the primitives
def gbps(x, sd, p_in):
    return sd * (x - p_in) / p_in * 1e4


def horizon_options(P, B, h, opts):
    """P = primitives, B = base arrays (t_in, p_in, sd, fee_in, t_out, net_bps, t_exit_nt, usd_nt, end_nt). -> USD (n, K), TEX (n, K) exit time (the later half for a combo), END (n, K) closed by the horizon (time-out / mark)."""
    n = len(B["t_in"])
    sp = trail_specs()
    nq, nr = len(Q_GRID), len(sp)
    sd, p_in, fee = B["sd"][:, None], B["p_in"][:, None], B["fee_in"][:, None]
    # the reference = the base of the horizon
    if h == "h600":
        bt = B["t_out"].copy()
        bb = B["net_bps"].copy()
        bend = B["how"] >= 2
    else:
        bt = B["t_exit_nt"].copy()
        bb = B["usd_nt"] / POS * 1e4
        bend = np.isin(B["kind_nt"], ("episode end", "tape end"))
    # the target rules: the target or the horizon (replace the static target of the base)
    tgx = gbps(P["tq_x"], sd, p_in)
    tg_bps = np.where(P["tq_k"] == 1, tgx - fee - MK, tgx - fee - TK)
    has = P["tq_k"] > 0
    t600 = P["t600"][:, None]
    if h == "h600":
        use = has & (np.isnan(t600) | (P["tq_t"] <= t600))
        mark_t = np.where(np.isnan(t600), P["ln"][:, None], t600)
        mark_b = np.where(np.isnan(t600), gbps(P["lp"][:, None], sd, p_in), gbps(P["p600"][:, None], sd, p_in)) - fee - TK
    else:
        use = has
        mark_t = P["ln"][:, None] + np.zeros((n, nq))
        mark_b = gbps(P["lp"][:, None], sd, p_in) - fee - TK + np.zeros((n, nq))
    E_t = np.where(use, P["tq_t"], mark_t)
    E_b = np.where(use, tg_bps, mark_b)
    E_end = ~use
    # the trails on the base
    st_t = P["st_t"]
    st_b = P["st_g"] - fee - TK
    sf = ~np.isnan(st_t) & (st_t < bt[:, None])
    R_t = np.where(sf, st_t, bt[:, None])
    R_b = np.where(sf, st_b, bb[:, None])
    R_end = np.where(sf, False, bend[:, None])
    K = len(opts)
    U = np.zeros((n, K))
    T = np.zeros((n, K))
    EN = np.zeros((n, K), bool)
    U[:, 0], T[:, 0], EN[:, 0] = bb, bt, bend
    U[:, 1:1 + nq], T[:, 1:1 + nq], EN[:, 1:1 + nq] = E_b, E_t, E_end
    o = 1 + nq
    U[:, o:o + nr], T[:, o:o + nr], EN[:, o:o + nr] = R_b, R_t, R_end
    o += nr
    for qi in range(nq):
        a_stop = ~np.isnan(st_t) & (st_t < E_t[:, qi][:, None])
        A_t = np.where(a_stop, st_t, E_t[:, qi][:, None])
        A_b = np.where(a_stop, st_b, E_b[:, qi][:, None])
        A_end = np.where(a_stop, False, E_end[:, qi][:, None])
        U[:, o:o + nr] = 0.5 * A_b + 0.5 * R_b
        T[:, o:o + nr] = np.maximum(A_t, R_t)
        EN[:, o:o + nr] = A_end | R_end
        o += nr
    return U * POS / 1e4, T, EN


# ---------------------------------------------------------------------------------------------- the per-coin walk-forward
def walk_forward(coin, t_in, TEX, USD, fam, nmin=NMIN, margin=0.0):
    """USD (n, K) $ of every fill under every option, TEX (n, K) exit time; column 0 = the reference. For each fill, among the options of `fam`: the one with the highest gain over the reference summed over the coin's EARLIER fills
    whose close under BOTH it and the reference is at or before this fill's entry; >= nmin such fills, gain > 0 and >= margin, else the reference. -> chosen (n,) column, usd (n,), nclosed (n,) closed fills behind the choice."""
    n = USD.shape[0]
    chosen = np.zeros(n, int)
    ncl = np.zeros(n, int)
    for c in np.unique(coin):
        ix = np.nonzero(coin == c)[0]
        ti = t_in[ix]
        best_g = np.full(len(ix), -np.inf)
        best_k = np.zeros(len(ix), int)
        best_n = np.zeros(len(ix), int)
        for k in fam:
            tm = np.maximum(TEX[ix, k], TEX[ix, 0])
            d = USD[ix, k] - USD[ix, 0]
            o = np.argsort(tm, kind="stable")
            cs = np.concatenate([[0.0], np.cumsum(d[o])])
            m = np.searchsorted(tm[o], ti, side="right")
            g = cs[m]
            ok = (m >= nmin) & (g > 0.0) & (g >= margin) & (g > best_g)
            best_g[ok] = g[ok]
            best_k[ok] = k
            best_n[ok] = m[ok]
        chosen[ix] = best_k
        ncl[ix] = best_n
    return chosen, USD[np.arange(n), chosen], ncl


# ---------------------------------------------------------------------------------------------- the numbers of a column
def row_stats(u, ref, b6, tex, t_in, S1805, buck, coin_code, ep_code, ncoin, nep, end=None, vid=None):
    """Sums and counts of one option (u = its $ per fill) against the reference of the horizon (ref) and the 600-s base (b6). No average."""
    d = u - ref
    d6 = u - b6
    r = dict(n=len(u), usd=float(u.sum()), d_ref=float(d.sum()), d_base600=float(d6.sum()), changed=int((np.abs(d) > 1e-9).sum()))
    for nm, mask in (("win", u > 0), ("small", (u <= 0) & (u >= bk.TAIL_USD)), ("tail", u < bk.TAIL_USD)):
        r[f"{nm} n"] = int(mask.sum())
        r[f"{nm} $"] = float(u[mask].sum())
    for key, codes, m in (("coin", coin_code, ncoin), ("ep", ep_code, nep)):
        s = np.bincount(codes, weights=d, minlength=m)
        r[f"{key}s up"], r[f"{key}s down"] = int((s > 1e-9).sum()), int((s < -1e-9).sum())
    tw = bk.tails_wins(ref, u, np.abs(d) > 1e-9)
    for k_ in ("tail cut n", "tail cut $ change", "win cut n", "win cut $ change", "tails cut, now not a tail n", "wins cut, now <= 0 n", "wins cut, now <= 0 $ change"):
        r[k_] = tw[k_]
    imp = S1805 & (d6 > 1e-9)
    wrs = S1805 & (d6 < -1e-9)
    W = b6 > 0
    cut = W & (d6 < -1e-9)
    r["1805 saved n"], r["1805 saved $"] = int(imp.sum()), float(d6[imp].sum())
    r["1805 in plus now n"] = int((S1805 & (u > 0)).sum())
    r["1805 worse n"], r["1805 worse $"] = int(wrs.sum()), float(d6[wrs].sum())
    r["base wins cut n"], r["base wins cut $"] = int(cut.sum()), float(d6[cut].sum())
    r["base wins now <= 0 n"] = int((W & (u <= 0)).sum())
    for b in range(4):
        m = buck == b
        r[f"wick{b} d_base600 $"] = float(d6[m].sum())
    if vid is not None:
        r["d_ref resting (v0, v1) $"] = float(d[vid < 2].sum())
        r["d_ref virtual (v2, v3) $"] = float(d[vid >= 2].sum())
    hold = (tex - t_in) / 1000.0
    r["hold p50 s"], r["hold p90 s"], r["hold max s"] = float(np.percentile(hold, 50)), float(np.percentile(hold, 90)), float(hold.max())
    r["held > 1 h n"] = int((hold > 3600).sum())
    r["peak open"] = bk.peak_open(t_in, tex)
    r["last half closed after fill, min ms"] = float((tex - t_in).min())
    if end is not None:
        r["closed by the horizon n"] = int(end.sum())
        r["closed by the horizon $"] = float(u[end].sum())
    return r


# ---------------------------------------------------------------------------------------------- the base, the reconcile, the tables
def load_base(out):
    fl = pd.read_pickle(f"{out}/fills-sorted.pkl").reset_index(drop=True)
    hd = pd.read_pickle(f"{out}/hold.pkl").reset_index(drop=True)
    B = dict(t_in=fl["t_in"].to_numpy(float), p_in=fl["p_in"].to_numpy(float), sd=fl["sd"].to_numpy(float), fee_in=fl["fee_in"].to_numpy(float), t_out=fl["t_out"].to_numpy(float),
             net_bps=fl["net"].to_numpy(float), how=fl["how"].to_numpy(int), t_exit_nt=hd["t_exit_nt"].to_numpy(float), usd_nt=hd["usd_nt"].to_numpy(float), kind_nt=hd["kind"].to_numpy(object))
    return fl, hd, B


def reconcile(fl, hd, B, P):
    """Checks of the replay against what is stored (every line is a count, written to reconcile.csv)."""
    rows = []

    def add(k, v):
        rows.append((k, v))
        print(f"reconcile: {k} = {v}", flush=True)

    ok = P["ok"]
    add("fills", len(fl))
    add("tape ok (entry print found, path read)", int(ok.sum()))
    add("path ends: episode end / tape end / gap", f"{int((ok & (P['endkind'] == 0)).sum())} / {int((ok & (P['endkind'] == 1)).sum())} / {int((ok & (P['endkind'] == 2)).sum())}")
    add("filter warm-up < 1 h before the fill", int((ok & ~P["warm"]).sum()))
    ex_fee = np.where(B["how"] == 0, MK, TK)
    xb = gbps(fl["p_out"].to_numpy(float), B["sd"], B["p_in"]) - B["fee_in"] - ex_fee
    add("base net recomputed from p_in / p_out / how: max |diff| bps", float(np.abs(xb - B["net_bps"]).max()))
    m2 = ok & (B["how"] == 2)
    add("time-out fills (how 2): my 600-s print equals the stored exit time and price", f"{int((m2 & (P['t600'] == B['t_out']) & (np.abs(P['p600'] - fl['p_out'].to_numpy(float)) <= 1e-9 * np.abs(P['p600']))).sum())} of {int(m2.sum())}")
    mfe_after = P["mfe"] - B["fee_in"] - TK
    S = ok & (mfe_after >= MFE_X) & (fl["usd"].to_numpy(float) < 0)
    add("fills with the best open profit >= +10 bps after fees that closed in minus (1 805 in breaks.py)", f"{int(S.sum())}, {float(fl['usd'].to_numpy(float)[S].sum()):.2f} $")
    add("fills that reached +10 bps after fees (8 222 in breaks.py)", int((ok & (mfe_after >= MFE_X)).sum()))
    rest = ok & (fl["vid"].to_numpy(int) < 2)
    cen = fl["centre"].to_numpy(float)
    tick = fl["tick"].to_numpy(float)
    dif = np.abs(P["s_f_c"] - cen)
    add("resting fills: my live centre of the fill second equals the stored centre within 1 tick", f"{int((rest & (dif <= tick)).sum())} of {int(rest.sum())}")
    add("resting fills: ... within 1e-6 of the price", f"{int((rest & (dif <= 1e-6 * B['p_in'])).sum())} of {int(rest.sum())}")
    virt = ok & (fl["vid"].to_numpy(int) >= 2)
    add("virtual fills: ... within 1 tick (the decision second can be earlier)", f"{int((virt & (dif <= tick)).sum())} of {int(virt.sum())}")
    add("fills without a way to the live centre at the fill (D <= 0: no x-trail, no target at arming)", int((ok & (P["dbps"] <= 0)).sum()))
    tq_ms = P["tq_t"] - B["t_in"][:, None]
    st_ms = P["st_t"] - B["t_in"][:, None]
    add("earliest target exit after the fill, ms (>= 4 by construction)", float(np.nanmin(tq_ms)))
    add("earliest stop exit after the fill, ms (>= 8: the decision print >= 4 ms, the order 4 ms later)", float(np.nanmin(st_ms)))
    add("target exits within 20 ms of the fill, all q", int(np.nansum(tq_ms <= 20)))
    add("target exits that were marketable when placed (taker) / maker, all q", f"{int((P['tq_k'] == 2).sum())} / {int((P['tq_k'] == 1).sum())}")
    add("target exits per q (maker + taker, within the path)", ", ".join(f"{q:g}: {int((P['tq_k'][:, i] > 0).sum())}" for i, q in enumerate(Q_GRID)))
    return pd.DataFrame(rows, columns=["check", "value"])


def label_codes(x):
    codes, uniq = pd.factorize(pd.Series(x))
    return codes.astype(np.int64), list(uniq)


def md_table(df, fmt=None):
    return bk.md_table(df, fmt)


def vessel_counts(u):
    return int((u > 0).sum()), int(((u <= 0) & (u >= bk.TAIL_USD)).sum()), int((u < bk.TAIL_USD).sum())


def long_group(keys, ref, new, label, name):
    """Per coin / episode: fills, reference $, option $, change, wins / small minus / tails of both."""
    df = pd.DataFrame({"k": keys, "ref": ref, "new": new})
    rows = []
    for k, g in df.groupby("k"):
        rw, rs, rt = vessel_counts(g["ref"].to_numpy())
        nw, ns_, nt = vessel_counts(g["new"].to_numpy())
        rows.append(dict(**{name: k}, option=label, fills=len(g), ref_usd=g["ref"].sum(), usd=g["new"].sum(), change=g["new"].sum() - g["ref"].sum(),
                         ref_wins=rw, ref_small=rs, ref_tails=rt, wins=nw, small=ns_, tails=nt))
    return rows


def stage_agg(out, kb):
    t0 = time.time()
    fl, hd, B = load_base(out)
    P = dict(np.load(f"{out}/primitives.npz"))
    rec = reconcile(fl, hd, B, P)
    os.makedirs(kb, exist_ok=True)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    opts = build_options()
    K = len(opts)
    sp = trail_specs()
    u600 = fl["usd"].to_numpy(float)
    mfe_after = P["mfe"] - B["fee_in"] - TK
    S1805 = P["ok"] & (mfe_after >= MFE_X) & (u600 < 0)
    buck = bk.bucket_of(fl["d_wick_s"].to_numpy(float))
    vid = fl["vid"].to_numpy(int)
    coin_code, coin_lab = label_codes(fl["sym"].to_numpy())
    ep_code, ep_lab = label_codes(fl["ep"].to_numpy())
    coin = coin_code
    t_in = B["t_in"]
    tabs = {}
    for h in HORIZONS:
        U, T, EN = horizon_options(P, B, h, opts)
        ref = U[:, 0]
        rows = []
        for k in range(K):
            r = row_stats(U[:, k], ref, u600, T[:, k], t_in, S1805, buck, coin_code, ep_code, len(coin_lab), len(ep_lab), EN[:, k], vid)
            r.update(opts.iloc[k].to_dict())
            rows.append(r)
        R = pd.DataFrame(rows)
        lead = ["opt", "family", "name", "q", "trail", "tkind", "age"]
        R = R[lead + [c for c in R.columns if c not in lead]]
        R.to_csv(f"{kb}/rules-{h}.csv", index=False)
        # wick split: per option x bucket
        wr = []
        for k in range(K):
            for b in range(4):
                m = buck == b
                wr.append(dict(opt=k, name=opts.at[k, "name"], bucket=bk.BN[b], fills=int(m.sum()), ref_usd=float(ref[m].sum()), usd=float(U[m, k].sum()), change=float((U[m, k] - ref[m]).sum()),
                               change_vs_600=float((U[m, k] - u600[m]).sum())))
        pd.DataFrame(wr).to_csv(f"{kb}/by-wick-{h}.csv", index=False)
        # per coin / per episode, the change of every option against the reference (wide)
        dd = pd.DataFrame(U - ref[:, None], columns=[f"o{k}" for k in range(K)])
        pc = dd.groupby(fl["sym"].to_numpy()).sum()
        pc.insert(0, "ref_usd", pd.Series(ref).groupby(fl["sym"].to_numpy()).sum())
        pc.insert(0, "fills", pd.Series(ref).groupby(fl["sym"].to_numpy()).size())
        pc.to_csv(f"{kb}/per-coin-{h}.csv.gz")
        pe = dd.groupby(fl["ep"].to_numpy()).sum()
        pe.insert(0, "ref_usd", pd.Series(ref).groupby(fl["ep"].to_numpy()).sum())
        pe.insert(0, "fills", pd.Series(ref).groupby(fl["ep"].to_numpy()).size())
        pe.to_csv(f"{kb}/per-episode-{h}.csv.gz")
        # the age rows: the same trail at every age next to each other
        tr = R[R["family"] == "trail"].copy()
        tr["rule"] = [("fix x%.2f Y%.2f" % (sp[int(i)][1], sp[int(i)][2])) if sp[int(i)][0] == 0 else (("centre Z%g" % sp[int(i)][1]) if sp[int(i)][0] == 1 else ("cross Y%.2f" % sp[int(i)][2])) for i in tr["trail"]]
        ag = tr.pivot_table(index="rule", columns="age", values=["d_ref", "1805 saved n", "1805 saved $", "base wins cut n", "base wins cut $", "changed"], aggfunc="first")
        ag.columns = [f"{a} age {b} s" for a, b in ag.columns]
        ag.to_csv(f"{kb}/age-rows-{h}.csv")
        # the walk-forward
        fams = {"targets": list(range(1, 10)), "trails": list(range(10, 85)), "combos": list(range(85, K)), "everything": list(range(1, K))}
        wf, chosen_rows, fw = [], [], pd.DataFrame({"sym": fl["sym"], "ep": fl["ep"], "t_in": t_in})
        selected = {}
        for fam, cols in fams.items():
            for mg in MARGINS:
                ch, usd, ncl = walk_forward(coin, t_in, T, U, cols, NMIN, mg)
                tex = T[np.arange(len(ch)), ch]
                en = EN[np.arange(len(ch)), ch]
                r = row_stats(usd, ref, u600, tex, t_in, S1805, buck, coin_code, ep_code, len(coin_lab), len(ep_lab), en, vid)
                r.update(dict(family=fam, margin=mg, switched=int((ch != 0).sum()), coins_switched=int(pd.Series(coin[ch != 0]).nunique())))
                wf.append(r)
                vc = pd.Series(ch[ch != 0]).value_counts()
                for k, v in vc.items():
                    chosen_rows.append(dict(family=fam, margin=mg, opt=int(k), name=opts.at[int(k), "name"], fills=int(v)))
                fw[f"{fam}_m{int(mg)}_opt"] = ch
                fw[f"{fam}_m{int(mg)}_usd"] = usd
                selected[f"walk-forward {fam} margin {int(mg)}"] = usd
        W = pd.DataFrame(wf)
        W.to_csv(f"{kb}/walkforward-{h}.csv", index=False)
        pd.DataFrame(chosen_rows).to_csv(f"{kb}/walkforward-chosen-{h}.csv", index=False)
        fw.to_csv(f"{kb}/fills-walkforward-{h}.csv.gz", index=False)
        # per coin / per episode vessels of the selected options
        sel = {"reference": ref}
        for qi in range(len(Q_GRID)):
            sel[opts.at[1 + qi, "name"]] = U[:, 1 + qi]
        for fam in ("trail", "combo"):
            top = R[R["family"] == fam].sort_values("usd", ascending=False).head(3)
            for _, rr in top.iterrows():
                sel[f"best {fam} #{int(rr['opt'])}: {rr['name']}"] = U[:, int(rr["opt"])]
        sel.update(selected)
        lc, le = [], []
        for lab, u in sel.items():
            lc += long_group(fl["sym"].to_numpy(), ref, u, lab, "coin")
            le += long_group(fl["ep"].to_numpy(), ref, u, lab, "episode")
        pd.DataFrame(lc).to_csv(f"{kb}/per-coin-selected-{h}.csv", index=False)
        pd.DataFrame(le).to_csv(f"{kb}/per-episode-selected-{h}.csv", index=False)
        tabs[h] = (R, W, ref)
        print(f"agg {h}: options {K}, reference {ref.sum():.2f} $, wall {time.time() - t0:.0f} s", flush=True)
    stage_report(out, kb, tabs, rec, S1805, u600)
    print(f"agg done, wall {time.time() - t0:.0f} s", flush=True)


def stage_report(out, kb, tabs, rec, S1805, u600):
    L = []
    L.append("# TK-1125 trailing stops and exits at the return to the live Kalman centre (executor, 17.12.2026)\n")
    L.append("Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. Same 8 533 fills as `breaks.py`, frozen variant, 500 $, maker 1.4 / taker 3.5 bps, latency 4 ms. No average is a result: sums, counts, coins / episodes up / down.\n")
    L.append("Rules (written before the run, see the module docstring): targets at 10 / 25 / 50 / 75 % of the way to the live centre, at it, past it by 10 / 25 / 50 / 100 %; trails fix(x, Y) / centre(Z) / cross(Y) with age 0 / 1 / 3 / 10 / 30 s; combos = half at a target + rest on a trail. 760 options a horizon, 2 horizons = 1 520 rows (trials).\n")
    L.append("## Reconcile\n")
    L.append(md_table(rec))
    for h in HORIZONS:
        R, W, ref = tabs[h]
        L.append(f"\n## Horizon `{h}`: {HNAME[h]}; reference {ref.sum():.0f} $ (the 600-s base {u600.sum():.0f} $)\n")
        cols = ["name", "usd", "d_ref", "coins up", "coins down", "eps up", "eps down", "tail cut n", "tail cut $ change", "win cut n", "win cut $ change", "1805 saved n", "1805 saved $", "base wins cut n", "base wins cut $", "hold p90 s", "peak open"]
        rr = R.copy()
        fm = {c: "{:,.0f}" for c in cols if c != "name"}
        L.append("### Targets (all 9)\n")
        L.append(md_table(rr[rr["family"] == "target"][cols], fm))
        L.append("\n### Trails by age (change against the reference, $; the same rule at 0 / 1 / 3 / 10 / 30 s)\n")
        ag = pd.read_csv(f"{kb}/age-rows-{h}.csv")
        L.append(md_table(ag[["rule"] + [c for c in ag.columns if c.startswith("d_ref")]], {c: "{:,.0f}" for c in ag.columns if c.startswith("d_ref")}))
        L.append("\n### Trails: the 8 best by money (change against the reference)\n")
        L.append(md_table(rr[rr["family"] == "trail"].sort_values("usd", ascending=False).head(8)[cols], fm))
        L.append("\n### Combos: the 8 best by money\n")
        L.append(md_table(rr[rr["family"] == "combo"].sort_values("usd", ascending=False).head(8)[cols], fm))
        L.append("\n### Walk-forward per coin (the choice among a family, earlier closed fills of the coin only)\n")
        wc = ["family", "margin", "usd", "d_ref", "switched", "coins up", "coins down", "eps up", "eps down", "tail cut n", "tail cut $ change", "win cut n", "win cut $ change", "1805 saved n", "1805 saved $", "base wins cut n", "base wins cut $"]
        L.append(md_table(W[wc], {c: "{:,.0f}" for c in wc if c not in ("family",)}))
    with open(f"{kb}/exits-trail-report.md", "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "replay":
        stage_replay(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4, set(sys.argv[4].split(",")) if len(sys.argv) > 4 else None)
    elif cmd == "agg":
        stage_agg(sys.argv[2], sys.argv[3])
    else:
        raise SystemExit(f"unknown command {cmd}")
