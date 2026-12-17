#!/usr/bin/env python3
"""TK-1125 A9: `wick_burst_kernel.machines4` (h6c = setting 13 with the frozen entry mode) with ONE addition for the resting maker rungs (mode 0): the rung is a REAL resting order with a state,
and the order is re-pegged (amended) only when its target level moved by at least a STEP; otherwise it keeps resting at its old level. Every order message is counted per grid second.
  step = max(k_tick x tick, k_sig x sigma_s, k_dist x dist_s)  with  dist_s = side x (last price - target level) at that second, k_tick >= 1
  stp = (k_tick, k_sig, k_dist, grace, merge): merge = 1 -> rungs of one side whose resting (virtual, for reaction rows) level is the SAME price are ONE order: only the lowest rung index at that price is the order (`rest` (2, rungs, ns) = the level a rung occupies at each second, NaN when none, filled by the rungs below first); a higher rung at that price places nothing, amends nothing and cannot fill (merge = 0: every rung its own order, as machines4);
  stp = (k_tick, k_sig, k_dist, grace): grace = the seconds an order that is no longer wanted (gate off, no unit, under the floor, not under the price) keeps resting before its cancel (0 = cancel at once, as machines4)
  stp = (1, 0, 0, 0)  -> step = 1 tick: an order is amended iff the tick-rounded level changed = EXACTLY the fills of `machines4` (the reconcile) and the messages h6c needs as it is (a no-op re-peg is not sent)
  stp = (1, a, 0)  -> the coin's live sigma sets the step (a sigma),   stp = (1, 0, b) -> the step is a share b of the rung's distance from the price (far rungs rest)
The hard limits stay on the resting level too: if the resting level breaks the floor (side x (centre - level) < dfloor x sigma) or is not under the last price, it is amended (or cancelled) whatever the step.
Reaction rows (mode 1) are virtual rungs: no resting order, so no entry order messages; a taker entry is 1 message. The exit (limit at the live centre re-pegged each second) is counted for both modes.
fired (2, 4096, 2) int64 / nfired (2,) int64 = the taker entries (print index, exit index) of the lower rungs of a side (merge only);
msg (ns, 13) int32 per grid second (second s = prints with t in [w0 + s STEP + lat, ...)): 0 entry place, 1 entry amend, 2 entry cancel, 3 taker entry, 4 exit place, 5 exit amend, 6 exit cancel + taker close, 7 resting rung-seconds (not a message), 8..11 the cancels by reason (8 gate off, 9 no unit / NaN, 10 under the floor, 11 level not under the last price), 12 cancels because the rung was merged into a lower rung at the same price.
Out columns (13) as machines4."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_kernel import exit_trade3


@numba.njit(cache=True)
def _desired(sdi, sd, d, s, lbase, lunit, gs, gc, gy, tick, dfloor, half):
    """(reason, level, centre, unit, sigma) of the rung at second s as `machines4` places it: reason 0 = valid, 1 = NaN / non-positive unit or NaN base, 2 = under the floor, 3 = the level is not under the last price."""
    un = lunit[sdi, s]
    bs = lbase[sdi, s]
    ss = gs[s]
    cc = gc[s]
    if un != un or bs != bs or ss != ss or un <= 0.0:
        return 1, 0.0, cc, un, ss
    raw = bs - sd * d * un
    if sd > 0:
        L = np.floor(raw / tick + 1e-9) * tick
    else:
        L = np.ceil(raw / tick - 1e-9) * tick
    if dfloor > 0.0 and sd * (cc - L) < dfloor * ss:
        return 2, L, cc, un, ss
    if sd * (gy[s] - L) <= half:
        return 3, L, cc, un, ss
    return 0, L, cc, un, ss


@numba.njit(cache=True)
def _exit_msgs(t, ie, kx, how, tgt, sd, f, lref, gc, w0, lat, tick, msg):
    """The exit order of a fill: 1 place, then an amend at every grid second the live-centre target changes by a tick (how 0 / 2 / 3 / 6 rest; how 1 crosses at once), a cancel + taker close for a forced close."""
    ns = gc.shape[0]
    s0 = int((t[ie] - lat - w0) // STEP)
    if s0 < 0:
        s0 = 0
    if s0 >= ns:
        s0 = ns - 1
    msg[s0, 4] += 1
    if how == 1:
        return
    s1 = int((t[kx] - lat - w0) // STEP)
    if s1 >= ns:
        s1 = ns - 1
    prev = tgt
    for sx in range(s0 + 1, s1 + 1):
        tg = tick_round(lref + f * (gc[sx] - lref), sd, tick)
        if tg != prev:
            msg[sx, 5] += 1
            prev = tg
    if how != 0:
        msg[s1 if s1 > 0 else 0, 6] += 2


@numba.njit(cache=True)
def machines_a9(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, fstat, fref, stp, out, nout, msg, rest, fired, nfired):
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    lat = prm[0]
    timeout = prm[1]
    turn = prm[3]
    live = 1 if prm[7] > 0 else 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
    grace = stp[3]
    merge = stp[4] > 0
    same = 0.25 * tick
    for sdi in range(2):
        sd = 1.0 if sdi == 0 else -1.0
        for r in range(ladder.shape[0]):
            d = ladder[r]
            i = i0
            if mode == 0:
                have = False
                lead = False
                Lr = 0.0
                Lp = 0.0
                sprev = -1
                unw = 0
                while i < i1:
                    s = int((t[i] - lat - w0) // STEP)
                    if s < 0 or s >= ns:
                        i += 1
                        continue
                    if sprev < 0:
                        sprev = s - 1
                    cc = gc[s]
                    un = lunit[sdi, s]
                    ss = gs[s]
                    # evaluate every grid second from sprev + 1 to s (the seconds without a print too: the order is re-pegged there as well)
                    for sx in range(sprev + 1, s + 1):
                        why = 0
                        reason = 4
                        L = 0.0
                        c1 = 0.0
                        s1 = 0.0
                        if act[sx] != 0:
                            reason, L, c1, u1, s1 = _desired(sdi, sd, d, sx, lbase, lunit, gs, gc, gy, tick, dfloor, half)
                        if reason != 0:                               # no rung wanted this second (the gate is off, no unit, under the floor, not under the price)
                            if have:
                                unw += 1
                                if unw > grace:                       # grace seconds: the order is kept resting for that long before the cancel
                                    have = False
                                    why = reason
                        else:
                            unw = 0
                            if not have:
                                Lr = L
                                have = True
                            else:
                                dist = sd * (gy[sx] - L)
                                step = max(stp[0] * tick, stp[1] * s1, stp[2] * dist)
                                bad = (dfloor > 0.0 and sd * (c1 - Lr) < dfloor * s1) or sd * (gy[sx] - Lr) <= half
                                if bad or abs(L - Lr) >= step - 1e-6 * tick:
                                    Lr = L
                        now = have
                        if now and merge:                             # one order per price: a lower rung already rests at this price
                            for rr in range(r):
                                v = rest[sdi, rr, sx]
                                if v == v and abs(v - Lr) < same:
                                    now = False
                                    break
                        if now:
                            msg[sx, 7] += 1
                            if not lead:
                                msg[sx, 0] += 1
                            elif abs(Lr - Lp) > same:
                                msg[sx, 1] += 1
                            Lp = Lr
                        elif lead:
                            msg[sx, 2] += 1
                            if have:
                                msg[sx, 12] += 1
                            else:
                                msg[sx, 8 if why == 4 else 8 + why] += 1
                        lead = now
                        rest[sdi, r, sx] = Lr if have else np.nan
                    sprev = s
                    nxt = send[s]
                    if not lead or cc != cc or ss != ss:
                        i = nxt
                        continue
                    if sd > 0:
                        if smin[s] >= Lr - half:
                            i = nxt
                            continue
                    elif smax[s] <= Lr + half:
                        i = nxt
                        continue
                    j = i
                    filled = False
                    while j < nxt:
                        if sd * (Lr - p[j]) > half:
                            filled = True
                            break
                        j += 1
                    if not filled:
                        i = nxt
                        continue
                    tgt = tick_round(Lr + f * (cc - Lr), sd, tick)
                    kx, xp, how, net = exit_trade3(t, p, n, j, Lr, tgt, sd, MK, tick, lat, timeout, live, f, Lr, gc, w0, tlat, fstat, fref)
                    if nout < out.shape[0]:
                        out[nout, 0] = vid
                        out[nout, 1] = sd
                        out[nout, 2] = r
                        out[nout, 3] = t[j]
                        out[nout, 4] = Lr
                        out[nout, 5] = t[kx]
                        out[nout, 6] = xp
                        out[nout, 7] = how
                        out[nout, 8] = net
                        out[nout, 9] = Lr
                        out[nout, 10] = cc
                        out[nout, 11] = ss
                        out[nout, 12] = un
                    nout += 1
                    _exit_msgs(t, j, kx, how, tgt, sd, f, Lr, gc, w0, lat, tick, msg)
                    if merge:                                         # the price stays occupied (by this position) until its exit: a rung at the same price is the same order
                        sb = int((t[kx] - lat - w0) // STEP)
                        if sb >= ns:
                            sb = ns - 1
                        for sx in range(s, sb + 1):
                            rest[sdi, r, sx] = Lr
                    have = False
                    lead = False
                    unw = 0
                    sprev = -1
                    i = kx + 1
                if lead and sprev >= 0:
                    msg[sprev, 2] += 1
            else:
                touched = False
                tt = 0
                ext = 0.0
                c0 = 0.0
                L0 = 0.0
                sg0 = 0.0
                un0 = 0.0
                while i < i1:
                    s = int((t[i] - lat - w0) // STEP)
                    if s < 0 or s >= ns:
                        i += 1
                        continue
                    nxt = send[s]
                    if act[s] == 0:
                        touched = False
                        i = nxt
                        continue
                    cc = gc[s]
                    un = 0.0
                    ss = 0.0
                    L = 0.0
                    if not touched:
                        un = lunit[sdi, s]
                        bs = lbase[sdi, s]
                        ss = gs[s]
                        if un != un or bs != bs or ss != ss or un <= 0.0:
                            i = nxt
                            continue
                        raw = bs - sd * d * un
                        if sd > 0:
                            L = np.floor(raw / tick + 1e-9) * tick
                        else:
                            L = np.ceil(raw / tick - 1e-9) * tick
                        if dfloor > 0.0 and sd * (cc - L) < dfloor * ss:
                            i = nxt
                            continue
                        if sd * (gy[s] - L) <= half:
                            i = nxt
                            continue
                        if merge:                                      # one order per price: a lower rung holds this price (virtual limit of a reaction row)
                            dup = False
                            for rr in range(r):
                                v = rest[sdi, rr, s]
                                if v == v and abs(v - L) < same:
                                    dup = True
                                    break
                            if dup:
                                i = nxt
                                continue
                        rest[sdi, r, s] = L
                        if sd > 0:
                            if smin[s] >= L + half:
                                i = nxt
                                continue
                        elif smax[s] <= L - half:
                            i = nxt
                            continue
                    else:
                        rest[sdi, r, s] = L0
                    if not touched:
                        if sd * (L - p[i]) > -half:
                            touched = True
                            tt = t[i]
                            ext = p[i]
                            c0 = cc
                            L0 = L
                            sg0 = ss
                            un0 = un
                        i += 1
                    else:
                        if sd * (ext - p[i]) > 0:
                            ext = p[i]
                        full = sd * (c0 - ext)
                        fire = full > 0 and sd * (p[i] - ext) >= turn * full
                        if fire:
                            ta = t[i] + lat
                            jj = i + 1
                            while jj < n and t[jj] < ta:
                                jj += 1
                            touched = False
                            if jj < n:
                                tgt = L0 + f * (c0 - L0)
                                tgt = tick_round(tgt, sd, tick)
                                if sd * (tgt - p[jj]) > half:
                                    dupf = -1
                                    if merge:                      # one taker order per price: a lower rung entered at this very print, this rung is part of its order until its exit
                                        for k in range(nfired[sdi]):
                                            if fired[sdi, k, 0] == jj:
                                                dupf = k
                                                break
                                    if dupf >= 0:
                                        i = fired[sdi, dupf, 1] + 1
                                        continue
                                    kx, xp, how, net = exit_trade3(t, p, n, jj, p[jj], tgt, sd, TK, tick, lat, timeout, live, f, L0, gc, w0, tlat, fstat, fref)
                                    if merge and nfired[sdi] < fired.shape[1]:
                                        fired[sdi, nfired[sdi], 0] = jj
                                        fired[sdi, nfired[sdi], 1] = kx
                                        nfired[sdi] += 1
                                    if nout < out.shape[0]:
                                        out[nout, 0] = vid
                                        out[nout, 1] = sd
                                        out[nout, 2] = r
                                        out[nout, 3] = t[jj]
                                        out[nout, 4] = p[jj]
                                        out[nout, 5] = t[kx]
                                        out[nout, 6] = xp
                                        out[nout, 7] = how
                                        out[nout, 8] = net
                                        out[nout, 9] = L0
                                        out[nout, 10] = c0
                                        out[nout, 11] = sg0
                                        out[nout, 12] = un0
                                    nout += 1
                                    sj = int((t[jj] - lat - w0) // STEP)
                                    if sj < 0:
                                        sj = 0
                                    if sj >= ns:
                                        sj = ns - 1
                                    msg[sj, 3] += 1
                                    _exit_msgs(t, jj, kx, how, tgt, sd, f, L0, gc, w0, lat, tick, msg)
                                    i = kx + 1
                                    continue
                        elif t[i] - tt > twait:
                            touched = False
                        i += 1
    return nout
