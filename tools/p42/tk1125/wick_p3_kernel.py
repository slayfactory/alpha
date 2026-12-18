#!/usr/bin/env python3
"""TK-1125 P3 kernel: the mark-to-market column of the grid engine (every open position marked at each 1-s close).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md` §6 P3.

Definitions (one place):
  1-s close   the close of second s is the last print with t < ms0 + (s + 1) x 1000 ms (the rule of `coin_fit.grid_filter`: a print on the boundary belongs to the next second); s counts from ms0 = 2026-10-14 00:00 UTC.
  mark        a position that is open at the close of second s (entered in a second <= s, exited in a second > s) is worth  side x (close - entry) / entry x 500 $ - maker fee of the entry (1.4 bps x 500 $);
              the exit fee is not taken (it is paid when the position is closed); from the close of the second of its exit the position is worth its realised net $ (`net` of the engine row).
  MTM equity  of a coin at the close of second s = sum of the realised net $ of the fills that exited in a second <= s + the marks of the fills open at s. Start 0. The drawdown is the largest fall from its running maximum.
The fills, their exits, the one price per order, the cap across windows, no re-entry, the fees and 4 ms are the engine's (`wick_r2_kernel.gen_candidates_r2`); this module only READS the rows it returned."""
import numba
import numpy as np

MK_BPS = 1.4                                                  # maker fee of the entry, bps (coin_fit.MK)
POS = 500.0                                                   # $ a position


@numba.njit(cache=True)
def window_closes(t, p, ms0):
    """1-s closes of the tape slice -> (sa, cl): sa = the absolute second (from ms0) of the first print, cl[k] = the close of second sa + k."""
    n = t.shape[0]
    sa = int(np.floor((t[0] - ms0) / 1000.0))
    sb = int(np.floor((t[n - 1] - ms0) / 1000.0))
    m = sb - sa + 1
    cl = np.empty(m)
    j = 0
    last = p[0]
    for k in range(m):
        u = ms0 + (sa + k + 1) * 1000.0
        while j < n and t[j] < u:
            last = p[j]
            j += 1
        cl[k] = last
    return sa, cl


@numba.njit(cache=True)
def mtm_add(t, p, ms0, off, ie, kx, sd, pin, net_bps, acc_u, acc_s, fmin):
    """Add the fills of one window to the coin's series. acc_u[s + off] += the marks of the open fills at the close of second s; acc_s[s_out + off] += the realised net $ at the close of the exit second.
    fmin[f] = the lowest mark of fill f in bps of its entry price (net of the entry fee); nan when the fill is never open at a 1-s close. Returns the number of marks added."""
    sa, cl = window_closes(t, p, ms0)
    nf = ie.shape[0]
    nmark = 0
    fee = MK_BPS * 1e-4 * POS
    for f in range(nf):
        s_in = int(np.floor((t[ie[f]] - ms0) / 1000.0))
        s_out = int(np.floor((t[kx[f]] - ms0) / 1000.0))
        lo = np.inf
        for s in range(s_in, s_out):
            r = sd[f] * (cl[s - sa] - pin[f]) / pin[f]
            acc_u[s + off] += r * POS - fee
            if r < lo:
                lo = r
            nmark += 1
        fmin[f] = lo * 1e4 - MK_BPS if lo < np.inf else np.nan
        acc_s[s_out + off] += net_bps[f] * 1e-4 * POS
    return nmark


@numba.njit(cache=True)
def mtm_add_sized(t, p, ms0, off, ie, kx, sd, pin, net_bps, size, acc_u, acc_s):
    """`mtm_add` with a size per fill (G4, the fill models: a fill of `size` $ instead of POS; a fill of size <= 0 is not held and adds nothing). Every term is linear in the size (mark, entry fee, realised net), so size = POS gives `mtm_add`'s series bit for bit.
    Returns the number of marks added."""
    sa, cl = window_closes(t, p, ms0)
    nf = ie.shape[0]
    nmark = 0
    for f in range(nf):
        z = size[f]
        if z <= 0.0:
            continue
        s_in = int(np.floor((t[ie[f]] - ms0) / 1000.0))
        s_out = int(np.floor((t[kx[f]] - ms0) / 1000.0))
        fee = MK_BPS * 1e-4 * z
        for s in range(s_in, s_out):
            r = sd[f] * (cl[s - sa] - pin[f]) / pin[f]
            acc_u[s + off] += r * z - fee
            nmark += 1
        acc_s[s_out + off] += net_bps[f] * 1e-4 * z
    return nmark


@numba.njit(cache=True)
def drawdown(eq):
    """The largest fall from the running maximum of eq (start 0) -> (dd, index of the peak, index of the trough); index -1 = the start."""
    peak = 0.0
    ipk = -1
    best = 0.0
    bp = -1
    bt = -1
    for i in range(eq.shape[0]):
        v = eq[i]
        if v > peak:
            peak = v
            ipk = i
        d = peak - v
        if d > best:
            best = d
            bp = ipk
            bt = i
    return best, bp, bt
