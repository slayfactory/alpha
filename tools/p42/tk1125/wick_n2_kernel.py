#!/usr/bin/env python3
"""TK-1125 N2: the guards of the wick ladder in the coin's OWN unit V (the burst unit of the fill second = the rung spacing), on the K8 / N1 machinery; every guard off and re-entry on = `wick_h9_kernel` h6c fill by fill (the reconcile of the run).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «почему некоторые сделки задвоены некоторые затроены?» ·
«одна заявка на цену - это про дубли чтоли? ну да одна заявка на цену это бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «стопа и таймаута нет - что стопа нет это прикол конечно» ·
«если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?»

What is new against N1 (`wick_n1_kernel`):
  norearm  a rung that was filled is NOT re-armed after its position is out (the owner's «повторный вход - запрещен»): at most ONE fill per rung and side in a window. A rung REFUSED by a guard was never filled and is re-armed at the next decision second (as N1).
  G_DUP    one order per price (owner: «одна заявка на цену … бессмысленно по 2 или 3 на одну цену»): a rung whose fill price equals the entry price of an open same-side position is not filled (as N1 bit 8). Always on in the N2 variants. Counts the carried positions of earlier windows too.
  G_GATE   entry gate in the coin's own unit: a rung is NOT filled when its entry price is `gate` V or more from the live centre of the decision (side x (centre - entry) >= gate x V; V = the unit of the touch second, the stored `unit`; the centre = the stored `centre`).
  G_CAP    as N1: fewer than `gcap` same-side positions open at the fill instant (the fills of the same millisecond counted in rung order). CROSS-WINDOW (the verifier's RETURN: «cap 1 holds only inside one 2 h window»): the positions of the coin's EARLIER windows that are
           still open at the fill instant count too (`cr` / `crn`: the carry of the coin's earlier windows, passed in and written back at the end of every window; a window starts empty-handed only on the coin's first window). No look-ahead: a carried
           position was filled before this window began and counts only while its exit time is after the fill instant, exactly as a position of the window itself.
  G_LEG    leg reading: no new rung while the centre has moved `leg` V or more toward the price since the stack's FIRST entry (side x (centre of the first entry - centre now) >= leg x V of the first entry); the stack = the same-side positions open now, the first entry = the stack's first fill.
  G_STK    stack stop in V: the stack's stop level = the first entry price -/+ `stopk` x V of the first entry; a print through it sends a market order (arrives lat later), the first print at or after is the exit (how 8) and EVERY same-side position still open at that print leaves at it (how 9).
           There is NO window-long block: the side is off until a rung would be filled within `rearm` V of the live centre (the centre has caught the price).
  G_STALE  clock, arm 1a: while a same-side position has been open `clock` ms or more the side takes no new rung (carried positions count).
  G_BE     clock, arm 1b: `clock` ms after the entry the resting target moves from the live centre to break-even (the entry price + the round trip maker fees, rounded to the passive side; how 10); the amended order arrives lat later.
  tout     clock, arm 2: a taker exit `tout` ms after the entry (the K8 time-out order: sent at te + tout, arrives lat later; how 2). 0 = no time-out (h6c: 1e15).
how codes as in N1: 0 maker at the live centre, 1 taker at arrival (the price is already beyond the target when the exit order reaches the book), 2 time-out taker, 3 end of tape, 8 stop taker, 9 the stack leaves with a stopped position, 10 maker at break-even after the clock.
par = (gcap, gate V, leg V, stopk V, rearm V, clock ms, tout ms, norearm); nrej = refusals: cap, gate, leg, off (stack stop not yet caught), stale, one price, stop level already crossed.
The leg reading and the stack stop keep the window's own stack (their references are the stack's first entry; a stop flushes only the window's own positions): NOT carried across windows.
cr (2, 4, KMAX) float64 / crn (2,) int64: the carry, per side the open positions of the earlier windows (exit time, entry price, entry fee, entry time); in = the carry of the coin's earlier windows (zero crn = none), out = carry + this window's positions that are still open after the window's last print."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_h9_kernel import next_entry_b

KMAX = 64
G_CAP, G_DUP, G_GATE, G_LEG, G_STK, G_STALE, G_BE = 1, 8, 16, 32, 64, 128, 256
P_CAP, P_GATE, P_LEG, P_STOPK, P_REARM, P_CLOCK, P_TOUT, P_NORE = range(8)
NPAR = 8
NREJ = 7


@numba.njit(cache=True)
def exit_n2(t, p, n, ie, entry_p, tgt, sd, fee_in, tick, lat, timeout, live, f, lref, gcv, w0, tlat, stop_d, be_ms):
    """(index of the exit print, exit price, how, net bps, mfe bps, mae bps) of a position entered at print ie: `wick_k8_kernel.exit_k8` without the take, with stop_d (a stop `stop_d` price units beyond the entry, 0 = none) and
    be_ms (> 0: be_ms after the entry the target is the break-even level, how 10). stop_d = be_ms = 0 is `exit_k8` with take_d = stop_d = 0."""
    half = 0.5 * tick
    te = t[ie]
    ta = te + lat
    ns = gcv.shape[0]
    has_sl = stop_d > 0.0
    sl = 0.0
    if has_sl:
        sl = entry_p - sd * stop_d
    be = 0.0
    t_be = 0.0
    if be_ms > 0.0:
        be = tick_round(entry_p * (1.0 + sd * (fee_in + MK) * 1e-4), sd, tick)
        t_be = te + be_ms + lat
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
        if sd * (p[j - 1] - tgt) > half:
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
                if be_ms > 0.0 and t[k] >= t_be:
                    eff = be
                    how_e = 10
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
    return kx, xp, how, net, mfe, mae


@numba.njit(cache=True)
def machines_n2(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, gm, par, out, nout, nrej, cr, crn):
    """All rungs of both sides, the fills taken in time order (the event merge of `wick_n1_kernel.machines_n1`); out rows as N1 (18 columns: vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, sigma, unit, rule = 0, mfe, mae, t_res, nmsg = 1)."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    lat = prm[0]
    timeout = prm[1]
    turn = prm[3]
    live = 1 if prm[7] > 0 else 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
    gcap = int(par[P_CAP])
    gate_v = par[P_GATE]
    leg_v = par[P_LEG]
    stop_k = par[P_STOPK]
    rearm_v = par[P_REARM]
    clock = par[P_CLOCK]
    norearm = par[P_NORE] > 0.0
    if par[P_TOUT] > 0.0:
        timeout = par[P_TOUT]
    be_ms = clock if (gm & G_BE) != 0 else 0.0
    cand = np.zeros((nk, 8))
    has = np.zeros(nk, np.bool_)
    res = np.zeros(8)
    op_to = np.zeros((2, KMAX))                                    # open positions per side: exit time, row in `out`, entry price, entry fee, entry time
    op_row = np.zeros((2, KMAX), np.int64)
    op_pin = np.zeros((2, KMAX))
    op_fee = np.zeros((2, KMAX))
    op_te = np.zeros((2, KMAX))
    op_n = np.zeros(2, np.int64)
    cx_to = np.zeros((2, KMAX))                                    # carried positions of the coin's earlier windows (read-only here): exit time, entry price, entry time
    cx_pin = np.zeros((2, KMAX))
    cx_te = np.zeros((2, KMAX))
    cx_n = np.zeros(2, np.int64)
    for sdc in range(2):
        for q in range(int(crn[sdc])):
            cx_to[sdc, q] = cr[sdc, 0, q]
            cx_pin[sdc, q] = cr[sdc, 1, q]
            cx_te[sdc, q] = cr[sdc, 3, q]
        cx_n[sdc] = crn[sdc]
    flat_k = np.full(2, -1, np.int64)                              # print index of the pending stack-stop exit per side
    off_on = np.zeros(2)                                           # 1 = the side is off after a stack stop until the centre has caught the price
    off_t = np.zeros(2)                                            # ... from this time
    sl_lvl = np.zeros(2)                                           # the stack's stop level (price)
    leg_c = np.zeros(2)                                            # centre and unit of the stack's first entry
    leg_u = np.zeros(2)
    for key in range(nk):
        sdi0 = 0 if key < nr else 1
        sd0 = 1.0 if sdi0 == 0 else -1.0
        has[key] = next_entry_b(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, mode, f, lat, turn, twait, res)
        cand[key, :] = res
    cap = out.shape[0]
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
        entry_p = cand[best, 1]
        fee_in = MK if cand[best, 2] == 0.0 else TK
        unit = cand[best, 7]
        dist = sd * (cand[best, 4] - entry_p)
        # open same-side positions at te (a position with an exit time <= te is closed)
        m = 0
        for q in range(op_n[sdi]):
            if op_to[sdi, q] > te:
                op_to[sdi, m] = op_to[sdi, q]
                op_row[sdi, m] = op_row[sdi, q]
                op_pin[sdi, m] = op_pin[sdi, q]
                op_fee[sdi, m] = op_fee[sdi, q]
                op_te[sdi, m] = op_te[sdi, q]
                m += 1
        op_n[sdi] = m
        mc = 0                                                     # carried positions still open at te (a carried position with an exit time <= te is closed)
        for q in range(cx_n[sdi]):
            if cx_to[sdi, q] > te:
                mc += 1
        refuse = 0
        # ---- guards at the decision (the first that applies is counted) ----
        if (gm & G_STK) != 0 and off_on[sdi] > 0.0 and te >= off_t[sdi]:
            if dist <= rearm_v * unit:
                off_on[sdi] = 0.0                                  # the centre has caught the price: the side is on again
            else:
                refuse = 4
                nrej[3] += 1
        if refuse == 0 and (gm & G_GATE) != 0 and dist >= gate_v * unit:
            refuse = 2
            nrej[1] += 1
        if refuse == 0 and (gm & G_CAP) != 0 and m + mc >= gcap:
            refuse = 1
            nrej[0] += 1
        if refuse == 0 and (gm & G_LEG) != 0 and m >= 1 and sd * (leg_c[sdi] - cand[best, 4]) >= leg_v * leg_u[sdi]:
            refuse = 3
            nrej[2] += 1
        if refuse == 0 and (gm & G_STALE) != 0:
            for q in range(m):
                if te - op_te[sdi, q] >= clock:
                    refuse = 5
            for q in range(cx_n[sdi]):
                if cx_to[sdi, q] > te and te - cx_te[sdi, q] >= clock:
                    refuse = 5
            if refuse != 0:
                nrej[4] += 1
        if refuse == 0 and (gm & G_DUP) != 0:
            for q in range(m):
                if abs(op_pin[sdi, q] - entry_p) < 0.5 * tick:
                    refuse = 6
            for q in range(cx_n[sdi]):
                if cx_to[sdi, q] > te and abs(cx_pin[sdi, q] - entry_p) < 0.5 * tick:
                    refuse = 6
            if refuse != 0:
                nrej[5] += 1
        stop_d = 0.0
        if refuse == 0 and (gm & G_STK) != 0:
            if m == 0:
                stop_d = stop_k * unit
            else:
                stop_d = sd * (entry_p - sl_lvl[sdi])
            if stop_d <= 0.0:                                      # the stack's stop level is already crossed: the stack is being flushed
                refuse = 7
                nrej[6] += 1
        if refuse != 0:
            s2 = int((te - lat - w0) // STEP)
            if s2 < 0:
                s2 = 0
            if s2 >= ns:
                s2 = ns - 1
            jn = int(send[s2])
            if jn <= ie:
                jn = ie + 1
            has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
            continue
        if m == 0:                                                 # a new stack: its first entry fixes the leg reference and the stop level
            leg_c[sdi] = cand[best, 4]
            leg_u[sdi] = unit
            if (gm & G_STK) != 0:
                sl_lvl[sdi] = entry_p - sd * stop_d
        if flat_k[sdi] >= 0 and te >= t[flat_k[sdi]]:
            flat_k[sdi] = -1
        kx, xp, how, net, mfe, mae = exit_n2(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, timeout, live, f, cand[best, 3], gc, w0, tlat, stop_d, be_ms)
        t_res = t[kx]
        if (gm & G_STK) != 0:
            if flat_k[sdi] >= 0 and kx > flat_k[sdi]:               # an earlier position's stop is still to come: this one leaves with the stack
                kx = int(flat_k[sdi])
                xp = p[kx]
                how = 9
                net = sd * (xp - entry_p) / entry_p * 1e4 - fee_in - TK
                t_res = t[kx]
            elif how == 8 and (flat_k[sdi] < 0 or kx < flat_k[sdi]):
                flat_k[sdi] = kx
                off_on[sdi] = 1.0
                off_t[sdi] = t[kx]
                for q in range(op_n[sdi]):                          # every same-side position still open at the stop's exit print leaves at it
                    if op_to[sdi, q] > t[kx]:
                        row = op_row[sdi, q]
                        pin = op_pin[sdi, q]
                        out[row, 5] = t[kx]
                        out[row, 6] = p[kx]
                        out[row, 7] = 9
                        out[row, 8] = sd * (p[kx] - pin) / pin * 1e4 - op_fee[sdi, q] - TK
                        out[row, 16] = t[kx]
                        op_to[sdi, q] = t[kx]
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
            out[nout, 13] = 0
            out[nout, 14] = mfe
            out[nout, 15] = mae
            out[nout, 16] = t_res
            out[nout, 17] = 1
        if op_n[sdi] < KMAX and nout < cap:
            op_to[sdi, op_n[sdi]] = t[kx]
            op_row[sdi, op_n[sdi]] = nout
            op_pin[sdi, op_n[sdi]] = entry_p
            op_fee[sdi, op_n[sdi]] = fee_in
            op_te[sdi, op_n[sdi]] = te
            op_n[sdi] += 1
        nout += 1
        if norearm:
            has[best] = False                                      # the freed rung is not entered again in this window
            continue
        jn = kx + 1
        if how == 8 or how == 9:
            s2 = int((t[kx] - lat - w0) // STEP)
            if s2 < 0:
                s2 = 0
            if s2 >= ns:
                s2 = ns - 1
            if int(send[s2]) > jn:
                jn = int(send[s2])
        has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
        cand[best, :] = res
    # the carry out: the carried positions and this window's own that are still open after the window's last print (the next window starts at or after it)
    tend = t[i1 - 1] if i1 > 0 else t[0]
    for sdc in range(2):
        k2 = 0
        for q in range(cx_n[sdc]):
            if cx_to[sdc, q] > tend and k2 < KMAX:
                cr[sdc, 0, k2] = cx_to[sdc, q]
                cr[sdc, 1, k2] = cx_pin[sdc, q]
                cr[sdc, 3, k2] = cx_te[sdc, q]
                k2 += 1
        for q in range(op_n[sdc]):
            if op_to[sdc, q] > tend and k2 < KMAX:
                cr[sdc, 0, k2] = op_to[sdc, q]
                cr[sdc, 1, k2] = op_pin[sdc, q]
                cr[sdc, 2, k2] = op_fee[sdc, q]
                cr[sdc, 3, k2] = op_te[sdc, q]
                k2 += 1
        crn[sdc] = k2
    return nout
