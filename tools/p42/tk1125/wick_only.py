#!/usr/bin/env python3
"""TK-1125 the wick-only ladder: rungs only at wick depths, armed only while the coin moves, every rule LIVE (owner words in `kb/task/TK-1125.md`, section «Wick-only ladder»).

Owner: «я сколько раз сказал не приводить средние числа и что мы в рамкых одной монеты смотрим стратегию?» · «надо хотя бы последний или предпоследний месяц» · «ну или 2 месяца» · idea: «... будут разбросаны лимитки лимитки следуют за ценой. задержка 4 мс ...
это не должно быть переносимым это должно быть именно подгонкой потому что скорее всего это алгоритмические высеры одноразовые важно адаптироваться к ним в моменте на монете свои рисунки» ·
and the correction of 17.12: «рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем» -> the coin's earlier bursts only SELECT the coin (the chance of a new burst);
the settings below adapt IN THE MOMENT to the current burst: the live Kalman centre and the live MAD sigma of `coin_fit.grid_filter`, rung depths and the "moving" threshold in LIVE sigma, a small fixed grid, the same for every coin; nothing is chosen
from the coin's earlier bursts or from money. ONE row keeps the earlier-bursts idea as a reference (the ladder from the coin's earlier wick depths 50 / 70 / 85 % and k = the coin's own p50 of the 1-s range of its earlier wicks).

Seen data only (the days of the tick store 2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial, no engine. Written BEFORE any wick-only money was seen (only the pooled depth / range quantiles of stage `stats` were seen, no fill).
Same machinery as the levers base (`levers.py`, kernel `machines2` unchanged): selector top 20 by 3-h NATR, 24-h volume >= 1 M$, armed 24 h after a catalogue wick; the FROZEN variant of every armed window (v0 .. v3 as the base chose it from the
coin's earlier burst windows); 500 $ a position, maker 1.4 / taker 3.5 bps, latency 4 ms; entries from the window start. Only the windows the base traded (variant 0 .. 3) are run (a window the base stood aside is not run).

Settings (every one a kernel setting on the frozen variant):
  base          : all five known rungs, always armed, the 600-s exit (the reconcile against the stored 8 533 fills)
  reference     : rungs at the coin's earlier wick-depth quantiles 50 / 70 / 85 % (known bursts, `ladder_of`), armed while the 1-s range >= k x the live sigma with k = p50 of the 1-s range / sigma at the extreme of the coin's earlier
                  bursts (known at the window start), the 600-s exit - the ONE row that uses the coin's earlier bursts for the setting
  control       : the live ladders (below), always armed, three exits
  live          : the live ladders A (3 rungs) and B (the 2 deeper), the moving gate (range of the last 1 s or 10 s of prints >= k x the live sigma, the prints BEFORE the second), three exits: the 600-s exit of the variant, the target AT the live
                  centre (re-pegged every second), the target at 75 % of the way to the live centre (the card's exits_trail T100 / T75 convention)
  The live grid (rung depths in sigma, k) = the pooled quantiles over all coins of the earlier-wick depth (p50 / p70 / p85) and of the 1-s / 10-s range at the burst extreme (p50 / p75), rounded; the same numbers for every coin.
  Pooled quantiles of stage `stats` (2 980 bursts of 151 coins, no money): depth 15.26 / 26.43 / 38.52 / 54.03 / 80.06 sigma (p15 / 30 / 50 / 70 / 85); 1-s range / sigma 0.00 / 0.21 / 1.61 / 5.23 / 13.16 (p10 / 25 / 50 / 75 / 90);
  10-s range / sigma 0.96 / 2.32 / 7.70 / 20.11 / 39.67. The p25 of the 1-s range (0.21 sigma) is no gate, so the gates are p50 / p75: k1 = 1.5 / 5, k10 = 8 / 20; ladder A = 40 / 55 / 80 sigma, B = 55 / 80.
Look-ahead: nothing here is fitted on money; the reference row's ladder / k come from bursts known at the window start (the last wick 20 min old, `known_mask`); the gate of a second uses only prints before it.
Stages: stats (pooled quantiles, no money) -> frozen (windows + variant + the base fills from the stored shards) -> run (the settings on srv, tape cache) -> agg (tables per coin, last two months, null, reconcile).

v2 (owner 17.12: «короче. нужно четкое обоснование для таймаута. он не может просто так быть»): every live row exits at the LIVE Kalman centre (re-pegged every grid second, the order arrives 4 ms after the decision as a maker; never frozen at the
fill-moment centre), and the 600-s time-out is gone. Five exit rules, each with its reason written next to it (`EXITS`):
  a    no time-out: held to the live centre or to the end of the tape of the window (wend + 11 min, how 3 = a mark at that end, counted and never hidden)
  b75, b90   the coin's OWN time to reach the live centre: the Kaplan-Meier p75 / p90 of the holding time of the coin's earlier fills of the SAME setting under rule a (a fill still open at the window start is censored there, a fill
             closed by the end of the tape is censored), needs >= MINKNOWN (5) fills that reached the centre and the survival curve below 1 - q, else NO time-out (the quantile is not measured; the windows are counted)
  c1   fade, literal: the live sigma (MAD of 1 800 s) is back to its lowest value of the 1 800 s before the fill
  c2   fade, by the range: the 10-s range / sigma of the prints is back to its median of the 1 800 s before the fill (the live sigma is a median over 1 800 s and a burst of seconds hardly moves it: c1 may never fire, counted)
The grid (the live centre / sigma) is extended to the end of the tape of the window: in v1 it stopped at the window end and the live target froze there. Entry rules, rungs and gates are the v1 rows; the virtual rung's 600-s wait for its
retrace (variants v2 / v3, an ENTRY rule of the kernel, not an exit) is unchanged and is named, not replaced."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_kernel as wk
from coin_fit import AI, DAY_MS, DAY0, DAY1, KNOWN, MINKNOWN, POS, PRE, POST, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

LAT = 4.0
MAIN_SEL = lv.MAIN_SEL                                   # top 20, armed 24 h
W24_MS = 24 * 3_600_000
CAP = 400_000
TAPE_CACHE = os.environ.get("TAPE_CACHE", "/data/tk1125/levers/tape-cache")
T_END_MS = float((DAY1 + 1) * DAY_MS - 1)
POOL_Q = (0.15, 0.30, 0.50, 0.70, 0.85)                  # the quantiles the earlier-bursts ladder uses (`coin_fit.QS`)

# ---- the live grid: written after stage `stats` (pooled, no money) and BEFORE the first fill was seen; the same numbers for every coin
LIVE_LADDER_A = None                                     # sigma multiples of the 3 live rungs (pooled p50 / p70 / p85 of the depth of the earlier wicks, rounded)
LIVE_LADDER_B = None                                     # the 2 deeper ones
LIVE_K1 = None                                           # k (sigma) of the 1-s range gate: (lo, hi) = pooled p50 / p75 of the 1-s range at the burst extreme, rounded
LIVE_K10 = None                                          # the same for the 10-s range
REF_Q = 0.50                                             # the reference row: k = this quantile of the coin's own earlier 1-s range at its bursts' extremes (the live lower gate is the pooled p50)


def set_grid(a, b, k1, k10):
    global LIVE_LADDER_A, LIVE_LADDER_B, LIVE_K1, LIVE_K10, SETTINGS
    LIVE_LADDER_A, LIVE_LADDER_B, LIVE_K1, LIVE_K10 = tuple(a), tuple(b), tuple(k1), tuple(k10)
    SETTINGS = build_settings()


# ---------------------------------------------------------------------------------------------- the settings
NO_TIMEOUT = 1e15                                        # ms: "no time-out" (the order is never sent)
NB = 11                                                  # settings of one exit block: 0 reference, 1-2 controls (live ladders A, B always armed), 3-10 the live gated rows (A x 4 gates, B x 4 gates)
HEADLINE_K = 3                                           # the headline of a block = its first live row (ladder A, 1-s range >= the lower gate): the v1 headline row, fixed before the run
# (key, kind, q, the reason written before the run)
EXITS = (("a", "none", None, "no time-out: held to the live centre or to the end of the tape of the window (wend + 11 min; how 3 = a mark at that end, counted)"),
         ("b75", "km", 0.75, "the coin's own p75 time to reach the live centre: Kaplan-Meier over the coin's earlier fills of the same setting under rule a (open fills censored at the window start); < 5 reached fills or curve above 0.25 = no time-out"),
         ("b90", "km", 0.90, "the coin's own p90 time to reach the live centre: as b75 at 0.90"),
         ("c1", "sig", None, "fade, literal: the live sigma is back to its lowest value of the 1 800 s before the fill"),
         ("c2", "rng", None, "fade, by the range: the 10-s range / sigma is back to its median of the 1 800 s before the fill"))
EXIT_KEYS = tuple(e[0] for e in EXITS)


def _prm(live=1.0, new=1.0, timeout=NO_TIMEOUT):
    p = list(lv.BASE_P)
    p[lv.P_LIVE] = live
    p[lv.P_NEW] = new
    p[lv.P_TIMEOUT] = timeout
    return np.array(p, dtype=np.float64)


def sid(ex, k):
    """The setting id of the block of exit `ex` (index into EXITS), place k of the block."""
    return 1 + ex * NB + k


def build_settings():
    """The list of settings (dicts) in a fixed order: id 0 base (the reconcile only: frozen target, 600-s exit), then for each exit rule a block of NB rows. None while the live grid is not set."""
    if LIVE_LADDER_A is None:
        return []
    S = []

    def add(name, fam, lad, gate, ex, k, prm, fs):
        S.append(dict(id=len(S), name=name, fam=fam, lad=lad, gate=gate, exit=ex, k=k, kind=("base" if ex < 0 else EXITS[ex][1]), q=(None if ex < 0 else EXITS[ex][2]), prm=prm, fs=fs,
                      twin=(0 if ex < 0 else sid(0, k))))
    add("base: 5 known rungs, always armed, target frozen at the fill-moment centre, 600-s exit", "base", ("known", (0, 1, 2, 3, 4)), None, -1, 0, np.array(lv.BASE_P, dtype=np.float64), lv.FS_BASE)
    lads = (("A", LIVE_LADDER_A), ("B", LIVE_LADDER_B))
    for ex, (key, kind, q, why) in enumerate(EXITS):
        fs = (1.0, 1.0, 1.0, 1.0)
        add(f"[{key}] reference: earlier-wick rungs 50/70/85 %, 1-s gate at the coin's own earlier p50", "ref", ("known", (2, 3, 4)), ("ref", 1, REF_Q), ex, 0, _prm(), fs)
        for ln, lad in lads:
            add(f"[{key}] control: live ladder {ln} {tuple(int(x) for x in lad)} sigma, always armed", "control", ("live", lad), None, ex, len(S) - 1 - ex * NB, _prm(), fs)
        for ln, lad in lads:
            for gname, gate in ((f"1-s range >= {LIVE_K1[0]:g} sigma", ("live", 1, LIVE_K1[0])), (f"1-s range >= {LIVE_K1[1]:g} sigma", ("live", 1, LIVE_K1[1])),
                                (f"10-s range >= {LIVE_K10[0]:g} sigma", ("live", 10, LIVE_K10[0])), (f"10-s range >= {LIVE_K10[1]:g} sigma", ("live", 10, LIVE_K10[1]))):
                add(f"[{key}] live: ladder {ln} {tuple(int(x) for x in lad)} sigma, moving ({gname})", "live", ("live", lad), gate, ex, len(S) - 1 - ex * NB, _prm(), fs)
    assert len(S) == 1 + len(EXITS) * NB
    return S


SETTINGS = []


def headline_id(ex=0):
    return sid(ex, HEADLINE_K)


def block_ids(ex, fam):
    return [s["id"] for s in SETTINGS if s["exit"] == ex and s["fam"] == fam]


# ---------------------------------------------------------------------------------------------- the reasons of the exits (walk-forward, known at the window start)
def km_quantile(u, ev, q, min_events=MINKNOWN):
    """Kaplan-Meier time (the same unit as u) at which the share of positions that reached the target is q: the first event time with S(t) <= 1 - q. u > 0 the holding times, ev True = the target was reached,
    False = right-censored at u. NaN when fewer than `min_events` reached the target or the curve never falls to 1 - q (the quantile is not measured)."""
    u = np.asarray(u, dtype=np.float64)
    ev = np.asarray(ev, dtype=bool)
    if len(u) == 0 or int(ev.sum()) < min_events:
        return np.nan
    o = np.argsort(u, kind="stable")
    u, ev = u[o], ev[o]
    n = len(u)
    surv = 1.0
    i = 0
    while i < n:
        j = i
        d = 0
        while j < n and u[j] == u[i]:
            d += int(ev[j])
            j += 1
        if d:
            surv *= 1.0 - d / (n - i)
            if surv <= 1.0 - q + 1e-12:
                return float(u[i])
        i = j
    return np.nan


def own_timeout(t_in, t_out, how, D, q):
    """The coin's own time-out (ms) at the window start D from its earlier fills of one setting under rule a: holding time = min(t_out, D) - t_in; the target was reached (how 0 / 1) by D = an event; open at D or closed by the
    end of the tape (how 3) = censored. Floor 1 s (as `levers.coin_return_times`). -> (time-out ms or NaN = none, fills used, fills that reached the centre)."""
    t_in, t_out, how = np.asarray(t_in, float), np.asarray(t_out, float), np.asarray(how, float)
    m = t_in < D
    if not m.any():
        return np.nan, 0, 0
    t_in, t_out, how = t_in[m], t_out[m], how[m]
    ev = (t_out <= D) & ((how == 0) | (how == 1))
    u = np.maximum(np.minimum(t_out, D) - t_in, 1.0)
    tq = km_quantile(u, ev, q)
    return (max(tq, 1000.0) if tq == tq else np.nan), int(m.sum()), int(ev.sum())


def fade_arrays(kind, sg, r10):
    """(fstat, fref) of the fade exits, one value per grid second, known at the start of that second: c1 = the live sigma and its lowest value over the last NW + 1 seconds; c2 = the 10-s range in sigma units and its median over
    the last NW + 1 seconds (>= 300 values). NaN = unknown (no fade rule from that second)."""
    n = len(sg)
    if kind == "sig":
        stat = np.where(sg == sg, sg, np.nan)
        ref = pd.Series(stat).rolling(cf.NW + 1, min_periods=1).min().to_numpy()
    else:
        ok = (sg == sg) & (sg > 0)
        stat = np.where(ok, r10 / np.where(ok, sg, 1.0), np.nan)
        ref = pd.Series(stat).rolling(cf.NW + 1, min_periods=300).median().to_numpy()
    return np.ascontiguousarray(stat, dtype=np.float64), np.ascontiguousarray(ref, dtype=np.float64)


# ---------------------------------------------------------------------------------------------- the tape (the cache of the levers FIX pass, else the decoder)
class CachedTape:
    """The decoded prints of a coin over its window stretches (`levers.py tape_cache` of the FIX pass, srv `/data/tk1125/levers/tape-cache/<SYM>.npz`), the interface of `levers.CoinTape2.slice2`."""

    def __init__(self, path):
        z = np.load(path)
        self.a, self.b, self.off = z["a"], z["b"], z["off"]
        self.t, self.pe8, self.nv = z["t"], z["pe8"], z["nv"]
        self.miss = set(int(x) for x in z["miss"])

    def slice2(self, a, b, need_a=None):
        need_a = a if need_a is None else need_a
        k = int(np.searchsorted(self.a, a, side="right")) - 1
        if k < 0 or b > self.b[k]:
            raise KeyError(f"window [{a}, {b}) is not inside a cached stretch")
        o0, o1 = int(self.off[k]), int(self.off[k + 1])
        t = self.t[o0:o1]
        i, j = np.searchsorted(t, [a, b], side="left")
        ok = True
        any_day = False
        for d in range(int(a // DAY_MS), int((b - 1) // DAY_MS) + 1):
            if d in self.miss:
                if d * DAY_MS + DAY_MS > need_a:
                    ok = False
            else:
                any_day = True
        if not any_day:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0), False
        return t[i:j], self.pe8[o0:o1][i:j], self.nv[o0:o1][i:j], ok


class Tape:
    """The cache when it holds the coin, a slice outside the cached stretches or no cache -> the decoder of the tick store (counted)."""

    def __init__(self, sym):
        self.sym = sym
        self.cache = CachedTape(f"{TAPE_CACHE}/{sym}.npz") if TAPE_CACHE and os.path.exists(f"{TAPE_CACHE}/{sym}.npz") else None
        self.dec = None
        self.fallback = 0

    def slice2(self, a, b, need_a=None):
        if self.cache is not None:
            try:
                return self.cache.slice2(a, b, need_a)
            except KeyError:
                pass
        if self.dec is None:
            self.dec = lv.CoinTape2(self.sym)
        self.fallback += 1
        return self.dec.slice2(a, b, need_a)


# ---------------------------------------------------------------------------------------------- the moving statistic (known before the second)
def move_ranges(t, p, w0, ns1):
    """r1[s], r10[s] (ns1 values) = the range (max - min) of the prints of the last 1 s / 10 s BEFORE the second s starts (u_s = w0 + s STEP; prints with t < u_s only); 0 when there was no print."""
    _, smin, smax = lv.second_arrays(t, p, float(w0), 0.0, ns1)
    has = np.isfinite(smin)
    lo = np.where(has, smin, np.inf)
    hi = np.where(has, smax, -np.inf)
    r1 = np.zeros(ns1)
    r1[1:] = np.where(has[:-1], hi[:-1] - lo[:-1], 0.0)
    pl = np.concatenate([np.full(10, np.inf), lo])
    ph = np.concatenate([np.full(10, -np.inf), hi])
    wl = np.lib.stride_tricks.sliding_window_view(pl, 10)[:ns1]
    wh = np.lib.stride_tricks.sliding_window_view(ph, 10)[:ns1]
    mx, mn = wh.max(axis=1), wl.min(axis=1)
    r10 = np.where(mx >= mn, mx - mn, 0.0)
    return r1, r10


def gate_mask(sel, r, sg, k):
    """int8 mask: the selector's armed seconds AND (the live sigma known AND range >= k x sigma)."""
    okc = sg == sg
    ok = okc & (r >= k * np.where(okc, sg, 1.0))
    return (sel * ok).astype(np.int8)


def burst_stat(r1, r10, sg, t_ext, w0):
    """(1-s range / sigma, 10-s range / sigma) in the second of the burst extreme (the kernel's second of that print: (t - LAT - w0) // STEP), prints before it only; NaN when sigma is not known."""
    s = int((t_ext - LAT - w0) // STEP)
    if s < 0 or s >= len(sg) or not (sg[s] == sg[s]) or sg[s] <= 0:
        return np.nan, np.nan
    return float(r1[s] / sg[s]), float(r10[s] / sg[s])


def known_k(stat, kn, q):
    """The coin's own k at a window start: the quantile q of the statistic over its known bursts with a finite value (>= 2 needed, else NaN)."""
    v = stat[kn]
    v = v[np.isfinite(v)]
    return float(np.quantile(v, q)) if len(v) >= 2 else np.nan


# ---------------------------------------------------------------------------------------------- stage stats (pooled, no money)
def stats_coin(job):
    sym, coin, A = job
    tape = Tape(sym)
    n = len(A)
    t_first, t_last, t_ext = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["t_ext"]]
    out = np.full((n, 6), np.nan)                                    # coin, k, depth_sig, stat1, stat10, tape ok
    out[:, 0], out[:, 1], out[:, 2] = coin, np.arange(n), A[:, AI["depth_sig"]]
    for k in range(n):
        D = t_first[k] - PRE
        wend = t_last[k] + POST
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            out[k, 5] = 0
            continue
        p = pe8.astype(np.float64) / 1e8
        w0 = ((int(D - WARM)) // STEP) * STEP
        ns = (int(wend) - w0) // STEP + 1
        y, c, sg = grid_filter(t, p, w0, ns)
        r1, r10 = move_ranges(t, p, w0, ns + 1)
        out[k, 3], out[k, 4] = burst_stat(r1, r10, sg, t_ext[k], w0)
        out[k, 5] = 1
    return sym, out, tape.fallback


def stage_stats(attrs_path, events_path, watch_path, outd, nproc=8):
    os.makedirs(outd, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    coins = [c for c in np.unique(M[:, AI["coin"]]).astype(int) if int((M[:, AI["coin"]] == c).sum()) >= MINKNOWN + 1]
    jobs = [(str(asyms[c]), c, M[M[:, AI["coin"]] == c]) for c in coins]
    jobs.sort(key=lambda j: -len(j[2]))
    t0 = time.time()
    res, fb = [], 0
    with mp.Pool(nproc) as pool:
        for sym, o, f in pool.imap_unordered(stats_coin, jobs, chunksize=1):
            res.append(o)
            fb += f
    S = np.concatenate(res)
    np.savez_compressed(f"{outd}/bstats.npz", S=S, cols=np.array(["coin", "k", "depth_sig", "stat1", "stat10", "tape_ok"]))
    d = S[np.isfinite(S[:, 2]) & (S[:, 2] > 0), 2]
    s1 = S[np.isfinite(S[:, 3]), 3]
    s10 = S[np.isfinite(S[:, 4]), 4]
    print(f"bursts {len(S)} of {len(coins)} coins, tape ok {int(np.nansum(S[:, 5]))}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)
    print("pooled depth of the earlier wicks, sigma, quantiles 15/30/50/70/85: " + " ".join(f"{np.quantile(d, q):.2f}" for q in POOL_Q) + f"  (n {len(d)})", flush=True)
    qs = (0.10, 0.25, 0.50, 0.75, 0.90)
    print("pooled 1-s range / sigma at the burst extreme, quantiles 10/25/50/75/90: " + " ".join(f"{np.quantile(s1, q):.2f}" for q in qs) + f"  (n {len(s1)})", flush=True)
    print("pooled 10-s range / sigma at the burst extreme, quantiles 10/25/50/75/90: " + " ".join(f"{np.quantile(s10, q):.2f}" for q in qs) + f"  (n {len(s10)})", flush=True)


# ---------------------------------------------------------------------------------------------- stage frozen (the windows, the frozen variant, the stored base fills)
def stage_frozen(attrs_path, events_path, watch_path, s2dir, outd):
    """The armed windows of the main selector (top 20, 24 h) with the variant the base chose for each (`levers_agg.decide` on the base history money) and the stored base fills of that variant -> frozen.npz."""
    import levers_agg as lva
    os.makedirs(outd, exist_ok=True)
    W, T, I = lva.load(s2dir)
    SH = lva.h_money(W, T)
    pool = lva.pools(W)
    vf, _ = lva.decide(W, SH[0], pool)
    armed = set(I[I["sel"] == MAIN_SEL]["w"])
    Wt = W[(W["fam"] == 1) & (W["status"] == 0)]
    n_arm = int(Wt.index.isin(list(armed)).sum())
    dec = [w for w in Wt.index if w in armed and vf.get(w, np.nan) == vf.get(w, np.nan)]
    run_w = [w for w in dec if vf[w] >= 0]
    Wf = W.loc[run_w, ["coin", "D", "wend", "nk"]].copy()
    Wf["vf"] = vf.loc[run_w].astype(int)
    Wf["w"] = Wf.index
    Wf = Wf.sort_values(["coin", "D"])
    ri = lv.RUNS.index(("T", MAIN_SEL, 0))
    Tr = lva.run_fills(T, ri, vf, W)
    Tr = Tr[Tr["w"].isin(run_w)]
    cols = ["w", "coin", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre"]
    np.savez_compressed(f"{outd}/frozen.npz", Wf=Wf[["w", "coin", "D", "wend", "vf", "nk"]].to_numpy(float), Bf=Tr[cols].to_numpy(float), wcols=np.array(["w", "coin", "D", "wend", "vf", "nk"]), bcols=np.array(cols))
    print(f"armed windows of the main selector {n_arm}, decided {len(dec)} (stood aside {len(dec) - len(run_w)}), run {len(run_w)} windows on {Wf['coin'].nunique()} coins, variants {Wf['vf'].value_counts().sort_index().to_dict()}; "
          f"base fills of the frozen variant {len(Tr)}, {float(Tr['usd'].sum()):.2f} $", flush=True)


# ---------------------------------------------------------------------------------------------- stage run (the settings, per coin)
FCOLS = ("coin", "D", "setting", "vid", "sd", "rung", "d_sig", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre")
WCOLS2 = ("coin", "D", "wend", "vf", "nk", "kref", "n_sel", "n_arm_ref", "n_arm_g0", "n_arm_g1", "n_arm_g2", "n_arm_g3", "status", "l0", "l1", "l2", "l3", "l4",
          "nh_head", "ne_head", "to75_ms", "to90_ms", "tape_end_ms")
VARIANT = ((0, 0), (0, 1), (1, 2), (1, 3))                  # vid -> (mode, index of the exit fraction)


def live_gates():
    return (("live", 1, LIVE_K1[0]), ("live", 1, LIVE_K1[1]), ("live", 10, LIVE_K10[0]), ("live", 10, LIVE_K10[1]))


def run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, kref, r1, r10, buf, settings=None, to_ms=None):
    """All settings over one window for the frozen variant vf -> (rows (m, 13) as FCOLS without coin / D, armed seconds {(window, k): n}, the gate cache). y, c, sg, sel, r1, r10 span the grid of the WHOLE tape slice (the
    live centre keeps moving after the window end). to_ms = {setting id: time-out ms} for the Kaplan-Meier settings (absent / NaN = no time-out). Raises on a row-buffer overflow."""
    settings = SETTINGS if settings is None else settings
    to_ms = {} if to_ms is None else to_ms
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
    mode, fi = VARIANT[vf]
    cache = {}
    fcache = {}
    nofade = np.full(ns1, np.nan)
    rows = []
    for st in settings:
        gate = st["gate"]
        if gate is None:
            act = sel
        else:
            kind, w, k = gate
            kk = kref if kind == "ref" else k
            if not (kk == kk):
                continue
            key = (w, kk)
            if key not in cache:
                cache[key] = gate_mask(sel, r1 if w == 1 else r10, sg, kk)
            act = cache[key]
        if not act.any():
            continue
        if st["lad"][0] == "known":
            lad = np.ascontiguousarray(ladder[list(st["lad"][1])], dtype=np.float64)
        else:
            lad = np.array(st["lad"][1], dtype=np.float64)
        prm = st["prm"]
        fstat, fref = nofade, nofade
        if st["kind"] == "km":
            tov = to_ms.get(st["id"], np.nan)
            prm = prm.copy()
            prm[lv.P_TIMEOUT] = tov if tov == tov else NO_TIMEOUT
        elif st["kind"] in ("sig", "rng"):
            if st["kind"] not in fcache:
                fcache[st["kind"]] = fade_arrays(st["kind"], sg, r10)
            fstat, fref = fcache[st["kind"]]
        n = wk.machines3(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, prm, fstat, fref, buf, 0)
        if n > CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        if n:
            r = buf[:n]
            rows.append(np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11]]))
    arm = {}
    for key, a in cache.items():
        arm[key] = int(a.sum())
    return (np.concatenate(rows) if rows else np.zeros((0, 13))), arm, cache


def coin_job(job):
    """One coin: every frozen window of the coin (in time order) under every setting. The Kaplan-Meier time-outs of a window come from the coin's fills of EARLIER windows under rule a (the twin setting).
    -> (fills (m, 15), window rows (n, len(WCOLS2)), tape fallbacks)."""
    sym, coin, A, ev, rank_c, wins, bs = job
    tape = Tape(sym)
    t_first, t_last, depth, cls = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 11))
    F, Wr = [], []
    gates = live_gates()
    hist = {s["id"]: [[], [], []] for s in SETTINGS if s["exit"] == 0}      # twin id -> t_in, t_out, how of the coin's earlier fills under rule a
    km_ids = [s for s in SETTINGS if s["kind"] == "km"]
    hid_twin = headline_id(0)
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        wrow = [coin, D, wend, vf, nk, np.nan, 0, 0, 0, 0, 0, 0, 0] + [np.nan] * 5 + [0, 0, np.nan, np.nan, np.nan]
        if ladder is None or nk < MINKNOWN:
            wrow[12] = 4
            Wr.append(wrow)
            continue
        wrow[13:18] = list(ladder)
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[12] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        wrow[22] = float(t[-1])
        ns = (int(t[-1]) - w0) // STEP + 1                                   # the grid runs to the END of the tape (the live centre keeps moving after the window end)
        p = pe8.astype(np.float64) / 1e8
        cn = np.zeros(1)
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        sel = np.zeros(ns + 1, np.int8)
        sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, lv.SELECTORS[MAIN_SEL], predA)
        r1, r10 = move_ranges(t, p, w0, ns + 1)
        kref = known_k(bs, kn, REF_Q)
        to_ms = {}
        for st in km_ids:
            h = hist[st["twin"]]
            to_ms[st["id"]], nh, ne = own_timeout(h[0], h[1], h[2], D, st["q"])
            if st["twin"] == hid_twin:
                wrow[18], wrow[19] = nh, ne
                wrow[20 if st["q"] == 0.75 else 21] = to_ms[st["id"]]
        rows, arm, cache = run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, kref, r1, r10, buf, None, to_ms)
        wrow[5], wrow[6] = kref, int(sel.sum())
        if kref == kref:
            wrow[7] = arm.get((1, kref), 0)
        for gi, (_, w, k) in enumerate(gates):
            wrow[8 + gi] = arm.get((w, k), 0)
        Wr.append(wrow)
        if len(rows):
            F.append(np.column_stack([np.full(len(rows), coin), np.full(len(rows), D), rows]))
            for twin, h in hist.items():
                m = rows[:, 0] == twin
                if m.any():
                    h[0].extend(rows[m, 5].tolist())
                    h[1].extend(rows[m, 7].tolist())
                    h[2].extend(rows[m, 9].tolist())
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS2)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=8):
    """outd holds frozen.npz and stats/bstats.npz; writes run.npz (the fills of every setting, the window rows)."""
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    z = np.load(f"{outd}/frozen.npz")
    Wf = z["Wf"]
    S = np.load(f"{outd}/stats/bstats.npz")["S"]
    only = set(os.environ.get("ONLY_SYMS", "").split(",")) - {""}
    jobs = []
    for c in np.unique(Wf[:, 1]).astype(int):
        sym = str(asyms[c])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        sc = S[S[:, 0] == c]
        bs = np.full(len(A), np.nan)
        bs[sc[:, 1].astype(int)] = sc[:, 3]
        w = Wf[Wf[:, 1] == c]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]], bs))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS2)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS2), settings=np.array([s["name"] for s in SETTINGS]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


set_grid((40.0, 55.0, 80.0), (55.0, 80.0), (1.5, 5.0), (8.0, 20.0))          # the live grid, fixed after stage `stats` and before any fill


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "stats":
        stage_stats(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 8)
    elif cmd == "frozen":
        stage_frozen(*sys.argv[2:7])
    elif cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 8)
    elif cmd == "agg":
        import wick_only_agg
        wick_only_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
