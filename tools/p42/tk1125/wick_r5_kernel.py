#!/usr/bin/env python3
"""TK-1125 R5 kernel: the owner's exit list applied per STACK (all open same-side fills of a coin in one window), on fixed fills (the R2 gated base), 1-s grid clock.
Owner: «стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «я сказал и то и это, и трейл тейк и трейл стоп» · «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R5 and §5.

`stack_walk` walks ONE window of one coin: the candidates (`wick_r2_kernel.gen_candidates_r2` rows; fills are fixed, an exit does not move an entry) are admitted in the order of their entry print; every open same-side leg belongs to ONE stack (long = side 0, short = side 1).
Per print, per side: (1) fills of this print join the stack; (2) a taker order that arrives at this print (stop / trailing stop / breakeven, sent `lat` earlier) closes EVERY open leg of the side at the print; a cut order that arrives cuts every open leg; (3) the stack's open P&L, average price and take levels are computed; (4) every leg whose
exit orders have arrived rests at the nearer (to the entry) of its own target and the stack's take level, a print beyond the level by more than half a tick is the exit (maker, at the level); a level that was already passed by the previous print when it was (re)placed is a marketable order (taker at the print); (5) taker triggers on the stack; (6) trackers.
With every parameter 0 the walker is `wick_e1_kernel.walk_rule` with every parameter 0 fill by fill (the reconcile of the run and the unit test): the live centre of the 1-s grid (re-pegged every second, `lat` old), a maker exit at the centre, a taker at the arrival print when the target is already through, a taker at the end of the tape.
Parameters par (NPAR = 18; every distance in PERCENT):
  0 stopcap  stack stop: the stack's open P&L (mark at the print, before fees) <= -x % of the coin's capital (cap_usd) -> taker for the whole stack (how 8)
  1 stoppx   stack stop: the print is x % beyond the stack's average price (how 9)
  2 stopnat  stack stop: the print is x NATR beyond the stack's average price (NATR = the mean of the open fills' NATR at their entries, a fraction of the price; how 17)
  3 takepx   stack take: a maker take for the whole stack at the average price x % in profit (how 7)
  4 takenat  stack take at x NATR in profit (how 7)
  5 rr       risk-reward: the take = rr x the stack stop distance (stoppx in %, or stopnat in NATR); replaces 3 / 4
  6 avgarm   exit at the stack's average price: from the avgarm-th open fill of the stack the take level is the average price + avgoff % (maker, how 15); the level stays armed until the stack is empty
  7 avgoff   offset of that level in % of the average price in profit (0 = the gross average; the round trip of both maker fees = 0.028 = breakeven)
  8 cutk     size cut: when the cutk-th fill of the stack is open, a market order (arrives lat later) closes the fraction cutf of EVERY open leg (once per stack); the rest keeps every other rule
  9 cutf     the fraction cut (0.5)
 10 bea      breakeven: once the best print is a % in profit over the stack's average, a taker stop at the average price + both fees (how 13)
 11 tsa      trailing stop activation: the best print (before this one) is a % in profit over the average price
 12 tsb      trailing stop: a taker stop b % of the average price behind the best print (how 12); on when tsb > 0
 13 ttk      trailing take (i): the take level = the worst print since the stack began (prints at least lat old) + k % of the average price; the first bounce is the exit (maker, how 10)
 14 cmode    1 = the centre is FROZEN at the decision second of each fill (the target never moves)
 15 far      m > 0: every fill is split in two halves, one rests at the live centre, the other at the FAR target = entry + m x (the distance entry -> target at the decision) (how 16)
A leg's maker fee is MK = 1.4 bps, the taker fee TK = 3.5 bps, the order delay `lat` = 4 ms (`coin_fit`). The size of a fill is 500 $ (the weight of the stack's average price and of its P&L).
how: 0 live centre (maker), 1 taker at the arrival print (target already through / level marketable), 3 end of the tape, 7 take, 8 stop % capital, 9 stop %, 10 trailing take (i), 12 trailing stop, 13 breakeven, 15 average-price exit, 16 far target, 17 stop NATR, 19 stop from the deepest rung.
Output X[c, :] per fill (8): exit index of the last leg, its time, its price, its how, net bps of the 500 $ position (halves and cut pieces weighted), mfe, mae (bps of the entry price before fees, from the arrival of the exit order to the last exit, K8 definition), cut flag (1 = a cut piece exists)."""
import numba
import numpy as np

from coin_fit import CL, MK, SMIN, STEP, TK
from levers import tick_round

(P_STOPCAP, P_STOPPX, P_STOPNAT, P_TAKEPX, P_TAKENAT, P_RR, P_AVGARM, P_AVGOFF, P_CUTK, P_CUTF, P_BEA, P_TSA, P_TSB, P_TTK, P_CMODE, P_FAR, P_RGK, P_RGX) = range(18)
NPAR = 18
POS = 500.0
BIG = 1e300


@numba.njit(cache=True)
def centre_tau(y, sg, kg):
    """The 1-s grid centre of `coin_fit.grid_filter` with the gain kg (memory 1 / kg seconds) on the base's own y and sigma: kg = 0.05 reproduces `c` of the base bit by bit."""
    ns = y.shape[0]
    c = np.empty(ns)
    c[0] = y[0]
    for s in range(1, ns):
        e = y[s] - c[s - 1]
        if s >= SMIN:
            lim = CL * sg[s]
            if e > lim:
                e = lim
            elif e < -lim:
                e = -lim
        c[s] = c[s - 1] + kg * e
    return c


@numba.njit(cache=True)
def _close(l, frac, k, xp, how, fee, ep, sd, st, qty, acc, exk, exv, exh, final):
    """Close `frac` of the leg's remaining size (final: all of it) at price xp: its net (bps of the position, both fees) is added to the leg's account."""
    q = qty[l] if final else frac * qty[l]
    acc[l] += q * (sd * (xp - ep) / ep * 1e4 - MK - fee)
    qty[l] -= q
    if final:
        qty[l] = 0.0
        st[l] = 2
        exk[l] = k
        exv[l] = xp
        exh[l] = how


@numba.njit(cache=True)
def _rung_hit(ol, m, arrj, k, nlp, rg, par, sd, pk):
    """TK-1125 P5d: True when the print pk is at or beyond the stop level of ANY open leg whose exit order has arrived (`arrj[l] <= k`): the leg's fill has the deepest rung price rg[c, 0] and its distance from the centre rg[c, 1]
    (both known at the decision second); the stop = the rung - sd x (rgk x distance + rgx / 100 x rung price). A fill without a rung (nan) never triggers."""
    for q in range(m):
        l = ol[q]
        if arrj[l] > k:
            continue
        c = l // nlp
        deep = rg[c, 0]
        if deep != deep:
            continue
        mg = par[P_RGK] * rg[c, 1] + par[P_RGX] / 100.0 * deep
        if sd * (pk - (deep - sd * mg)) <= 0.0:
            return True
    return False


@numba.njit(cache=True)
def stack_walk(t, p, n, tick, lat, gcx, own_gc, w0, cand, nc, natf, cap_usd, par, X, rg=None):
    """One window, one coin, one cell. t, p: the window's tape; gcx: the 1-s grid centre used for the exits (own_gc = True: the base centre, the stored target `cand[:, 9]` is used);
    cand: rows of `gen_candidates_r2` (18 columns) sorted by the entry print, nc rows; natf (nc): the NATR of the fill as a fraction of the price (nan = unknown); cap_usd: the coin's capital; par: NPAR; X (nc, 8) out;
    rg (nc, 2) = per fill (deepest rung price, its distance from the centre) for the stops from the rung (par 16 / 17), None = not used."""
    half = 0.5 * tick
    ns = gcx.shape[0]
    far_m = par[P_FAR]
    nlp = 2 if far_m > 0.0 else 1
    nl = nc * nlp
    st = np.zeros(nl, np.int8)
    qty = np.ones(nl)
    acc = np.zeros(nl)
    arrj = np.zeros(nl, np.int64)
    exk = np.full(nl, -1, np.int64)
    exv = np.zeros(nl)
    exh = np.zeros(nl, np.int64)
    lw = np.empty(nl)
    lfix = np.zeros(nl)
    lmode = np.zeros(nl, np.int8)
    tgt0 = np.empty(nc)
    cutflag = np.zeros(nc)
    frozen = par[P_CMODE] > 0.0
    for c in range(nc):
        sd = cand[c, 1]
        ep = cand[c, 4]
        s0 = int(cand[c, 10])
        if s0 < 0:
            s0 = 0
        if s0 >= ns:
            s0 = ns - 1
        if own_gc:
            tg = cand[c, 9]
        else:
            tg = tick_round(cand[c, 5] + 1.0 * (gcx[s0] - cand[c, 5]), sd, tick)
        tgt0[c] = tg
        if nlp == 2:
            dist = sd * (tg - ep)
            lw[2 * c] = 0.5
            lw[2 * c + 1] = 0.5
            lmode[2 * c + 1] = 1
            lfix[2 * c + 1] = tick_round(ep + sd * far_m * dist, sd, tick)
            if frozen:
                lmode[2 * c] = 1
                lfix[2 * c] = tg
        else:
            lw[c] = 1.0
            if frozen:
                lmode[c] = 1
                lfix[c] = tg
    olist = np.empty((2, nl), np.int64)
    on = np.zeros(2, np.int64)
    npar_open = np.zeros(2, np.int64)
    best_ps = np.zeros(2)
    worst_ps = np.full(2, BIG)
    qlp = np.zeros(2, np.int64)
    pend_k = np.full(2, -1, np.int64)
    pend_how = np.zeros(2, np.int64)
    pend_cut = np.full(2, -1, np.int64)
    cut_done = np.zeros(2, np.bool_)
    armed = np.zeros(2, np.bool_)
    ts_on = np.zeros(2, np.bool_)
    be_on = np.zeros(2, np.bool_)
    nx = 0
    k = int(cand[0, 2]) if nc > 0 else n
    while k < n:
        if on[0] == 0 and on[1] == 0:
            if nx >= nc:
                break
            if int(cand[nx, 2]) > k:
                k = int(cand[nx, 2])
        tk = t[k]
        pk = p[k]
        # 1. admissions of this print
        while nx < nc and int(cand[nx, 2]) == k:
            c = nx
            sd = cand[c, 1]
            s = 0 if sd > 0.0 else 1
            if on[s] == 0:
                best_ps[s] = sd * pk
                worst_ps[s] = BIG
                qlp[s] = k
                pend_k[s] = -1
                pend_cut[s] = -1
                cut_done[s] = False
                armed[s] = False
                ts_on[s] = False
                be_on[s] = False
            j = int(np.searchsorted(t, tk + lat))
            for q in range(nlp):
                l = c * nlp + q
                st[l] = 1
                arrj[l] = j
                olist[s, on[s]] = l
                on[s] += 1
            npar_open[s] += 1
            nx += 1
        for s in range(2):
            if on[s] == 0:
                continue
            sd = 1.0 if s == 0 else -1.0
            m_ = 0
            for q in range(on[s]):
                if st[olist[s, q]] == 1:
                    olist[s, m_] = olist[s, q]
                    m_ += 1
            on[s] = m_
            if on[s] == 0:
                continue
            # 2. orders that arrive at this print
            if pend_k[s] == k:
                for q in range(on[s]):
                    l = olist[s, q]
                    c = l // nlp
                    _close(l, 1.0, k, pk, pend_how[s], TK, cand[c, 4], sd, st, qty, acc, exk, exv, exh, True)
                on[s] = 0
                npar_open[s] = 0
                pend_k[s] = -1
                pend_cut[s] = -1
                continue
            if pend_cut[s] == k:
                for q in range(on[s]):
                    l = olist[s, q]
                    c = l // nlp
                    _close(l, par[P_CUTF], k, pk, 18, TK, cand[c, 4], sd, st, qty, acc, exk, exv, exh, False)
                    cutflag[c] = 1.0
                cut_done[s] = True
                pend_cut[s] = -1
            # 3. the stack
            nsum = 0.0
            usum = 0.0
            upl = 0.0
            nw = 0.0
            nat = 0.0
            natok = True
            nact = 0
            for q in range(on[s]):
                l = olist[s, q]
                c = l // nlp
                w = POS * lw[l] * qty[l]
                u = w / cand[c, 4]
                nsum += w
                usum += u
                upl += u * sd * (pk - cand[c, 4])
                if natf[c] == natf[c]:
                    nat += w * natf[c]
                    nw += w
                else:
                    natok = False
                if arrj[l] <= k:
                    nact += 1
            avg = nsum / usum
            natfr = nat / nw if (natok and nw > 0.0) else np.nan
            # the cut order of this stack: the cutk-th open fill
            if par[P_CUTK] > 0.0 and (not cut_done[s]) and pend_cut[s] < 0 and npar_open[s] >= int(par[P_CUTK]):
                m = int(np.searchsorted(t, tk + lat))
                if m <= k:
                    m = k + 1
                if m < n:
                    pend_cut[s] = m
            # worst print since the stack began (prints at least lat old)
            if par[P_TTK] > 0.0:
                while qlp[s] < k and t[qlp[s]] <= tk - lat:
                    e = sd * p[qlp[s]]
                    if e < worst_ps[s]:
                        worst_ps[s] = e
                    qlp[s] += 1
            # take levels: the nearer to the entry wins
            has_s = False
            lvl_s = 0.0
            how_s = 7
            take_d = 0.0
            if par[P_RR] > 0.0:
                if par[P_STOPPX] > 0.0:
                    take_d = par[P_RR] * par[P_STOPPX] / 100.0 * avg
                elif par[P_STOPNAT] > 0.0 and natfr == natfr:
                    take_d = par[P_RR] * par[P_STOPNAT] * natfr * avg
            else:
                if par[P_TAKEPX] > 0.0:
                    take_d = par[P_TAKEPX] / 100.0 * avg
                if par[P_TAKENAT] > 0.0 and natfr == natfr:
                    dn = par[P_TAKENAT] * natfr * avg
                    if take_d == 0.0 or dn < take_d:
                        take_d = dn
            if take_d > 0.0:
                has_s = True
                lvl_s = avg + sd * take_d
            if par[P_AVGARM] > 0.0:
                if (not armed[s]) and npar_open[s] >= int(par[P_AVGARM]):
                    armed[s] = True
                if armed[s]:
                    la = avg + sd * par[P_AVGOFF] / 100.0 * avg
                    if (not has_s) or sd * (la - lvl_s) < 0.0:
                        has_s = True
                        lvl_s = la
                        how_s = 15
            if par[P_TTK] > 0.0 and worst_ps[s] < BIG * 0.5:
                lt = sd * (worst_ps[s] + par[P_TTK] / 100.0 * avg)
                if (not has_s) or sd * (lt - lvl_s) < 0.0:
                    has_s = True
                    lvl_s = lt
                    how_s = 10
            if has_s:
                lvl_s = tick_round(lvl_s, sd, tick)
            # 4. the legs
            closed_any = False
            for q in range(on[s]):
                l = olist[s, q]
                if arrj[l] > k:
                    continue
                c = l // nlp
                ep = cand[c, 4]
                if k == arrj[l]:
                    tg0 = tgt0[c] if lmode[l] == 0 else lfix[l]
                    if has_s and sd * (lvl_s - tg0) < 0.0:
                        tg0 = lvl_s
                    if k > 0 and sd * (p[k - 1] - tg0) > half:
                        _close(l, 1.0, k, pk, 1, TK, ep, sd, st, qty, acc, exk, exv, exh, True)
                        closed_any = True
                        continue
                if lmode[l] == 0:
                    si = int((tk - lat - w0) // STEP)
                    if si < 0:
                        si = 0
                    if si >= ns:
                        si = ns - 1
                    eff = tick_round(cand[c, 5] + 1.0 * (gcx[si] - cand[c, 5]), sd, tick)
                    how_e = 0
                else:
                    eff = lfix[l]
                    how_e = 16 if (nlp == 2 and (l % 2) == 1) else 0
                used_s = False
                if has_s and sd * (lvl_s - eff) < 0.0:
                    eff = lvl_s
                    how_e = how_s
                    used_s = True
                if sd * (pk - eff) > half:
                    if used_s and k > arrj[l] and sd * (p[k - 1] - eff) > half:
                        _close(l, 1.0, k, pk, 1, TK, ep, sd, st, qty, acc, exk, exv, exh, True)
                    else:
                        _close(l, 1.0, k, eff, how_e, MK, ep, sd, st, qty, acc, exk, exv, exh, True)
                    closed_any = True
            if closed_any:
                m_ = 0
                for q in range(on[s]):
                    l = olist[s, q]
                    if st[l] == 1:
                        olist[s, m_] = l
                        m_ += 1
                on[s] = m_
                cnt = 0                                                # open fills of the side = parents with an open leg (the legs of one parent are adjacent in the list)
                last = -1
                for q in range(on[s]):
                    c2 = olist[s, q] // nlp
                    if c2 != last:
                        cnt += 1
                        last = c2
                npar_open[s] = cnt
                if on[s] == 0:
                    pend_k[s] = -1
                    pend_cut[s] = -1
                    continue
                nsum = 0.0
                usum = 0.0
                upl = 0.0
                nact = 0
                for q in range(on[s]):
                    l = olist[s, q]
                    c = l // nlp
                    w = POS * lw[l] * qty[l]
                    u = w / cand[c, 4]
                    nsum += w
                    usum += u
                    upl += u * sd * (pk - cand[c, 4])
                    if arrj[l] <= k:
                        nact += 1
                avg = nsum / usum
            # 5. taker triggers on the stack (the order arrives lat later; the first print at or after is the exit)
            if pend_k[s] < 0 and nact > 0:
                trig = 0
                exc = (best_ps[s] - sd * avg) / avg * 100.0
                if par[P_STOPCAP] > 0.0 and cap_usd > 0.0 and upl <= -par[P_STOPCAP] / 100.0 * cap_usd:
                    trig = 8
                elif par[P_STOPPX] > 0.0 and sd * (pk - (avg - sd * par[P_STOPPX] / 100.0 * avg)) <= 0.0:
                    trig = 9
                elif par[P_STOPNAT] > 0.0 and natfr == natfr and sd * (pk - (avg - sd * par[P_STOPNAT] * natfr * avg)) <= 0.0:
                    trig = 17
                else:
                    if rg is not None:
                        if (par[P_RGK] > 0.0 or par[P_RGX] > 0.0) and _rung_hit(olist[s], on[s], arrj, k, nlp, rg, par, sd, pk):
                            trig = 19
                    if trig == 0:
                        if par[P_TSB] > 0.0 and (not ts_on[s]) and exc >= par[P_TSA]:
                            ts_on[s] = True
                        if par[P_BEA] > 0.0 and (not be_on[s]) and exc >= par[P_BEA]:
                            be_on[s] = True
                        if par[P_TSB] > 0.0 and ts_on[s] and sd * pk <= best_ps[s] - par[P_TSB] / 100.0 * avg:
                            trig = 12
                        elif par[P_BEA] > 0.0 and be_on[s] and sd * (pk - avg * (1.0 + sd * (MK + TK) * 1e-4)) <= 0.0:
                            trig = 13
                if trig > 0:
                    m = int(np.searchsorted(t, tk + lat))
                    if m <= k:
                        m = k + 1
                    pend_k[s] = m if m < n else n
                    pend_how[s] = trig
            # 6. trackers (after the triggers: the best print BEFORE this print is what a trigger sees)
            if sd * pk > best_ps[s]:
                best_ps[s] = sd * pk
        k += 1
    # end of the tape: every leg still open leaves at the last print (taker)
    for l in range(nl):
        if st[l] == 1:
            c = l // nlp
            sd = cand[c, 1]
            _close(l, 1.0, n - 1, p[n - 1], 3, TK, cand[c, 4], sd, st, qty, acc, exk, exv, exh, True)
    for c in range(nc):
        sd = cand[c, 1]
        ep = cand[c, 4]
        net = 0.0
        kx = -1
        xp = 0.0
        hw = 0
        for q in range(nlp):
            l = c * nlp + q
            net += lw[l] * acc[l]
            if exk[l] >= kx:
                kx = exk[l]
                xp = exv[l]
                hw = exh[l]
        j0 = int(np.searchsorted(t, t[int(cand[c, 2])] + lat))
        mfe = 0.0
        mae = 0.0
        for m in range(j0, kx + 1):
            r = sd * (p[m] - ep) / ep * 1e4
            if r > mfe:
                mfe = r
            if r < mae:
                mae = r
        X[c, 0] = kx
        X[c, 1] = t[kx]
        X[c, 2] = xp
        X[c, 3] = hw
        X[c, 4] = net
        X[c, 5] = mfe
        X[c, 6] = mae
        X[c, 7] = cutflag[c]
