#!/usr/bin/env python3
"""TK-1125 E1: the composed base and the owner's exit list in ONE pass (kernel).
Owner: «выходы нужно добавлять - стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «стопа и таймаута нет - что стопа нет это прикол конечно» · «одна заявка на цену … бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная».

The ladder is the h6c one (`wick_burst_kernel.machines4`: leg-speed rungs j x V10 beyond the 10-s extreme, the coin's own floor, gate 1-s >= 1.5 sigma, maker entries, order live `lat` after the decision second); the entries are found by `wick_h9_kernel.next_entry_b` unchanged.
BASE (`gen_candidates`): every rung fills at most ONCE per window (no re-entry of a freed rung); a fill whose own target (the live centre of the decision second) is not beyond the entry is refused (the target guard, `dist <= 0`); a fill whose price equals the entry price
of a same-side position of the coin that is STILL OPEN at the entry ms is refused (one order per price; the ledger `led_*` carries the open positions of the coin ACROSS windows, decided from earlier positions only; "open" = under the centre exit);
a refused rung is re-armed at the next decision second. No cap, no stand-aside. The base exit is `walk_rule` with every parameter 0 = `wick_kernel.exit_trade3` / `wick_k8_kernel.exit_k8` with no take and no stop (the unit test).
EXITS (`walk_rule`): one position walked once per rule; every rule keeps the resting maker limit at the LIVE centre (re-pegged every grid second) and adds ways out. Parameters rp[0..9]:
  0 stop_k      taker stop at k x d beyond the entry (d = side x (centre at the decision - entry), > 0); a print at or beyond the level sends a market order, it arrives lat later, the first print at or after is the exit (how 8)
  1 take_mode   1: maker take at entry + side x x x d (a fraction of d), 2: at entry + side x x x V (V = the burst unit of the fill second); 0 off; rp[2] = x. ONE resting order = the nearer to the entry of the take and the live centre (how 7)
  3,4 ts_a, ts_b trailing stop: once the best price is a x d in profit (best of the prints BEFORE this one), a taker stop b x d behind the best price (how 12); on when ts_b > 0
  5 tti_k       trailing take, reading (i): the maker target = the worst price since the entry (prints at least lat old) + k x V, out on the first bounce; one resting order = the nearer of it and the live centre (how 10)
  6,7 ttii_f, ttii_k trailing take, reading (ii): the take is armed when the best price is f x d in profit and then FOLLOWS the profit: a taker callback k x V behind the best price (how 11); the live-centre limit keeps resting; on when ttii_k > 0
  8 be_a        breakeven: once the best price is a x d in profit, a taker stop at the entry + both fees (how 13)
  9 cut_k       less size: a print at k x d against sends a market order for HALF the position (arrives lat later); the rest keeps the base exit and every other rule of the row; net = half cut + half rest
how 0 live centre (maker), 1 target already through at the arrival of the order (taker), 3 end of the tape (taker), 7 take, 8 stop, 10 trailing take (i), 11 trailing take (ii) callback, 12 trailing stop, 13 breakeven. No time-out (`NO_TIMEOUT`).
mfe / mae: the best / worst price for the position among the prints from the arrival of the exit order to the exit print, in bps of the entry price, before fees (K8 definition).
`chain_rung`: the re-entry readings as columns (the owner has not answered): reading 1 (a) = the same rung re-armed at the next print after a centre exit (how 0); reading 2 (b) = re-armed at the next decision second after a take / stop / trailing exit (how 7, 8, 10, 11, 12, 13) into the same leg."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_h9_kernel import next_entry_b

NP = 10
LEDGER = 4096


@numba.njit(cache=True)
def walk_rule(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, dist, unit, rp):
    """One position (entered at print ie, maker) under the rule rp -> (kx, xp, how, net bps, mfe, mae, cut flag)."""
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
    has_sl = stop_k > 0.0
    has_tp = take_mode > 0.0
    has_ts = ts_b > 0.0
    has_tti = tti_k > 0.0
    has_ttii = ttii_k > 0.0
    has_be = be_a > 0.0
    has_cut = cut_k > 0.0
    sl = entry_p - sd * stop_k * dist
    tp = 0.0
    if has_tp:
        if take_mode == 1.0:
            tp = tick_round(entry_p + sd * take_x * dist, sd, tick)
        else:
            tp = tick_round(entry_p + sd * take_x * unit, sd, tick)
    cutl = entry_p - sd * cut_k * dist
    bel = entry_p * (1.0 + sd * (MK + TK) * 1e-4)
    j = ie
    while j < n and t[j] < ta:
        j += 1
    best = 0.0                                                     # best / worst signed excursion (price units, side x (p - entry)) of the prints from the fill print on
    worst = 0.0
    for q in range(ie, min(j, n)):
        e = sd * (p[q] - entry_p)
        if e > best:
            best = e
        if e < worst:
            worst = e
    bl = 0.0                                                       # the same, only prints at least lat old (what a resting order can know)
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
                s = int((t[k] - lat - w0) // STEP)
                if s < 0:
                    s = 0
                if s >= ns:
                    s = ns - 1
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
                if trig > 0:
                    tz = t[k] + lat
                    m = k + 1
                    while m < n and t[m] < tz:
                        r = sd * (p[m] - entry_p) / entry_p * 1e4
                        if r > mfe:
                            mfe = r
                        if r < mae:
                            mae = r
                        if cut_pend == m:                          # a cut order that arrives before the stop order: the half goes first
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
def gen_candidates(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, lat, turn, twait, led_t, led_p, led_s, led_n, cand, nrej):
    """The composed base of one window: the first fill of every rung, the target guard, one order per price over the coin's open positions (the ledger, carried across windows). cand rows (14):
    rung, side, ie, t_in, entry price, level, centre, sigma, unit, target, decision second, base exit index, base exit time, base net (bps). nrej = (target guard, one price). -> number of candidates."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    has = np.zeros(nk, np.bool_)
    ck = np.zeros((nk, 8))
    res = np.zeros(8)
    zero = np.zeros(NP)
    for key in range(nk):
        sdi0 = 0 if key < nr else 1
        sd0 = 1.0 if sdi0 == 0 else -1.0
        has[key] = next_entry_b(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, 0, 1.0, lat, turn, twait, res)
        ck[key, :] = res
    nc = 0
    while True:
        best = -1
        bi = n + 5
        for key in range(nk):
            if has[key] and int(ck[key, 0]) < bi:
                bi = int(ck[key, 0])
                best = key
        if best < 0:
            break
        sdi = 0 if best < nr else 1
        sd = 1.0 if sdi == 0 else -1.0
        r = best % nr
        ie = bi
        te = t[ie]
        entry_p = ck[best, 1]
        dist = sd * (ck[best, 4] - entry_p)
        sf = int((te - lat - w0) // STEP)
        if sf < 0:
            sf = 0
        if sf >= ns:
            sf = ns - 1
        refuse = 0
        if dist <= 0.0:
            refuse = 1
            nrej[0] += 1
        else:
            m = 0
            for q in range(led_n[0]):                              # open positions of the coin at te (an exit time <= te is closed); the ledger is pruned as it is read
                if led_t[q] > te:
                    led_t[m] = led_t[q]
                    led_p[m] = led_p[q]
                    led_s[m] = led_s[q]
                    m += 1
            led_n[0] = m
            for q in range(m):
                if led_s[q] == sd and abs(led_p[q] - entry_p) < 0.5 * tick:
                    refuse = 2
            if refuse != 0:
                nrej[1] += 1
        if refuse != 0:
            jn = int(send[sf])
            if jn <= ie:
                jn = ie + 1
            has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, 0, 1.0, lat, turn, twait, res)
            ck[best, :] = res
            continue
        kx, xp, how, net, mfe, mae, cutf = walk_rule(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, ck[best, 3], ck[best, 5], dist, ck[best, 7], zero)
        if nc < cand.shape[0]:
            cand[nc, 0] = r
            cand[nc, 1] = sd
            cand[nc, 2] = ie
            cand[nc, 3] = te
            cand[nc, 4] = entry_p
            cand[nc, 5] = ck[best, 3]
            cand[nc, 6] = ck[best, 4]
            cand[nc, 7] = ck[best, 6]
            cand[nc, 8] = ck[best, 7]
            cand[nc, 9] = ck[best, 5]
            cand[nc, 10] = sf
            cand[nc, 11] = kx
            cand[nc, 12] = t[kx]
            cand[nc, 13] = net
            nc += 1
        if led_n[0] < led_t.shape[0]:
            led_t[led_n[0]] = t[kx]
            led_p[led_n[0]] = entry_p
            led_s[led_n[0]] = sd
            led_n[0] += 1
        has[best] = False                                          # no re-entry of a freed rung
    return nc


@numba.njit(cache=True)
def grid_exits(t, p, cand, nc, gc, w0, tick, lat, rules, X):
    """Every rule over every candidate of the window: X[c, r, :] = (exit index, exit time, exit price, how, net bps, mfe, mae, cut)."""
    n = t.shape[0]
    for c in range(nc):
        sd = cand[c, 1]
        ie = int(cand[c, 2])
        entry_p = cand[c, 4]
        dist = sd * (cand[c, 6] - entry_p)
        for r in range(rules.shape[0]):
            kx, xp, how, net, mfe, mae, cutf = walk_rule(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, cand[c, 5], cand[c, 9], dist, cand[c, 8], rules[r])
            X[c, r, 0] = kx
            X[c, r, 1] = t[kx]
            X[c, r, 2] = xp
            X[c, r, 3] = how
            X[c, r, 4] = net
            X[c, r, 5] = mfe
            X[c, r, 6] = mae
            X[c, r, 7] = cutf


@numba.njit(cache=True)
def chain_rung(t, p, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, lat, turn, twait, cand, nc, rp, reading, out, nout):
    """Re-entry chains of the base candidates under ONE rule rp. reading 1 (a): after a centre exit (how 0) the same rung is re-armed at the next print; reading 2 (b): after a take / stop / trailing exit (how 7, 8, 10..13) at the next decision second.
    The first fill of a rung is the base candidate; later fills are `next_entry_b` + the target guard (the one-price ledger is NOT applied to re-entries: a model). out rows (12): candidate index, nth fill, ie, t_in, entry, exit index, t_out, exit price, how, net, mfe, mae."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    res = np.zeros(8)
    for c in range(nc):
        sd = cand[c, 1]
        sdi = 0 if sd > 0 else 1
        r = int(cand[c, 0])
        ie = int(cand[c, 2])
        entry_p = cand[c, 4]
        lref = cand[c, 5]
        cc = cand[c, 6]
        tgt = cand[c, 9]
        unit = cand[c, 8]
        nth = 0
        while True:
            dist = sd * (cc - entry_p)
            kx, xp, how, net, mfe, mae, cutf = walk_rule(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, lref, tgt, dist, unit, rp)
            if nout < out.shape[0]:
                out[nout, 0] = c
                out[nout, 1] = nth
                out[nout, 2] = ie
                out[nout, 3] = t[ie]
                out[nout, 4] = entry_p
                out[nout, 5] = kx
                out[nout, 6] = t[kx]
                out[nout, 7] = xp
                out[nout, 8] = how
                out[nout, 9] = net
                out[nout, 10] = mfe
                out[nout, 11] = mae
            nout += 1
            nth += 1
            hw = int(how)
            if reading == 1 and hw == 0:
                jn = kx + 1
            elif reading == 2 and (hw == 7 or hw == 8 or (hw >= 10 and hw <= 13)):
                s2 = int((t[kx] - lat - w0) // STEP)
                if s2 < 0:
                    s2 = 0
                if s2 >= ns:
                    s2 = ns - 1
                jn = kx + 1
                if int(send[s2]) > jn:
                    jn = int(send[s2])
            else:
                break
            found = False
            while jn < i1:
                ok = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, 0, 1.0, lat, turn, twait, res)
                if not ok:
                    break
                ie2 = int(res[0])
                if sd * (res[4] - res[1]) <= 0.0:                      # the target guard: refused, re-armed at the next decision second
                    sf = int((t[ie2] - lat - w0) // STEP)
                    if sf < 0:
                        sf = 0
                    if sf >= ns:
                        sf = ns - 1
                    jn = int(send[sf])
                    if jn <= ie2:
                        jn = ie2 + 1
                    continue
                found = True
                ie = ie2
                entry_p = res[1]
                lref = res[3]
                cc = res[4]
                tgt = res[5]
                unit = res[7]
                break
            if not found:
                break
    return nout
