#!/usr/bin/env python3
"""TK-1125 K8 / K4 kernel: an own exit for the h6c ladder (a first maker take at k x V10 above the entry, an insurance stop at m x the entry-to-centre distance) and a per-coin switch between the exit rules in the moment.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимитки следуют за ценой» · «помнишь что главное турбо скорость везде всегда?»

The h6c ladder is `wick_h9_kernel.machines7` with block = 0, capk = 0 (= `wick_burst_kernel.machines4`: rung j x V_10 beyond the 10-s extreme, the coin's own floor, the order 4 ms, every rung re-armed after its own exit); the exit is `exit_k8`,
`wick_kernel.exit_trade3` plus two more ways out, both off (take_d = stop_d = 0) = `exit_trade3` exactly (the unit test):
  how 7  TAKE: a maker limit at entry + sd x take_d (take_d = k x V10 of the fill second, price units), rounded in favour of the passive side; ONE resting order = the nearer to the entry of the take and the live-centre target (re-pegged every second);
         a print through it by more than half a tick fills it (as every maker exit here).
  how 8  STOP: a print at or beyond entry - sd x stop_d (stop_d = m x sd x (centre at the fill - entry price)) sends a market order; it arrives lat (4 ms) later, the first print at or after is the exit (taker).
  mfe / mae = the best / worst price for the position among the prints from the arrival of the exit order to the exit print, in bps of the entry price, before fees (the critic's MFE / MAE definition, `h6c-critic/probe3.py`).
GUARD (guard = 1, owner 18.12 «почему некоторые сделки задвоены некоторые затроены?»): ONE ORDER PER PRICE. With the small V10 of a cheap coin 2-5 rungs of a side land on one tick (or fire on one print) and were 2-5 fills at one price in one second. A candidate fill of a rung is NOT taken when ANOTHER rung of the same side has taken the same price in the same grid second (the nearer rung, the earlier print, wins); the rung is armed fresh at the next grid second. The same rung re-filling after its own exit is not this guard. guard = 0 is h6c as it was.
RE-ARM: after a take, a stop, or a taker exit at arrival (how 1) under a rule that has a take or a stop (a rung freed within milliseconds) the rung is re-armed at the NEXT decision second (the order is re-sent on the 1-s grid; the first version re-armed at the next print and re-filled the same level in the same
millisecond: 145 fills a day on Q); after the exits of h6c (the live centre, a taker at arrival, time-out, end of tape) under the far rule at the next print as in `machines4`, so the far rule is the stored h6c fill by fill.
Exit rules (`RTAKE`, `RSTOP` in `wick_k8.py`): 0 far = h6c, 1 take 1 V, 2 take 2 V, 3 stop only, 4 take 1 V + stop, 5 take 2 V + stop.
SWITCH (swmode 1 / 2): at the decision time td = te - lat of every candidate fill the exit rule is the one with the best sum of net bps over the coin's OWN earlier fills of this very run that are RESOLVED at td under EVERY rule (the exit of every rule, run on the
fill's own prints, is before td: the comparison is on one set of fills); rule 0 (far) unless at least `nmin` fills are resolved and another rule beats it STRICTLY. swmode 1 = all resolved fills of the coin, swmode 2 = the `swn` latest resolved ones.
Every taken fill of a switch run is logged with the net of every rule (lt = the time the last rule resolved, lnet), the log is carried across the coin's windows. Prints and fills before td only: no look-ahead.
out columns (18): vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, sigma, unit, rule, mfe, mae, t_res (the time every rule of the fill was resolved), nmsg (order messages of the exit side)."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_h9_kernel import next_entry_b


@numba.njit(cache=True)
def exit_k8(t, p, n, ie, entry_p, tgt, sd, fee_in, tick, lat, timeout, live, f, lref, gcv, w0, tlat, take_d, stop_d):
    """(index of the exit print, exit price, how, net bps, mfe bps, mae bps, order messages) of a position entered at print ie; take_d = stop_d = 0 is `wick_kernel.exit_trade3` with no fade.
    Order messages of the exit side (the critic's A9 asks for them): the resting exit order is placed once (1) and amended every grid second in which its level changes (the live centre moves; a take at its own price is static), a taker exit at
    arrival is one market order; a stop adds two (the stop order and the cancel of the resting exit when either fires)."""
    half = 0.5 * tick
    te = t[ie]
    ta = te + lat
    ns = gcv.shape[0]
    has_tp = take_d > 0.0
    has_sl = stop_d > 0.0
    tp = 0.0
    sl = 0.0
    if has_tp:
        tp = tick_round(entry_p + sd * take_d, sd, tick)
    if has_sl:
        sl = entry_p - sd * stop_d
    j = ie
    while j < n and t[j] < ta:
        j += 1
    mfe = 0.0
    mae = 0.0
    kx = -1
    xp = 0.0
    how = 0
    fee = MK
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
                tg = tgt
                s = int((t[k] - lat - w0) // STEP)
                if s < 0:
                    s = 0
                if s >= ns:
                    s = ns - 1
                if live == 1:
                    tg = tick_round(lref + f * (gcv[s] - lref), sd, tick)
                eff = tg
                how_e = 0
                if has_tp and sd * (tp - eff) < 0.0:
                    eff = tp
                    how_e = 7
                r = sd * (p[k] - entry_p) / entry_p * 1e4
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
                if has_sl and sd * (p[k] - sl) <= 0.0:
                    tz = t[k] + lat
                    m = k + 1
                    while m < n and t[m] < tz:
                        r = sd * (p[m] - entry_p) / entry_p * 1e4
                        if r > mfe:
                            mfe = r
                        if r < mae:
                            mae = r
                        m += 1
                    if m >= n:
                        kx = n - 1
                        xp = p[n - 1]
                        how = 3
                    else:
                        kx = m
                        xp = p[m]
                        how = 8
                        r = sd * (p[m] - entry_p) / entry_p * 1e4
                        if r > mfe:
                            mfe = r
                        if r < mae:
                            mae = r
                    fee = TK
                    break
                if (t[k] >= te + timeout + lat) if tlat > 0 else (t[k] - te > timeout):
                    kx = k
                    xp = p[k]
                    how = 2
                    fee = TK
                    break
                k += 1
            if kx < 0:
                kx = n - 1
                xp = p[n - 1]
                how = 3
                fee = TK
    net = sd * (xp - entry_p) / entry_p * 1e4 - fee_in - fee
    nmsg = 1
    if how == 0 or how == 7 or (how == 2 or how == 3 or how == 8):
        sa = int((t[j] - lat - w0) // STEP) if j < n else ns - 1
        sx = int((t[kx] - lat - w0) // STEP)
        if sa < 0:
            sa = 0
        if sx >= ns:
            sx = ns - 1
        prev = -1.0
        for sq in range(sa, sx + 1):
            tq = tgt
            if live == 1:
                tq = tick_round(lref + f * (gcv[sq] - lref), sd, tick)
            if has_tp and sd * (tp - tq) < 0.0:
                tq = tp
            if sq > sa and tq != prev:
                nmsg += 1
            prev = tq
    if has_sl:
        nmsg += 2
    return kx, xp, how, net, mfe, mae, nmsg


@numba.njit(cache=True)
def pick_rule(lt, lnet, nl, td, swmode, swn, nmin):
    """The exit rule of a candidate fill decided at td: the best sum of net bps over the coin's earlier fills resolved at td under every rule (lt <= td); rule 0 when fewer than nmin are resolved or no rule beats rule 0 strictly.
    swmode 1: all resolved fills; swmode 2: the swn latest resolved (by lt)."""
    nr = lnet.shape[1]
    idx = np.empty(nl, np.int64)
    cnt = 0
    for m in range(nl):
        if lt[m] <= td:
            idx[cnt] = m
            cnt += 1
    if cnt < nmin:
        return 0
    use = idx[:cnt]
    if swmode == 2 and cnt > swn:
        o = np.argsort(lt[use])
        use = use[o[cnt - swn:]]
    best = 0
    bs = 0.0
    for m in use:
        bs += lnet[m, 0]
    for r in range(1, nr):
        s = 0.0
        for m in use:
            s += lnet[m, r]
        if s > bs:
            bs = s
            best = r
    return best


@numba.njit(cache=True)
def machines8(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, rtake, rstop, rule, swmode, swn, nmin, guard, lt, lnet, lst, out, nout):
    """All rungs of both sides, the fills taken in time order (the event merge of `wick_h9_kernel.machines7` with no block and no cap). rtake / rstop (nr_rules,): the take in multiples of the unit V10, the stop in multiples of the
    entry-to-centre distance (0 = off). swmode 0: every fill uses the fixed rule `rule`; swmode 1 / 2: the switch (see the module docstring), lt (cap,), lnet (cap, nr_rules), lst (2,) = (logged fills, overflow) carried across the coin's windows."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    nrule = rtake.shape[0]
    lat = prm[0]
    timeout = prm[1]
    turn = prm[3]
    live = 1 if prm[7] > 0 else 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
    recS = np.full(2 * 64, -1, np.int64)                       # the guard's ring: the grid second, price and rung of the latest 64 fills of a side
    recP = np.zeros(2 * 64)
    recR = np.full(2 * 64, -1, np.int64)
    recN = np.zeros(2, np.int64)
    cand = np.zeros((nk, 8))
    has = np.zeros(nk, np.bool_)
    res = np.zeros(8)
    nets = np.zeros(nrule)
    for key in range(nk):
        sdi0 = 0 if key < nr else 1
        sd0 = 1.0 if sdi0 == 0 else -1.0
        has[key] = next_entry_b(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, mode, f, lat, turn, twait, res)
        cand[key, :] = res
    cap = out.shape[0]
    lcap = lt.shape[0]
    nl = int(lst[0])
    while True:
        best = -1
        bi = n + 5
        for key in range(nk):
            if has[key] and int(cand[key, 0]) < bi:
                bi = int(cand[key, 0])
                best = key
        if best < 0:
            break
        sdi = 0 if best < nr else 1
        sd = 1.0 if sdi == 0 else -1.0
        r = best % nr
        ie = bi
        te = t[ie]
        td = te - lat
        entry_p = cand[best, 1]
        if guard > 0:
            sf = int((te - lat - w0) // STEP)
            if sf < 0:
                sf = 0
            if sf >= ns:
                sf = ns - 1
            dupf = False
            for q in range(64):
                if recS[sdi * 64 + q] == sf and recP[sdi * 64 + q] == entry_p and recR[sdi * 64 + q] != r:
                    dupf = True
                    break
            if dupf:                                                # one order per price: another rung of this side has just taken this price in this second; this rung is armed fresh at the next grid second
                jn = ie + 1
                if int(send[sf]) > jn:
                    jn = int(send[sf])
                has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
                cand[best, :] = res
                continue
            qn = int(recN[sdi] % 64)
            recS[sdi * 64 + qn] = sf
            recP[sdi * 64 + qn] = entry_p
            recR[sdi * 64 + qn] = r
            recN[sdi] += 1
        fee_in = MK if cand[best, 2] == 0.0 else TK
        unit = cand[best, 7]
        dist = sd * (cand[best, 4] - entry_p)
        if dist < 0.0:
            dist = 0.0
        rl = rule
        t_res = 0.0
        if swmode > 0:
            rl = pick_rule(lt, lnet, nl, td, swmode, swn, nmin)
            kx = 0
            xp = 0.0
            how = 0
            net = 0.0
            mfe = 0.0
            mae = 0.0
            nmsg = 0
            for rr in range(nrule):
                kx_r, xp_r, how_r, net_r, mfe_r, mae_r, nm_r = exit_k8(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, timeout, live, f, cand[best, 3], gc, w0, tlat, rtake[rr] * unit, rstop[rr] * dist)
                nets[rr] = net_r
                if t[kx_r] > t_res:
                    t_res = t[kx_r]
                if rr == rl:
                    kx = kx_r
                    xp = xp_r
                    how = how_r
                    net = net_r
                    mfe = mfe_r
                    mae = mae_r
                    nmsg = nm_r
            if nl < lcap:
                lt[nl] = t_res
                for rr in range(nrule):
                    lnet[nl, rr] = nets[rr]
                nl += 1
                lst[0] = nl
            else:
                lst[1] += 1
        else:
            kx, xp, how, net, mfe, mae, nmsg = exit_k8(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, timeout, live, f, cand[best, 3], gc, w0, tlat, rtake[rl] * unit, rstop[rl] * dist)
            t_res = t[kx]
        if nout < cap:
            out[nout, 0] = vid
            out[nout, 1] = sd
            out[nout, 2] = r
            out[nout, 3] = te
            out[nout, 4] = entry_p
            out[nout, 5] = t[kx]
            out[nout, 6] = xp
            out[nout, 7] = how
            out[nout, 8] = net
            out[nout, 9] = cand[best, 3]
            out[nout, 10] = cand[best, 4]
            out[nout, 11] = cand[best, 6]
            out[nout, 12] = unit
            out[nout, 13] = rl
            out[nout, 14] = mfe
            out[nout, 15] = mae
            out[nout, 16] = t_res
            out[nout, 17] = nmsg
        nout += 1
        jn = kx + 1
        if how == 7 or how == 8 or (how == 1 and (rtake[rl] > 0.0 or rstop[rl] > 0.0)):                                   # a take or a stop frees the rung within milliseconds: the order is re-sent on the decision grid (the next second), not at the next print (as the cap re-arm of `wick_h9_kernel`);
            s2 = int((t[kx] - lat - w0) // STEP)                   # the exits of h6c (the centre) keep `kx + 1`, so the far rule reproduces the stored fills
            if s2 < 0:
                s2 = 0
            if s2 >= ns:
                s2 = ns - 1
            if int(send[s2]) > jn:
                jn = int(send[s2])
        has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
        cand[best, :] = res
    return nout
