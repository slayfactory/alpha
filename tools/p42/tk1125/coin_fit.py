#!/usr/bin/env python3
"""TK-1125 per-coin walk-forward fit on the catalogued wick bursts (owner words in `kb/task/TK-1125.md`, section «Per-coin fit»).

Seen data only (the days of the tick store 2025-12-12 .. 2026-11-13; a day after 13.11.2026 is never read), a DESCRIPTION, NOT a registered trial, no engine. Everything below is OURS and was written BEFORE any money was seen.

Object: the bursts of `setups.py` (events of one coin and side within 10 min), for a coin with >= 5 EARLIER bursts known at the decision. A burst k is known at the decision D_k = (first event of burst k) - 60 min
if its last event + 20 min <= D_k. The coin's grid rests on BOTH sides from D_k to (last event of burst k) + 10 min (a window chosen by the outcome = the upper bound; the same clock hours on days without an event are the controls).

Per coin, fitted on data before D_k only:
  centre   = a local-level Kalman filter on the last price at 1-s steps (gain 0.05 a second, the innovation clipped at 4 sigma: a wick does not drag it), sigma = 1.4826 x the median |innovation| over the last 1800 s (floor 2 bps);
             the level decided at the second boundary u is active from u + 4 ms (latency), from prints before u only.
  ladder   = 5 rungs a side at the 15 / 30 / 50 / 70 / 85 % quantiles of the DEPTH (centre - extreme, in sigma at the instant before the extreme) of the coin's earlier bursts (needs >= 2); rung level = centre -/+ depth x sigma, on the tick.
  class    = A: the price is back >= 80 % of the way from the extreme to the pre-wick centre within 1 s (the instant-return pin);
             B («в отсечку», a break of the structure): not A, the median price 30 - 60 s after the extreme is < 50 % back, the median 240 - 300 s after is < 50 % back, the two within 25 % of the depth of each other,
             and the 10 - 90 % range of the price 60 - 300 s after is < 50 % of the depth (a new range at the new level); C: the rest (slow V, a late return).
  variants (the fit chooses among them by the money of the coin's last 8 earlier burst windows, >= 3 needed, stand aside when the best sum is <= 0):
     v0 resting, exit at the pre-wick centre (f = 1); v1 resting, exit half way (f = 0.5); v2 virtual limit, exit f = 1; v3 virtual, f = 0.5.
     resting = a limit at the rung level, placed in a second only if the last price known at the decision is >= 1 tick on the far side of the level (else it would be marketable = a taker: no order that second);
               filled by the first print STRICTLY through it by >= 1 tick (no queue: a print at the level is not a fill), entry price = the level, maker 1.4 bps;
     virtual = the rung is touched by a print at or through the level; the real order goes out only when the price has retraced >= 25 % of the way from the lowest print since the touch to the centre, arrives 4 ms later,
       a taker buy at the first print at or after that instant (3.5 bps), skipped when the target is already passed.
     exit = a limit at level + f x (centre at the decision - level), armed 4 ms after the entry, filled by a print strictly through it (maker 1.4); a taker exit (3.5) when the last print known at the arming instant is already through it
       and at the first print later than 600 s after the entry (time-out); no stop; one position per rung, a rung re-arms after its position closed; 500 $ a position.
     v4 = the SHARED contrast: resting, f = 1, the ladder from the quantiles of ALL coins' earlier bursts (the same machinery, one ladder for everybody); v5 = a diagnostic: resting f = 1 with a print AT the level counted as a fill (the queue-free upper bound).
  class rule (second fit): the class of the coin's earlier bursts by majority; A -> v0, C -> v3, B -> stand aside.
  windows of one coin that overlap count each entry once (entries of a window start at the end of the coin's previous window; a position of the previous window can still be open, so a rung can hold two);
  controls: for each traded burst one window of the same length at the same clock time on another day of the same coin (|shift| 1 - 40 days), no event of the coin from 30 min before to 10 min after it, the same fit.
Money in $ of 500 $ positions (fees included), measured on the tape of srv; labelled измерено.

  stages: bursts <events.npz> <out>      the attributes of every burst (depth in sigma, class, tape at +60 s ...), one decode a burst
          run <attrs.npz> <out> <shard> <n>   the windows of the coins of one shard (every n-th coin): 6 variants a window + controls
          agg <attrs.npz> <out dir> <report.md>   the selection, the per-coin table, the class tables
  srv: PYTHONPATH=/data/tk1125/code-fit nice -n 19 /data/tk592/venv/bin/python coin_fit.py run ...
"""
import datetime as dt
import multiprocessing as mp
import os
import sys
import time

import numba
import numpy as np

ROOT = "/data/p42-tk599/tick-store"
EPOCH = dt.date(1970, 1, 1)
DAY_MS = 86_400_000
FIRST_DATE, LAST_DATE = "2025-12-12", "2026-11-13"       # seen data; the day after is never read
DAY0 = (dt.date.fromisoformat(FIRST_DATE) - EPOCH).days
DAY1 = (dt.date.fromisoformat(LAST_DATE) - EPOCH).days
assert DAY1 < (dt.date(2026, 11, 14) - EPOCH).days

LAT = 4                      # ms
TIMEOUT = 600_000            # ms after the entry
MK, TK = 1.4, 3.5            # Bybit VIP 3 maker / taker bps a leg (В-269)
POS = 500.0                  # $ a position
STEP = 1000                  # ms, the decision grid
KG, CL, NW, SMIN = 0.05, 4.0, 1800, 300
WARM = 7_200_000             # ms of tape before the window start (the filter warm-up)
PRE = 3_600_000              # window start before the first event of the burst
POST = 600_000               # window end after the last event of the burst
KNOWN = 1_200_000            # a burst is known at D when its last event + 20 min <= D
QS = np.array([0.15, 0.30, 0.50, 0.70, 0.85])
TURN = 0.25
NVAR = 6
VNAMES = ("resting f1", "resting f.5", "virtual f1", "virtual f.5", "shared ladder", "resting f1 touch-fill")
MEVAL, MINEVAL, MINKNOWN = 8, 3, 5
CAP = 400_000                # rows of the trade buffer of one window
A_BACK, A_MS = 0.8, 1000
SEED = 1125


# ------------------------------------------------------------------ kernels
@numba.njit(cache=True)
def grid_filter(t, p, w0, ns):
    """y[s] = the last print before u_s = w0 + 1000 s; c[s] = the Kalman centre after y[s]; sg[s] = sigma known at u_s (NaN before 300 s). Causal: the level decided at u_s uses prints < u_s only."""
    n = t.shape[0]
    y = np.empty(ns + 1)
    c = np.empty(ns + 1)
    sg = np.full(ns + 1, np.nan)
    inn = np.zeros(ns + 1)
    j = 0
    last = p[0]
    for s in range(ns + 1):
        u = w0 + s * STEP
        while j < n and t[j] < u:
            last = p[j]
            j += 1
        y[s] = last
    c[0] = y[0]
    sig = np.nan
    for s in range(1, ns + 1):
        e = y[s] - c[s - 1]
        inn[s] = abs(e)
        if s >= SMIN:
            if s % 10 == 0 or sig != sig:
                lo = max(1, s - NW + 1)
                sig = 1.4826 * np.median(inn[lo:s + 1])
            fl = 2e-4 * c[s - 1]
            sg[s] = sig if sig > fl else fl
            lim = CL * sg[s]
            if e > lim:
                e = lim
            elif e < -lim:
                e = -lim
        c[s] = c[s - 1] + KG * e
    return y, c, sg


@numba.njit(cache=True)
def exit_trade(t, p, n, ie, entry_p, tgt, sd, fee_in, tick):
    """The exit of a position entered at print ie: (index of the exit print, exit price, how, net bps). how 0 maker at the target, 1 taker at the arming instant, 2 time-out taker, 3 end of tape taker."""
    half = 0.5 * tick
    te = t[ie]
    ta = te + LAT
    j = ie
    while j < n and t[j] < ta:
        j += 1
    if j >= n:
        kx = n - 1
        xp = p[n - 1]
        how = 3
        fee = TK
    elif sd * (p[j - 1] - tgt) > half:
        kx = j
        xp = p[j]
        how = 1
        fee = TK
    else:
        kx = -1
        xp = 0.0
        how = 0
        fee = MK
        k = j
        while k < n:
            if sd * (p[k] - tgt) > half:
                kx = k
                xp = tgt
                how = 0
                fee = MK
                break
            if t[k] - te > TIMEOUT:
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
    return kx, xp, how, net


@numba.njit(cache=True)
def machines(t, p, i0, i1, w0, gy, gc, gs, ladder, tick, mode, f, touch_fill, vid, out, nout):
    """Both sides x every rung of one variant over the prints i0 .. i1-1 (entries); exits may run on to the end of the arrays. Rows of out: vid, sd, rung, t_in, p_in, t_out, p_out, how, net bps, level, centre."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    for sdi in range(2):
        sd = 1.0 if sdi == 0 else -1.0
        for r in range(ladder.shape[0]):
            d = ladder[r]
            i = i0
            touched = False
            tt = 0
            ext = 0.0
            c0 = 0.0
            L0 = 0.0
            while i < i1:
                s = (t[i] - LAT - w0) // STEP
                if s < 0 or s >= ns:
                    i += 1
                    continue
                ss = gs[s]
                if ss != ss:
                    i += 1
                    continue
                cc = gc[s]
                raw = cc - sd * d * ss
                if sd > 0:
                    L = np.floor(raw / tick + 1e-9) * tick
                else:
                    L = np.ceil(raw / tick - 1e-9) * tick
                if not touched and sd * (gy[s] - L) <= half:       # no order this second: the last price known at the decision is already at or through the level (a marketable limit would be a taker at the market)
                    i += 1
                    continue
                if mode == 0:
                    diff = sd * (L - p[i])
                    if diff > half or (touch_fill == 1 and diff > -half):
                        tgt = L + f * (cc - L)
                        if sd > 0:
                            tgt = np.ceil(tgt / tick - 1e-9) * tick
                        else:
                            tgt = np.floor(tgt / tick + 1e-9) * tick
                        kx, xp, how, net = exit_trade(t, p, n, i, L, tgt, sd, MK, tick)
                        if nout < out.shape[0]:
                            out[nout, 0] = vid
                            out[nout, 1] = sd
                            out[nout, 2] = r
                            out[nout, 3] = t[i]
                            out[nout, 4] = L
                            out[nout, 5] = t[kx]
                            out[nout, 6] = xp
                            out[nout, 7] = how
                            out[nout, 8] = net
                            out[nout, 9] = L
                            out[nout, 10] = cc
                        nout += 1
                        i = kx + 1
                        continue
                    i += 1
                else:
                    if not touched:
                        if sd * (L - p[i]) > -half:
                            touched = True
                            tt = t[i]
                            ext = p[i]
                            c0 = cc
                            L0 = L
                        i += 1
                    else:
                        if sd * (ext - p[i]) > 0:
                            ext = p[i]
                        full = sd * (c0 - ext)
                        if full > 0 and sd * (p[i] - ext) >= TURN * full:
                            ta = t[i] + LAT
                            j = i + 1
                            while j < n and t[j] < ta:
                                j += 1
                            touched = False
                            if j < n:
                                tgt = L0 + f * (c0 - L0)
                                if sd > 0:
                                    tgt = np.ceil(tgt / tick - 1e-9) * tick
                                else:
                                    tgt = np.floor(tgt / tick + 1e-9) * tick
                                if sd * (tgt - p[j]) > half:
                                    kx, xp, how, net = exit_trade(t, p, n, j, p[j], tgt, sd, TK, tick)
                                    if nout < out.shape[0]:
                                        out[nout, 0] = vid
                                        out[nout, 1] = sd
                                        out[nout, 2] = r
                                        out[nout, 3] = t[j]
                                        out[nout, 4] = p[j]
                                        out[nout, 5] = t[kx]
                                        out[nout, 6] = xp
                                        out[nout, 7] = how
                                        out[nout, 8] = net
                                        out[nout, 9] = L0
                                        out[nout, 10] = c0
                                    nout += 1
                                    i = kx + 1
                                    continue
                        elif t[i] - tt > TIMEOUT:
                            touched = False
                        i += 1
    return nout


# ------------------------------------------------------------------ the tape of one coin
class CoinTape:
    """Day files of one coin, decoded once; slice(a, b) = the prints of [a, b) ms over every day it touches (days after the seen window are never read)."""

    def __init__(self, sym):
        self.sym = sym
        self.days = {}

    def day(self, d):
        if d > DAY1 or d < DAY0:
            return None
        if d not in self.days:
            from ev_tape import read_day_file
            date = (EPOCH + dt.timedelta(days=d)).isoformat()
            path = f"{ROOT}/{self.sym}/{self.sym}-{date}.tk"
            r = read_day_file(path, d) if os.path.exists(path) else None
            self.days[d] = r
            for old in [x for x in self.days if x < d - 3]:
                del self.days[old]
        return self.days[d]

    def slice(self, a, b, need_a=None):
        """-> (t, pe8, complete): complete = every day from need_a (default a) to b-1 exists and is readable (a day after the seen window counts as not complete)."""
        need_a = a if need_a is None else need_a
        ts, ps = [], []
        ok = True
        for d in range(int(a // DAY_MS), int((b - 1) // DAY_MS) + 1):
            r = self.day(d)
            if r is None:
                if d * DAY_MS + DAY_MS > need_a:
                    ok = False
                continue
            t, pe8 = r[0], r[1]
            i, j = np.searchsorted(t, [a, b], side="left")
            ts.append(t[i:j])
            ps.append(pe8[i:j])
        if not ts:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), False
        return np.concatenate(ts), np.concatenate(ps), ok


def tick_of(pe8):
    u = np.unique(pe8[:200_000])
    if len(u) < 2:
        return 1e-8
    g = int(np.gcd.reduce(np.diff(u)))
    return max(g, 1) / 1e8


# ------------------------------------------------------------------ stage 1: the attributes of every burst
ACOLS = ("coin", "side", "t_first", "t_last", "t_ext", "p_ext", "n_events", "centre", "sigma", "depth_pct", "depth_sig", "t_half", "r1s", "r60", "r300", "rng", "cls", "cont300", "cont600", "tape_ok", "recon")
AI = {k: i for i, k in enumerate(ACOLS)}
CLS_A, CLS_B, CLS_C = 0, 1, 2


def classify(t, p, ix, sd, pe, D, Te):
    """The class of a wick from the prints after its extreme print ix: (cls, t_half s, r within 1 s, r60, r300, rng, price at +60, +300, +600 s)."""
    n = len(t)

    def price_at(tau):
        k = np.searchsorted(t, tau, side="right") - 1
        return p[k] if k >= 0 else np.nan

    post = slice(ix + 1, n)
    tp, pp = t[post], p[post]
    r = sd * (pp - pe) / D
    m1 = tp <= Te + A_MS
    r1s = float(r[m1].max()) if m1.any() else 0.0
    hh = np.nonzero(r >= 0.5)[0]
    thalf = (tp[hh[0]] - Te) / 1000.0 if len(hh) else np.nan
    sec = lambda a, b: np.array([price_at(Te + s * 1000) for s in range(a, b + 1)])
    s60 = sd * (np.median(sec(31, 60)) - pe) / D
    s300 = sd * (np.median(sec(241, 300)) - pe) / D
    rr = sd * (sec(61, 300) - pe) / D
    rng = float(np.quantile(rr, 0.9) - np.quantile(rr, 0.1))
    if r1s >= A_BACK:
        cls = CLS_A
    elif s60 < 0.5 and s300 < 0.5 and abs(s300 - s60) <= 0.25 and rng < 0.5:
        cls = CLS_B
    else:
        cls = CLS_C
    return cls, thalf, r1s, float(s60), float(s300), rng, price_at(Te + 60_000), price_at(Te + 300_000), price_at(Te + 600_000)


def burst_attrs(job):
    sym, rows = job                                  # rows: list of (coin_id, side, t_first, t_last, t_ext, p_ext, n_events)
    tape = CoinTape(sym)
    out = np.full((len(rows), len(ACOLS)), np.nan)
    for k, (coin, side, tf, tl, Te, pe, ne) in enumerate(rows):
        o = out[k]
        o[AI["coin"]], o[AI["side"]], o[AI["t_first"]], o[AI["t_last"]], o[AI["t_ext"]], o[AI["p_ext"]], o[AI["n_events"]] = coin, side, tf, tl, Te, pe, ne
        a, b = Te - WARM, Te + 601_000
        t, pe8, ok = tape.slice(a, b, need_a=Te - 1000)
        if len(t) < 100 or not ok:
            o[AI["tape_ok"]] = 0
            continue
        o[AI["tape_ok"]] = 1
        p = pe8.astype(np.float64) / 1e8
        ix = np.nonzero((t == int(Te)) & (np.abs(p - pe) <= 1e-7 * pe))[0]
        o[AI["recon"]] = float(len(ix) > 0)
        if not len(ix):
            continue
        ix = int(ix[0])
        w0 = (int(a) // STEP) * STEP
        ns = (int(Te) + 601_000 - w0) // STEP
        y, c, sg = grid_filter(t, p, w0, ns)
        u = (int(Te) - LAT - w0) // STEP
        c0, s0 = c[u], sg[u]
        o[AI["centre"]], o[AI["sigma"]] = c0, s0
        sd = float(side)
        D = sd * (c0 - pe)
        if not (D > 0 and s0 == s0):
            continue
        o[AI["depth_pct"]] = D / c0 * 100
        o[AI["depth_sig"]] = D / s0
        cls, thalf, r1s, r60, r300, rng, p60, p300, p600 = classify(t, p, ix, sd, pe, D, Te)
        o[AI["cls"]], o[AI["t_half"]], o[AI["r1s"]], o[AI["r60"]], o[AI["r300"]], o[AI["rng"]] = cls, thalf, r1s, r60, r300, rng
        o[AI["cont300"]] = -sd * (p300 - p60) / p60 * 1e4        # the continuation (the break's side) from +60 s to +300 s, bps before fees
        o[AI["cont600"]] = -sd * (p600 - p60) / p60 * 1e4
    return out


def stage_bursts(ev_path, outd):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import setups
    df = setups.load_events(ev_path)
    df = df[df["tx_ms"].notna()].copy()
    assert df["tx_ms"].max() < (DAY1 + 1) * DAY_MS
    syms = np.array(sorted(df["sym"].unique()))
    jobs = []
    for sym, g in df.groupby("sym"):
        rows = []
        for _, h in g.groupby("burst"):
            side = int(h["side"].iloc[0])
            ix = h["px"].idxmin() if side == 1 else h["px"].idxmax()
            rows.append((int(np.searchsorted(syms, sym)), side, float(h["tx_ms"].min()), float(h["tx_ms"].max()), float(h.loc[ix, "tx_ms"]), float(h.loc[ix, "px"]), len(h)))
        rows.sort(key=lambda r: r[2])
        jobs.append((sym, rows))
    jobs.sort(key=lambda j: -len(j[1]))
    lim = int(os.environ.get("SMOKE", "0"))
    if lim:
        jobs = jobs[:lim]
    t0 = time.time()
    res = []
    with mp.Pool(8) as pool:
        for k, r in enumerate(pool.imap_unordered(burst_attrs, jobs, chunksize=2)):
            res.append(r)
            if k % 40 == 0:
                print(f"{k} / {len(jobs)} coins, {time.time() - t0:.0f} s", flush=True)
    M = np.concatenate(res)
    M = M[np.lexsort((M[:, AI["t_first"]], M[:, AI["coin"]]))]
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/attrs.npz", M=M, cols=np.array(ACOLS), syms=syms)
    print(f"bursts {len(M)}, tape ok {int(np.nansum(M[:, AI['tape_ok']]))}, reconciled {int(np.nansum(M[:, AI['recon']]))}, with a class {int(np.isfinite(M[:, AI['cls']]).sum())}, wall {time.time() - t0:.0f} s", flush=True)


# ------------------------------------------------------------------ stage 2: the windows
def known_mask(t_last, D):
    return t_last + KNOWN <= D


def ladder_of(depths):
    depths = depths[np.isfinite(depths) & (depths > 0)]
    if len(depths) < 2:
        return None
    return np.quantile(depths, QS)


def sim_window(tape, D, wend, ladder, shared, entry_from):
    """The 6 variants over one window [D, wend]: entries only from `entry_from` (the end of the coin's previous window: no trade is counted twice) -> (rows (m, 11) float, tick, status). status 'ok' | 'gap' | 'short'."""
    a, b = D - WARM, wend + TIMEOUT + 60_000
    if entry_from >= wend:
        return np.zeros((0, 11)), 0.0, "ok"
    t, pe8, ok = tape.slice(a, b, need_a=D)
    if not ok:
        return None, 0.0, "gap"
    if len(t) < 1000:
        return None, 0.0, "short"
    p = pe8.astype(np.float64) / 1e8
    i0 = int(np.searchsorted(t, max(D, entry_from), side="left"))
    i1 = int(np.searchsorted(t, wend, side="right"))
    tick = tick_of(pe8[int(np.searchsorted(t, D, side="left")):])                               # the tick of the window and after, not of the warm-up (an exchange tick change)
    w0 = (int(a) // STEP) * STEP
    ns = (int(wend) - w0) // STEP + 1
    y, c, sg = grid_filter(t, p, w0, ns)
    out = np.zeros((CAP, 11))
    nout = 0
    specs = ((0, 1.0, 0, 0, ladder), (0, 0.5, 0, 1, ladder), (1, 1.0, 0, 2, ladder), (1, 0.5, 0, 3, ladder), (0, 1.0, 0, 4, shared), (0, 1.0, 1, 5, ladder))
    for mode, f, tf, vid, ld in specs:
        if ld is None:
            continue
        nout = machines(t, p, i0, i1, w0, y, c, sg, np.ascontiguousarray(ld, dtype=np.float64), tick, mode, f, tf, vid, out, nout)
    if nout > CAP:
        return None, tick, "overflow"
    return out[:nout].copy(), tick, "ok"


WCOLS = ("coin", "kind", "k", "D", "wend", "t_first", "t_last", "n_known", "status", "tick", "burst_side", "shift_days", "entry_from")


def coin_windows(job):
    """One coin: the windows of all its bursts (kind 0) and one control a burst (kind 1). -> (window rows, trade rows)."""
    sym, coin, A, pooled = job              # A: the coin's rows of the attrs (sorted by t_first); pooled: (t_last, depth_sig) of every burst of every coin
    tape = CoinTape(sym)
    tl_all, ds_all = pooled
    wins, trades = [], []
    n = len(A)
    t_first, t_last, depth = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["depth_sig"]]
    rng = np.random.default_rng(SEED + 7919 * coin)

    def do(kind, k, D, wend, shift, bs, ef):
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None:
            wins.append((coin, kind, k, D, wend, t_first[k], t_last[k], nk, -1, 0.0, bs, shift, ef))
            return
        sm = ds_all[known_mask(tl_all, D)]
        shared = ladder_of(sm)
        rows, tick, st = sim_window(tape, D, wend, ladder, shared, max(D, ef))
        code = {"ok": 0, "gap": 1, "short": 2, "overflow": 3}[st]
        wins.append((coin, kind, k, D, wend, t_first[k], t_last[k], nk, code, tick, bs, shift, max(D, ef)))
        if rows is not None and len(rows):
            wk = np.column_stack([np.full(len(rows), len(wins) - 1), rows])
            trades.append(wk)

    prev_end = -1e30
    for k in range(n):
        D = t_first[k] - PRE
        wend = t_last[k] + POST
        do(0, k, D, wend, 0, A[k, AI["side"]], prev_end)
        if int(known_mask(t_last, D).sum()) >= 2:
            prev_end = max(prev_end, wend)                     # the next window's entries start where this one ended
    ctl_iv = []
    for k in range(n):
        D = t_first[k] - PRE
        wend = t_last[k] + POST
        if int(known_mask(t_last, D).sum()) < MINKNOWN:
            continue
        for _ in range(30):
            sh = int(rng.integers(1, 41)) * (1 if rng.random() < 0.5 else -1)
            D2 = D + sh * DAY_MS
            e2 = wend + sh * DAY_MS
            if D2 - WARM < DAY0 * DAY_MS or e2 + TIMEOUT + 60_000 >= (DAY1 + 1) * DAY_MS:
                continue
            if ((t_first - 30 * 60_000 <= e2) & (t_last + POST >= D2 - 30 * 60_000)).any():       # an event of the coin in or next to the window
                continue
            if int(known_mask(t_last, D2).sum()) < MINKNOWN:
                continue
            ef2 = max([b_ for a_, b_ in ctl_iv if a_ < e2 and b_ > D2] + [D2])
            do(1, k, D2, e2, sh, A[k, AI["side"]], ef2)
            ctl_iv.append((D2, e2))
            break
    W = np.array(wins, dtype=np.float64).reshape(-1, len(WCOLS))
    T = np.concatenate(trades) if trades else np.zeros((0, 12))
    return W, T


def stage_run(attrs_path, outd, shard, nsh):
    z = np.load(attrs_path, allow_pickle=True)
    M, syms = z["M"], z["syms"]
    ok = np.isfinite(M[:, AI["depth_sig"]])
    pooled = (M[ok, AI["t_last"]], M[ok, AI["depth_sig"]])
    coins = np.unique(M[:, AI["coin"]]).astype(int)
    cnt = {c: int((M[:, AI["coin"]] == c).sum()) for c in coins}
    coins = [c for c in coins if cnt[c] >= MINKNOWN + 1]
    coins.sort(key=lambda c: -cnt[c])
    mine = coins[shard::nsh]
    lim = int(os.environ.get("SMOKE", "0"))
    if lim:
        mine = mine[:lim]
    os.makedirs(outd, exist_ok=True)
    t0 = time.time()
    Ws, Ts = [], []
    off = 0
    for c in mine:
        A = M[M[:, AI["coin"]] == c]
        W, T = coin_windows((str(syms[c]), c, A, pooled))
        if len(T):
            T = T.copy()
            T[:, 0] += off
        off += len(W)
        Ws.append(W)
        Ts.append(T)
        print(f"shard {shard}: coin {syms[c]} bursts {len(A)} windows {len(W)} trades {len(T)}  {time.time() - t0:.0f} s", flush=True)
    W = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    T = np.concatenate(Ts) if Ts else np.zeros((0, 12))
    np.savez_compressed(f"{outd}/shard{shard}.npz", W=W, T=T, wcols=np.array(WCOLS))
    print(f"shard {shard} done: coins {len(mine)}, windows {len(W)}, trades {len(T)}, wall {time.time() - t0:.0f} s", flush=True)


def _run_shard(args):
    attrs, outd, sh, n = args
    stage_run(attrs, outd, sh, n)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "bursts":
        stage_bursts(sys.argv[2], sys.argv[3])
    elif cmd == "run":
        attrs, outd = sys.argv[2], sys.argv[3]
        if len(sys.argv) >= 6:
            stage_run(attrs, outd, int(sys.argv[4]), int(sys.argv[5]))
        else:
            n = 8
            with mp.Pool(n) as pool:
                pool.map(_run_shard, [(attrs, outd, s, n) for s in range(n)])
    elif cmd == "agg":
        import coin_fit_agg
        coin_fit_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
