#!/usr/bin/env python3
"""TK-1125 N1: three mechanical guards against the senseless things of the wick ladder, on top of the K8 kernel (`wick_k8_kernel.machines8`; every guard off = `machines8` fill by fill, the unit test).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «причем тут 9 месяцев если я говорил вообще про один?»

The guards (gm = a bit mask; `gcap` = the one round number of the cap):
  1  CAP    (class a, a ladder against a leg that is still running): a rung fills only if fewer than `gcap` same-side positions of the coin are open at the fill instant, counting the fills of the same millisecond that were taken before it
            (rung order): the book carries only the `gcap` nearest rungs of a side, so a sweep through the ladder fills `gcap` rungs, not ten. A refused rung is re-armed at the next decision second.
  2  TARGET (class b, an entry and an exit in the same second): a fill whose own target (the live centre of the decision second) is not beyond the entry price (side x (centre - entry) <= 0) is refused: its exit is a taker at arrival by construction;
            and every rung is re-armed at the next decision second after ANY exit (as K8 does after a take / stop), never at the next print. A refused rung is re-armed at the next decision second.
  8  ONE PER PRICE (class d, rungs collapsed onto one price: the owner's «почему некоторые сделки задвоены некоторые затроены?»): a rung whose fill price equals the entry price of a same-side position of the coin that is still open is not filled (the collapsed rungs are ONE order at that price);
            a refused rung is re-armed at the next decision second.
  4  STACK STOP (class c, a stack under a collapse with no exit): the stop of K4 (2 x the entry-to-centre distance, `RSTOP`) of ONE position of the coin's side is the stop of the whole same-side stack: every same-side position still open at the stop's exit print
            leaves at that print (taker, how 9), and the side is off for the rest of the window. Needs a rule with a stop (`rstop` > 0) and swmode 0.
how codes as in K8 plus 9 = the stack leaves with a stopped position."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from wick_k8_kernel import exit_k8, pick_rule
from wick_h9_kernel import next_entry_b

KMAX = 64


@numba.njit(cache=True)
def machines_n1(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, rtake, rstop, rule, swmode, swn, nmin, lt, lnet, lst, gm, gcap, out, nout, nrej):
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
    cand = np.zeros((nk, 8))
    has = np.zeros(nk, np.bool_)
    res = np.zeros(8)
    nets = np.zeros(nrule)
    op_to = np.zeros((2, KMAX))                                    # open positions per side: exit time, row in `out`, entry price, entry fee, side
    op_row = np.zeros((2, KMAX), np.int64)
    op_pin = np.zeros((2, KMAX))
    op_fee = np.zeros((2, KMAX))
    op_n = np.zeros(2, np.int64)
    flat_k = np.full(2, -1, np.int64)                              # print index of the pending stack-stop exit per side
    off_t = np.zeros(2)                                            # the side is off from this time (0 = on)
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
        fee_in = MK if cand[best, 2] == 0.0 else TK
        unit = cand[best, 7]
        dist = sd * (cand[best, 4] - entry_p)
        # ---- guards at the decision ----
        if (gm & 4) != 0 and off_t[sdi] > 0.0 and te >= off_t[sdi]:
            has[best] = False                                      # the side is off for the rest of the window
            nrej[2] += 1
            continue
        # open same-side positions at te (a position with an exit time <= te is closed)
        m = 0
        for q in range(op_n[sdi]):
            if op_to[sdi, q] > te:
                op_to[sdi, m] = op_to[sdi, q]
                op_row[sdi, m] = op_row[sdi, q]
                op_pin[sdi, m] = op_pin[sdi, q]
                op_fee[sdi, m] = op_fee[sdi, q]
                m += 1
        op_n[sdi] = m
        refuse = 0
        if (gm & 1) != 0 and m >= gcap:
            refuse = 1
            nrej[0] += 1
        elif (gm & 2) != 0 and dist <= 0.0:
            refuse = 2
            nrej[1] += 1
        elif (gm & 8) != 0:
            for q in range(m):
                if abs(op_pin[sdi, q] - entry_p) < 0.5 * tick:
                    refuse = 3
            if refuse != 0:
                nrej[3] += 1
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
        if (gm & 4) != 0:
            if flat_k[sdi] >= 0 and kx > flat_k[sdi]:               # an earlier position's stop is still to come: this one leaves with the stack
                kx = int(flat_k[sdi])
                xp = p[kx]
                how = 9
                net = sd * (xp - entry_p) / entry_p * 1e4 - fee_in - TK
                t_res = t[kx]
            elif how == 8 and (flat_k[sdi] < 0 or kx < flat_k[sdi]):
                flat_k[sdi] = kx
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
            out[nout, 13] = rl
            out[nout, 14] = mfe
            out[nout, 15] = mae
            out[nout, 16] = t_res
            out[nout, 17] = nmsg
        if op_n[sdi] < KMAX and nout < cap:
            op_to[sdi, op_n[sdi]] = t[kx]
            op_row[sdi, op_n[sdi]] = nout
            op_pin[sdi, op_n[sdi]] = entry_p
            op_fee[sdi, op_n[sdi]] = fee_in
            op_n[sdi] += 1
        nout += 1
        jn = kx + 1
        if how == 7 or how == 8 or how == 9 or (how == 1 and (rtake[rl] > 0.0 or rstop[rl] > 0.0)) or (gm & 2) != 0:
            s2 = int((t[kx] - lat - w0) // STEP)
            if s2 < 0:
                s2 = 0
            if s2 >= ns:
                s2 = ns - 1
            if int(send[s2]) > jn:
                jn = int(send[s2])
        has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
        cand[best, :] = res
    return nout
