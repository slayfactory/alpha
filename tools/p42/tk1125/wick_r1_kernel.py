#!/usr/bin/env python3
"""TK-1125 R1 kernel: the h6c ladder on EVENT clocks instead of the 1-s grid. No grid, no origin, no step: a shift of the whole tape by any number of ms gives the same fills (the tape-shift test, `wick_r1.py shift`).
Owner: «почему не по ивентам?» · «почему 10 секунд? что за магические числа?» · «все нужно в ПРОЦЕНТАХ!» · «а нужно чтобы он не денег добавил а идиотизма сократил»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R1 (branch t3/tk1125-wick-spec-v2-review).

Three clocks replace the grid of `wick_p1a_kernel.machines_p1a` (everything else is that kernel: the h6c ladder, the one-order-per-price ledger across windows, no re-entry, the target guard, maker 1.4 / taker 3.5 bps, 4 ms):
 1. the CENTRE is updated on every print with a memory tau in seconds: dc/dt = clip(P - c, +-4 sigma) / tau, P = the last print (piecewise constant); at the print i (dt = t_i - t_{i-1}) c_i = c_{i-1} + (1 - exp(-dt / tau)) clip(p_{i-1} - c_{i-1}).
    `c[i]` is the centre at the instant t_i; after t_i it relaxes to p_i: c(t) = p_i + (c_i - p_i) exp(-(t - t_i) / tau) (`centre_at`). The exit target is the SAME centre: tick_round(c(t - lat)).
    sigma (scale of a move away from the centre, the unit of the gate, of the clip and of the floor) = 1.4826 x the TIME-WEIGHTED median of |p_{i-1} - c_{i-1}| / c_{i-1} over the last 1 800 s (a histogram of 1 % buckets, the median pointer
    moves with every print), times the centre, not below 2 bps of the centre, known after 300 s of tape. The base took the median of the 1-s innovations of a grid; here the sample of an interval is weighted by its length.
 2. the GATE is evaluated at EVERY print: the range of the prints of the last 1 s (a sliding window, the print itself included) >= 1.5 sigma, inside an armed second of the selector (`sel` is a mask per print).
 3. the LEVELS are placed at the gate-on print (when no order is held), effective at print time + 4 ms, held H seconds: the rung j of the buy side sits j x V below the lowest print of the last 10 s, the sell side j x V above the highest,
    V = the largest 1-s range seen at any print of the last 10 s (the same leg window and the same V_10 as the base, as sliding windows); the rung is placed only if the last print is on the right side of the level and the level is at least
    `dfloor` sigma from the centre (the coin's own floor); the next decision is the first print at or after the placement time + H.
Fill: a print through the level by more than half a tick inside [placement + 4 ms, placement + 4 ms + H) fills the maker order at the level; a refused fill (a same-side open position of the coin at the same price, or a target not beyond the entry) is dropped
and the rung waits for the next placement; a rung fills at most once per window (no re-entry). The exit is `wick_k8_kernel.exit_k8` with take = stop = 0 (the live centre target, no clock, the end of the tape slice as the closer) with the centre above.
out columns (20): vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, sigma, unit, t_place, mfe, mae, t_res, nmsg, hold_s, nmsg_1s."""
import numba
import numpy as np

from coin_fit import MK, TK
from levers import tick_round

KMAX = 64
NBK = 2400                                                    # buckets of the relative deviation: bucket b covers [X0 x 1.01^(b-1), X0 x 1.01^b)
X0 = 1e-7
LNR = float(np.log(1.01))
SIG_WIN = 1_800_000.0                                         # ms of the sigma history (the base: 1 800 s)
SIG_WARM = 300_000.0                                          # ms of tape before sigma is known (the base: 300 s)
SIG_FLOOR = 2e-4                                              # of the centre (the base: 2 bps)
CLIP = 4.0                                                    # of sigma (the base)
RANGE_WIN = 1000.0                                            # ms, the gate window (the base: the last 1-s bin)
LEG_WIN = 10_000.0                                            # ms, the leg window of V_10 and of the 10-s extreme (the base: W = 10 s)
GATE_K = 1.5                                                  # of sigma (the base)


@numba.njit(cache=True)
def centre_sigma(t, p, tau, cl, sig_win, sig_warm, floor_rel):
    """c[i] = the centre at t_i (before the print i is the held price), sg[i] = sigma after the interval that ends at t_i (NaN before sig_warm ms of tape). Causal: print i is first used at t_{i+1}."""
    n = t.shape[0]
    c = np.empty(n)
    sg = np.full(n, np.nan)
    hist = np.zeros(NBK, np.int64)
    bk = np.zeros(n, np.int32)
    tot = np.int64(0)
    cumb = np.int64(0)                                        # the weight of the buckets below m
    m = 0
    head = 1
    c[0] = p[0]
    for i in range(1, n):
        wdt = np.int64(t[i] - t[i - 1])
        cp = c[i - 1]
        dev = p[i - 1] - cp
        e = dev
        sp = sg[i - 1]
        if sp == sp:
            lim = cl * sp
            if e > lim:
                e = lim
            elif e < -lim:
                e = -lim
        c[i] = cp + (1.0 - np.exp(-wdt / tau)) * e
        if wdt > 0:
            x = abs(dev) / cp
            b = 0
            if x >= X0:
                b = int(np.log(x / X0) / LNR) + 1
                if b >= NBK:
                    b = NBK - 1
            bk[i] = b
            hist[b] += wdt
            tot += wdt
            if b < m:
                cumb += wdt
        lim_t = t[i] - sig_win
        while head <= i and t[head] <= lim_t:
            w = np.int64(t[head] - t[head - 1])
            if w > 0:
                bb = bk[head]
                hist[bb] -= w
                tot -= w
                if bb < m:
                    cumb -= w
            head += 1
        if tot > 0:
            while m > 0 and 2 * cumb >= tot:
                m -= 1
                cumb -= hist[m]
            while m < NBK - 1 and 2 * (cumb + hist[m]) < tot:
                cumb += hist[m]
                m += 1
            if t[i] - t[0] >= sig_warm:
                rep = 0.5 * X0 if m == 0 else X0 * np.exp((m - 0.5) * LNR)
                sig = 1.4826 * rep * c[i]
                fl = floor_rel * c[i]
                sg[i] = sig if sig > fl else fl
    return c, sg


@numba.njit(cache=True)
def centre_at(t, p, c, tau, jj, tq):
    """(index jj of the last print with t <= tq, the centre at tq): the pointer only moves forward."""
    n = t.shape[0]
    while jj + 1 < n and t[jj + 1] <= tq:
        jj += 1
    return jj, p[jj] + (c[jj] - p[jj]) * np.exp(-(tq - t[jj]) / tau)


@numba.njit(cache=True)
def place_pass(t, p, c, sg, i0, i1, sel, hold, lat, gate_k, lad, tick, dfloor, range_win, leg_win,
               pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit):
    """The placements of one window over the prints i0 .. i1 - 1 -> their number, -1 when the buffers are too small. Sliding windows are monotone deques over the print indices (the prints before i0 only fill the windows).
    A placement = the gate-on print i, the levels of the 2 x len(lad) rungs (NaN = not placed), the first print j >= i + 1 with t >= t_i + lat (ja) and the end of the order t_i + lat + hold (te); pmin / pmax = the lowest / highest print of [ja, te) inside the window."""
    n = t.shape[0]
    cap = pl_i.shape[0]
    nr = lad.shape[0]
    half = 0.5 * tick
    j0 = i0
    while j0 > 0 and t[j0 - 1] >= t[i0] - leg_win - range_win:
        j0 -= 1
    m = i1 - j0
    q1n = np.empty(m, np.int64)
    q1x = np.empty(m, np.int64)
    qln = np.empty(m, np.int64)
    qlx = np.empty(m, np.int64)
    qv = np.empty(m, np.int64)
    rv = np.empty(m)
    h1n = 0
    t1n = 0
    h1x = 0
    t1x = 0
    hln = 0
    tln = 0
    hlx = 0
    tlx = 0
    hv = 0
    tv = 0
    npl = 0
    nxt = -1e30
    for j in range(j0, i1):
        tj = t[j]
        pj = p[j]
        while t1n > h1n and p[q1n[t1n - 1]] >= pj:
            t1n -= 1
        q1n[t1n] = j
        t1n += 1
        while t1x > h1x and p[q1x[t1x - 1]] <= pj:
            t1x -= 1
        q1x[t1x] = j
        t1x += 1
        while t[q1n[h1n]] <= tj - range_win:
            h1n += 1
        while t[q1x[h1x]] <= tj - range_win:
            h1x += 1
        while tln > hln and p[qln[tln - 1]] >= pj:
            tln -= 1
        qln[tln] = j
        tln += 1
        while tlx > hlx and p[qlx[tlx - 1]] <= pj:
            tlx -= 1
        qlx[tlx] = j
        tlx += 1
        while t[qln[hln]] <= tj - leg_win:
            hln += 1
        while t[qlx[hlx]] <= tj - leg_win:
            hlx += 1
        r1 = p[q1x[h1x]] - p[q1n[h1n]]
        rv[j - j0] = r1
        while tv > hv and rv[qv[tv - 1] - j0] <= r1:
            tv -= 1
        qv[tv] = j
        tv += 1
        while t[qv[hv]] <= tj - leg_win:
            hv += 1
        if j < i0 or tj < nxt:
            continue
        if sel[j - i0] == 0:
            continue
        sgj = sg[j]
        if sgj != sgj or r1 < gate_k * sgj:
            continue
        cj = c[j]
        lowv = p[qln[hln]]
        highv = p[qlx[hlx]]
        vv = rv[qv[hv] - j0]
        if vv <= 0.0:
            continue
        if npl >= cap:
            return -1
        placed = 0
        for key in range(2 * nr):
            sdi = 0 if key < nr else 1
            sd = 1.0 if sdi == 0 else -1.0
            raw = (lowv if sdi == 0 else highv) - sd * lad[key % nr] * vv
            if sd > 0:
                L = np.floor(raw / tick + 1e-9) * tick
            else:
                L = np.ceil(raw / tick - 1e-9) * tick
            ok = True
            if dfloor > 0.0 and sd * (cj - L) < dfloor * sgj:
                ok = False
            if sd * (pj - L) <= half:
                ok = False
            if ok:
                pl_lvl[npl, key] = L
                placed += 1
            else:
                pl_lvl[npl, key] = np.nan
        if placed == 0:
            continue
        ts = tj + lat
        te = ts + hold
        ja = j + 1
        while ja < i1 and t[ja] < ts:
            ja += 1
        lo = np.inf
        hi = -np.inf
        jb = ja
        while jb < i1 and t[jb] < te:
            v = p[jb]
            if v < lo:
                lo = v
            if v > hi:
                hi = v
            jb += 1
        pl_i[npl] = j
        pl_ja[npl] = ja
        pl_te[npl] = te
        pl_min[npl] = lo
        pl_max[npl] = hi
        pl_cen[npl] = cj
        pl_sig[npl] = sgj
        pl_unit[npl] = vv
        npl += 1
        nxt = tj + hold
    return npl


@numba.njit(cache=True)
def next_fill(t, p, i1, tick, key, nr, k0, npl, pl_ja, pl_te, pl_min, pl_max, pl_lvl):
    """The first fill of the rung `key` from the placement k0 on -> (found, print j, placement k)."""
    half = 0.5 * tick
    sd = 1.0 if key < nr else -1.0
    for k in range(k0, npl):
        L = pl_lvl[k, key]
        if L != L:
            continue
        if sd > 0:
            if not (L - pl_min[k] > half):
                continue
        else:
            if not (pl_max[k] - L > half):
                continue
        j = pl_ja[k]
        te = pl_te[k]
        while j < i1 and t[j] < te:
            if sd * (L - p[j]) > half:
                return True, j, k
            j += 1
    return False, -1, -1


@numba.njit(cache=True)
def exit_r1(t, p, c, tau, n, ie, entry_p, sd, fee_in, tick, lat, timeout, tlat):
    """exit_k8 with take = stop = 0 on the event centre: (index of the exit print, exit price, how, net bps, mfe bps, mae bps, order messages). how 0 maker at the live centre, 1 taker at the arrival of the order (the target is already passed),
    2 time-out, 3 end of tape. The target at the print k is tick_round(c(t_k - lat)); the order messages = 1 + the prints at which the rounded target differs from the one before (an upper bound: every print),
    nmsg_1s = 1 + the same count with at most one amendment a second (the budget of the 1-s grid: the base amends once a grid second in which the level changes). The fills do not use the throttled order."""
    half = 0.5 * tick
    te = t[ie]
    ta = te + lat
    j = ie
    while j < n and t[j] < ta:
        j += 1
    mfe = 0.0
    mae = 0.0
    kx = -1
    xp = 0.0
    how = 0
    fee = MK
    nmsg = 1
    nmsg1 = 1
    if j >= n:
        kx = n - 1
        xp = p[n - 1]
        how = 3
        fee = TK
    else:
        jj, cq = centre_at(t, p, c, tau, ie, t[j] - lat)
        tg0 = tick_round(cq, sd, tick)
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
            prev = tg0
            prev1 = tg0
            tsent = t[j]
            while k < n:
                jj, cq = centre_at(t, p, c, tau, jj, t[k] - lat)
                eff = tick_round(cq, sd, tick)
                if eff != prev:
                    nmsg += 1
                    prev = eff
                if eff != prev1 and t[k] - tsent >= 1000.0:
                    nmsg1 += 1
                    prev1 = eff
                    tsent = t[k]
                r = sd * (p[k] - entry_p) / entry_p * 1e4
                if r > mfe:
                    mfe = r
                if r < mae:
                    mae = r
                if sd * (p[k] - eff) > half:
                    kx = k
                    xp = eff
                    how = 0
                    fee = MK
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
    return kx, xp, how, net, mfe, mae, nmsg, nmsg1


@numba.njit(cache=True)
def machines_r1(t, p, c, tau, i0, i1, npl, pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit, hold, nr, tick, lat, timeout, vid, lg_t, lg_p, lg_n, out, nout, nrej):
    """Both sides x every rung over the placements of one window: the event merge of `machines_p1a` (the fills in the order of the entry print; the ledger of the open positions of the coin carries the one-price rule across windows; no re-entry).
    nrej[0] = fills refused by the one-price rule, nrej[1] = by the target guard. -> nout."""
    n = t.shape[0]
    nk = 2 * nr
    cand_j = np.full(nk, -1, np.int64)
    cand_k = np.full(nk, -1, np.int64)
    has = np.zeros(nk, np.bool_)
    op_to = np.zeros((2, KMAX))
    op_pin = np.zeros((2, KMAX))
    op_n = np.zeros(2, np.int64)
    for sdi in range(2):
        for q in range(min(int(lg_n[sdi]), KMAX)):
            op_to[sdi, q] = lg_t[sdi, q]
            op_pin[sdi, q] = lg_p[sdi, q]
        op_n[sdi] = min(int(lg_n[sdi]), KMAX)
    for key in range(nk):
        f, j, k = next_fill(t, p, i1, tick, key, nr, 0, npl, pl_ja, pl_te, pl_min, pl_max, pl_lvl)
        has[key] = f
        cand_j[key] = j
        cand_k[key] = k
    cap = out.shape[0]
    while True:
        best = -1
        bi = n + 5
        for key in range(nk):
            if has[key] and cand_j[key] < bi:
                bi = cand_j[key]
                best = key
        if best < 0:
            break
        sdi = 0 if best < nr else 1
        sd = 1.0 if sdi == 0 else -1.0
        r = best % nr
        ie = bi
        kp = cand_k[best]
        te = t[ie]
        entry_p = pl_lvl[kp, best]
        m = 0
        for q in range(op_n[sdi]):
            if op_to[sdi, q] > te:
                op_to[sdi, m] = op_to[sdi, q]
                op_pin[sdi, m] = op_pin[sdi, q]
                m += 1
        op_n[sdi] = m
        refuse = 0
        for q in range(m):
            if abs(op_pin[sdi, q] - entry_p) < 0.5 * tick:
                refuse = 1
        if refuse == 0 and sd * (tick_round(pl_cen[kp], sd, tick) - entry_p) <= 0.0:
            refuse = 2
        if refuse != 0:
            nrej[refuse - 1] += 1
            f, j, k = next_fill(t, p, i1, tick, best, nr, kp + 1, npl, pl_ja, pl_te, pl_min, pl_max, pl_lvl)
            has[best] = f
            cand_j[best] = j
            cand_k[best] = k
            continue
        kx, xp, how, net, mfe, mae, nmsg, nmsg1 = exit_r1(t, p, c, tau, n, ie, entry_p, sd, MK, tick, lat, timeout, 1)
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
            out[nout, 9] = entry_p
            out[nout, 10] = pl_cen[kp]
            out[nout, 11] = pl_sig[kp]
            out[nout, 12] = pl_unit[kp]
            out[nout, 13] = t[pl_i[kp]]
            out[nout, 14] = mfe
            out[nout, 15] = mae
            out[nout, 16] = t[kx]
            out[nout, 17] = nmsg
            out[nout, 18] = hold
            out[nout, 19] = nmsg1
        if op_n[sdi] < KMAX and nout < cap:
            op_to[sdi, op_n[sdi]] = t[kx]
            op_pin[sdi, op_n[sdi]] = entry_p
            op_n[sdi] += 1
        nout += 1
        has[best] = False
    return nout
