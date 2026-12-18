#!/usr/bin/env python3
"""TK-1125 E2: more exit families on the E1 composed base, in ONE pass (kernel). The candidates are `wick_e1_kernel.gen_candidates` unchanged (entries do not depend on the exit, so one pass covers every rule); only the walker is new: `walk_rule2` = `wick_e1_kernel.walk_rule` plus
Owner: «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру».
  ctr_mode 1  centre FROZEN at the leg start: the resting limit sits at gc[decision second - lag] (lag = rp[11] seconds; the leg start = the start of the 10-s window that makes the rung: lag 10; 30 and 60 are the curve) for the whole life, rounded to the passive side
  ctr_mode 2  PARTIAL distance to the live centre: the limit sits at entry + f x (live centre - entry), f = rp[11] (0.25 / 0.5 / 0.75), re-pegged every second as the live centre is
  take_mode 3 fixed profit in % of the entry price (rp[2] = x %): a maker take at entry x (1 + sd x x / 100); ONE resting order = the nearer to the entry of the take and the target (as E1)
  take_mode 4 take in NATR units (rp[2] = x): a maker take at entry + sd x x x NATR x entry (NATR = the project's: the mean true range of the 180 one-minute candles before the minute of the decision second, as a fraction of the previous close)
  stop_nat    taker stop at a x NATR x entry beyond the entry (rp[12] = a), as the stop of E1 (arrives lat later, first print at or after is the exit, how 8); with a d-stop also on, the nearer to the entry wins
  tcap        time cap on the centre exit: after cap = m x (the coin's own median time-to-centre) from the fill a market order is sent, it arrives lat later, the first print at or after is the exit (taker, how 14); rp[13] = 1 in-sample median (the coin's median over ALL its month base fills of t_exit0 - t_in, seen data), 2 causal
                (the median over the coin's base fills already closed at the entry, at least 5, else no cap); rp[14] = m
Parameters rp (NP2 = 16): 0..9 as E1 (stop_k, take_mode, take_x, ts_a, ts_b, tti_k, ttii_f, ttii_k, be_a, cut_k); 10 ctr_mode, 11 ctr_f (fraction or lag in s), 12 stop_nat, 13 tcap_mode, 14 tcap_m, 15 spare. With rp[10:] = 0 the walker is `walk_rule` exactly (the unit test).
how codes as E1 plus 14 = time cap."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_e1_kernel import gen_candidates, LEDGER  # noqa: F401  (re-exported: the composed base of E1)

NP2 = 16


@numba.njit(cache=True)
def walk_rule2(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, dist, unit, sec, natp, tcap_is, tcap_c, rp):
    """One position (entered at print ie, maker) under the rule rp -> (kx, xp, how, net bps, mfe, mae, cut flag).
    sec = the decision second index (for the frozen centre), natp = NATR x entry price (NaN: unknown, the NATR parts are off), tcap_is / tcap_c = the coin's own median time-to-centre in ms (in-sample / causal; NaN: no cap)."""
    half = 0.5 * tick
    te = t[ie]
    ta = te + lat
    ns = gc.shape[0]
    stop_k = rp[0]
    take_mode = rp[1]
    take_x = rp[2]
    ts_a = rp[3]
    ts_b = rp[4]
    tti_k = rp[5]
    ttii_f = rp[6]
    ttii_k = rp[7]
    be_a = rp[8]
    cut_k = rp[9]
    ctr_mode = rp[10]
    ctr_f = rp[11]
    stop_nat = rp[12]
    tcap_mode = rp[13]
    tcap_m = rp[14]
    nat_ok = natp == natp and natp > 0.0
    has_sl = stop_k > 0.0 or (stop_nat > 0.0 and nat_ok)
    has_tp = (take_mode > 0.0 and take_mode < 4.0) or (take_mode == 4.0 and nat_ok)
    has_ts = ts_b > 0.0
    has_tti = tti_k > 0.0
    has_ttii = ttii_k > 0.0
    has_be = be_a > 0.0
    has_cut = cut_k > 0.0
    capms = 0.0
    if tcap_mode == 1.0 and tcap_is == tcap_is:
        capms = tcap_m * tcap_is
    elif tcap_mode == 2.0 and tcap_c == tcap_c:
        capms = tcap_m * tcap_c
    has_tc = capms > 0.0
    tc_t = te + capms
    sl = 0.0
    if stop_k > 0.0:
        sl = entry_p - sd * stop_k * dist
    if stop_nat > 0.0 and nat_ok:
        sl2 = entry_p - sd * stop_nat * natp
        if stop_k <= 0.0 or sd * (sl2 - sl) > 0.0:                  # the nearer to the entry
            sl = sl2
    tp = 0.0
    if has_tp:
        if take_mode == 1.0:
            tp = tick_round(entry_p + sd * take_x * dist, sd, tick)
        elif take_mode == 2.0:
            tp = tick_round(entry_p + sd * take_x * unit, sd, tick)
        elif take_mode == 3.0:
            tp = tick_round(entry_p * (1.0 + sd * take_x * 0.01), sd, tick)
        else:
            tp = tick_round(entry_p + sd * take_x * natp, sd, tick)
    frz = 0.0
    if ctr_mode == 1.0:
        sf0 = sec - int(ctr_f)
        if sf0 < 0:
            sf0 = 0
        if sf0 >= ns:
            sf0 = ns - 1
        frz = tick_round(gc[sf0], sd, tick)
    cutl = entry_p - sd * cut_k * dist
    bel = entry_p * (1.0 + sd * (MK + TK) * 1e-4)
    j = ie
    while j < n and t[j] < ta:
        j += 1
    best = 0.0
    worst = 0.0
    for q in range(ie, min(j, n)):
        e = sd * (p[q] - entry_p)
        if e > best:
            best = e
        if e < worst:
            worst = e
    bl = 0.0
    wl = 0.0
    ql = ie
    mfe = 0.0
    mae = 0.0
    kx = -1
    xp = 0.0
    how = 0
    fee = MK
    cut_done = False
    cut_pend = -1
    cut_p = 0.0
    if j >= n:
        kx = n - 1
        xp = p[n - 1]
        how = 3
        fee = TK
    else:
        tg0 = tgt
        if ctr_mode == 1.0:
            tg0 = frz
        elif ctr_mode == 2.0:
            tg0 = tick_round(entry_p + ctr_f * (tgt - entry_p), sd, tick)
        if has_tp and sd * (tp - tg0) < 0.0:
            tg0 = tp
        if sd * (p[j - 1] - tg0) > half:
            kx = j
            xp = p[j]
            how = 1
            fee = TK
            r = sd * (p[j] - entry_p) / entry_p * 1e4
            if r > mfe:
                mfe = r
            if r < mae:
                mae = r
        else:
            k = j
            while k < n:
                if cut_pend == k:
                    cut_p = p[k]
                    cut_done = True
                    cut_pend = -1
                if ctr_mode == 1.0:
                    tg = frz
                else:
                    s = int((t[k] - lat - w0) // STEP)
                    if s < 0:
                        s = 0
                    if s >= ns:
                        s = ns - 1
                    if ctr_mode == 2.0:
                        tg = tick_round(lref + ctr_f * (gc[s] - lref), sd, tick)
                    else:
                        tg = tick_round(lref + 1.0 * (gc[s] - lref), sd, tick)
                eff = tg
                how_e = 0
                if has_tp and sd * (tp - eff) < 0.0:
                    eff = tp
                    how_e = 7
                if has_tti:
                    tz0 = t[k] - lat
                    while ql < k and t[ql] <= tz0:
                        e = sd * (p[ql] - entry_p)
                        if e > bl:
                            bl = e
                        if e < wl:
                            wl = e
                        ql += 1
                    lvl = tick_round(entry_p + sd * (wl + tti_k * unit), sd, tick)
                    if sd * (lvl - eff) < 0.0:
                        eff = lvl
                        how_e = 10
                e = sd * (p[k] - entry_p)
                r = e / entry_p * 1e4
                if r > mfe:
                    mfe = r
                if r < mae:
                    mae = r
                if sd * (p[k] - eff) > half:
                    kx = k
                    xp = eff
                    how = how_e
                    fee = MK
                    break
                trig = 0
                if has_sl and sd * (p[k] - sl) <= 0.0:
                    trig = 8
                elif has_ts and best >= ts_a * dist and sd * (p[k] - (entry_p + sd * (best - ts_b * dist))) <= 0.0:
                    trig = 12
                elif has_be and best >= be_a * dist and sd * (p[k] - bel) <= 0.0:
                    trig = 13
                elif has_ttii and best >= ttii_f * dist and sd * (p[k] - (entry_p + sd * (best - ttii_k * unit))) <= 0.0:
                    trig = 11
                elif has_tc and t[k] >= tc_t:
                    trig = 14
                if trig > 0:
                    if trig == 14:
                        tz = tc_t + lat                            # the order was sent at the cap time, not at the print that shows the time has passed
                        m = k
                    else:
                        tz = t[k] + lat
                        m = k + 1
                    while m < n and t[m] < tz:
                        r = sd * (p[m] - entry_p) / entry_p * 1e4
                        if r > mfe:
                            mfe = r
                        if r < mae:
                            mae = r
                        if cut_pend == m:                          # a cut order that arrives before the exit order: the half goes first
                            cut_p = p[m]
                            cut_done = True
                            cut_pend = -1
                        m += 1
                    if m >= n:
                        kx = n - 1
                        xp = p[n - 1]
                        how = 3
                    else:
                        if cut_pend == m:
                            cut_p = p[m]
                            cut_done = True
                            cut_pend = -1
                        kx = m
                        xp = p[m]
                        how = trig
                        r = sd * (p[m] - entry_p) / entry_p * 1e4
                        if r > mfe:
                            mfe = r
                        if r < mae:
                            mae = r
                    fee = TK
                    break
                if has_cut and (not cut_done) and cut_pend < 0 and sd * (p[k] - cutl) <= 0.0:
                    tz = t[k] + lat
                    m = k + 1
                    while m < n and t[m] < tz:
                        m += 1
                    if m < n:
                        cut_pend = m
                if e > best:
                    best = e
                if e < worst:
                    worst = e
                k += 1
            if kx < 0:
                kx = n - 1
                xp = p[n - 1]
                how = 3
                fee = TK
    net = sd * (xp - entry_p) / entry_p * 1e4 - MK - fee
    cutf = 0.0
    if cut_done:
        net_cut = sd * (cut_p - entry_p) / entry_p * 1e4 - MK - TK
        net = 0.5 * net_cut + 0.5 * net
        cutf = 1.0
    return kx, xp, how, net, mfe, mae, cutf


@numba.njit(cache=True)
def grid_exits2(t, p, cand, nc, gc, w0, tick, lat, rules, X):
    """Every rule over every candidate of the window: X[c, r, :] = (exit index, exit time, exit price, how, net bps, mfe, mae, cut).
    cand rows: the 14 columns of `gen_candidates` + 14 NATR x entry price, 15 time cap in-sample (ms), 16 time cap causal (ms)."""
    n = t.shape[0]
    for c in range(nc):
        sd = cand[c, 1]
        ie = int(cand[c, 2])
        entry_p = cand[c, 4]
        dist = sd * (cand[c, 6] - entry_p)
        for r in range(rules.shape[0]):
            kx, xp, how, net, mfe, mae, cutf = walk_rule2(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, cand[c, 5], cand[c, 9], dist, cand[c, 8], int(cand[c, 10]), cand[c, 14], cand[c, 15], cand[c, 16], rules[r])
            X[c, r, 0] = kx
            X[c, r, 1] = t[kx]
            X[c, r, 2] = xp
            X[c, r, 3] = how
            X[c, r, 4] = net
            X[c, r, 5] = mfe
            X[c, r, 6] = mae
            X[c, r, 7] = cutf
