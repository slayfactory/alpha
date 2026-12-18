#!/usr/bin/env python3
"""TK-1125 R2 kernel: the h6c ladder with the entry depth in PERCENT of the price, the leg window W and ONE slide gate as arguments, on BOTH clocks (the 1-s grid of E1 and the event clock of R1).
Owner: «почему 10 секунд? что за магические числа?» · «почему 15 процентиль?» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R2. Depends on R1 (`wick_r1_kernel.py`, branch t3/tk1125-event-clock-r1): the centre, sigma, the exit and the fill scan are imported from it.

Three arguments are new against the base on either clock (all off = the base fill by fill, the unit tests):
  floor in % of the price   a rung is NOT placed when its distance from the live centre is under `fpct` x centre (fpct = 0.01 / 0.02 / 0.03; 0 = none). It replaces the coin's own p15 floor (`dfloor`, sigma units), which a cell of the grid sets to 0.
  depth gate in V           a rung is NOT placed when its distance from the live centre is over `dmaxv` x V (V = the burst unit of the same instant = the rung spacing; 0 = off); the N2 gate of the same name, here at placement (the same instant as its fill check).
  approach share gate       on the grid: the second is off when R_short / R_long < th (ranges of the last short / long seconds known at the second; done by the caller as a mask on `act`);
                            on the event clock: a gate-on print places nothing when R_short / R_long < th (ranges of the prints of the last short / long seconds, the print itself included) (`sh_pair` 0 / 1 / 2 = 5 / 30, 10 / 60, 20 / 120 s; -1 = off).
The leg window W is `leg_win` (event clock) and the rung arrays of `wick_burst.rung_arrays(dict(S13, W=W))` (grid).
Grid pieces: `next_entry_r2` is `wick_h9_kernel.next_entry_b` mode 0 (maker at the level) with the depth gate; `gen_candidates_r2` is `wick_e1_kernel.gen_candidates` with it, and keeps MFE / MAE / how / exit price.
Event pieces: `place_pass_r2` is `wick_r1_kernel.place_pass` with the three arguments, six sliding windows (5 / 10 / 20 / 30 / 60 / 120 s) for the shares and the count of rung orders placed; `machines_r2` is `machines_r1` with the shares written to the fill row.
machines_r2 out columns (23): those of machines_r1 (20) + sh_5_30, sh_10_60, sh_20_120 at the placement."""
import numba
import numpy as np

from coin_fit import MK, STEP
from levers import tick_round
from wick_e1_kernel import walk_rule, NP
from wick_r1_kernel import next_fill, exit_r1, KMAX

SHW = np.array([5000.0, 10000.0, 20000.0, 30000.0, 60000.0, 120000.0])         # ms: the windows of the approach share
SH_PAIRS = ((0, 3), (1, 4), (2, 5))                                            # (short, long) indices into SHW: 5 / 30, 10 / 60, 20 / 120 s
CAND_COLS = ("rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "target", "sec", "kx", "t_out", "net", "mfe", "mae", "how", "p_out")


@numba.njit(cache=True)
def next_entry_r2(t, p, i, i1, w0, gy, gc, gs, lbase, lunit, dfloor, dmaxv, act, send, smin, smax, sdi, sd, d, tick, lat, f, res):
    """`next_entry_b` mode 0 (the resting maker) + the depth gate: the first fill of the rung (side sdi / sd, multiple d of the burst unit) scanning the prints from i.
    res = (entry print, entry price, fee flag 0, level, centre, target, sigma, unit); False when there is none before i1."""
    ns = gc.shape[0]
    half = 0.5 * tick
    while i < i1:
        s = int((t[i] - lat - w0) // STEP)
        if s < 0 or s >= ns:
            i += 1
            continue
        nxt = send[s]
        if act[s] == 0:
            i = nxt
            continue
        cc = gc[s]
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
        if dmaxv > 0.0 and sd * (cc - L) > dmaxv * un:
            i = nxt
            continue
        if sd * (gy[s] - L) <= half:
            i = nxt
            continue
        if sd > 0:
            if smin[s] >= L - half:
                i = nxt
                continue
        elif smax[s] <= L + half:
            i = nxt
            continue
        if sd * (L - p[i]) > half:
            tgt = tick_round(L + f * (cc - L), sd, tick)
            res[0] = i
            res[1] = L
            res[2] = 0.0
            res[3] = L
            res[4] = cc
            res[5] = tgt
            res[6] = ss
            res[7] = un
            return True
        i += 1
    return False


@numba.njit(cache=True)
def gen_candidates_r2(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, dmaxv, act, send, smin, smax, ladder, tick, lat, led_t, led_p, led_s, led_n, cand, nrej, cap_n=0):
    """The base of one window (`wick_e1_kernel.gen_candidates`): the first fill of every rung, the target guard, one order per price over the coin's open positions (the ledger, carried across windows), no re-entry,
    the exit = the live centre (`walk_rule` with the zero rule). cand rows (18): CAND_COLS. nrej = (target guard, one price, cap) (nrej[2] only when cap_n > 0). -> number of candidates.
    cap_n (TK-1125 gap row 8, default 0 = off = the base fill by fill): R3's cap as `wick_p7_kernel.gen_p7`: a fill that would be the cap_n-th+1 same-side position of the coin open at its entry ms (the ledger, across windows) is refused and the rung is re-armed at the next decision second;
    the order of the refusals is the target guard, one price, then the cap (gen_r3's order, the gate being the caller's mask)."""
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
        has[key] = next_entry_r2(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, dmaxv, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, lat, 1.0, res)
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
            for q in range(led_n[0]):
                if led_t[q] > te:
                    led_t[m] = led_t[q]
                    led_p[m] = led_p[q]
                    led_s[m] = led_s[q]
                    m += 1
            led_n[0] = m
            nsame = 0
            for q in range(m):
                if led_s[q] == sd:
                    nsame += 1
                    if abs(led_p[q] - entry_p) < 0.5 * tick:
                        refuse = 2
            if refuse != 0:
                nrej[1] += 1
            elif cap_n > 0 and nsame >= cap_n:
                refuse = 3
                nrej[2] += 1
        if refuse != 0:
            jn = int(send[sf])
            if jn <= ie:
                jn = ie + 1
            has[best] = next_entry_r2(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, dmaxv, act, send, smin, smax, sdi, sd, ladder[r], tick, lat, 1.0, res)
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
            cand[nc, 14] = mfe
            cand[nc, 15] = mae
            cand[nc, 16] = how
            cand[nc, 17] = xp
            nc += 1
        if led_n[0] < led_t.shape[0]:
            led_t[led_n[0]] = t[kx]
            led_p[led_n[0]] = entry_p
            led_s[led_n[0]] = sd
            led_n[0] += 1
        has[best] = False                                          # no re-entry of a freed rung
    return nc


@numba.njit(cache=True)
def place_pass_r2(t, p, c, sg, i0, i1, sel, hold, lat, gate_k, lad, tick, dfloor, fpct, dmaxv, sh_pair, sh_th, range_win, leg_win, shw,
                  pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit, pl_sh, stat):
    """`wick_r1_kernel.place_pass` + the floor in % (fpct x the live centre), the depth gate (dmaxv x V), the approach share gate (sh_pair, sh_th) and the shares of every placement (pl_sh (cap, 3): 5 / 30, 10 / 60, 20 / 120 s).
    stat[0] = the number of rung orders placed (the sum over the placements of the rungs not refused). -> the number of placements, -1 when the buffers are too small."""
    n = t.shape[0]
    cap = pl_i.shape[0]
    nr = lad.shape[0]
    half = 0.5 * tick
    reach = max(leg_win, shw[shw.shape[0] - 1]) + range_win
    j0 = i0
    while j0 > 0 and t[j0 - 1] >= t[i0] - reach:
        j0 -= 1
    m = i1 - j0
    q1n = np.empty(m, np.int64)
    q1x = np.empty(m, np.int64)
    qln = np.empty(m, np.int64)
    qlx = np.empty(m, np.int64)
    qv = np.empty(m, np.int64)
    rv = np.empty(m)
    nw = shw.shape[0]
    qsn = np.empty((nw, m), np.int64)
    qsx = np.empty((nw, m), np.int64)
    hsn = np.zeros(nw, np.int64)
    tsn = np.zeros(nw, np.int64)
    hsx = np.zeros(nw, np.int64)
    tsx = np.zeros(nw, np.int64)
    rsh = np.zeros(nw)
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
    stat[0] = 0.0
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
        for k in range(nw):
            while tsn[k] > hsn[k] and p[qsn[k, tsn[k] - 1]] >= pj:
                tsn[k] -= 1
            qsn[k, tsn[k]] = j
            tsn[k] += 1
            while tsx[k] > hsx[k] and p[qsx[k, tsx[k] - 1]] <= pj:
                tsx[k] -= 1
            qsx[k, tsx[k]] = j
            tsx[k] += 1
            cut = tj - shw[k]
            while t[qsn[k, hsn[k]]] <= cut:
                hsn[k] += 1
            while t[qsx[k, hsx[k]]] <= cut:
                hsx[k] += 1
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
        for k in range(nw):
            rsh[k] = p[qsx[k, hsx[k]]] - p[qsn[k, hsn[k]]]
        if sh_pair >= 0:
            a = rsh[sh_pair]
            b = rsh[sh_pair + 3]
            if not (b > 0.0 and a / b >= sh_th):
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
            dd = sd * (cj - L)
            if dfloor > 0.0 and dd < dfloor * sgj:
                ok = False
            if fpct > 0.0 and dd < fpct * cj:
                ok = False
            if dmaxv > 0.0 and dd > dmaxv * vv:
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
        for q in range(3):
            a = rsh[q]
            b = rsh[q + 3]
            pl_sh[npl, q] = a / b if b > 0.0 else np.nan
        npl += 1
        stat[0] += placed
        nxt = tj + hold
    return npl


@numba.njit(cache=True)
def machines_r2(t, p, c, tau, i0, i1, npl, pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit, pl_sh, hold, nr, tick, lat, timeout, vid, lg_t, lg_p, lg_n, out, nout, nrej):
    """`wick_r1_kernel.machines_r1` with the three shares of the placement written to the fill row (columns 20 .. 22)."""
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
            out[nout, 20] = pl_sh[kp, 0]
            out[nout, 21] = pl_sh[kp, 1]
            out[nout, 22] = pl_sh[kp, 2]
        if op_n[sdi] < KMAX and nout < cap:
            op_to[sdi, op_n[sdi]] = t[kx]
            op_pin[sdi, op_n[sdi]] = entry_p
            op_n[sdi] += 1
        nout += 1
        has[best] = False
    return nout
