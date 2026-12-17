#!/usr/bin/env python3
"""TK-1125 the ladder INSIDE an armed episode (owner words in `kb/task/TK-1125.md`; brief of the coordinator, executor «in-episode ladder following the price»).

Owner: «лимиток может быть сколько угодно много» · «лимитки следуют за ценой» · «это не должно быть переносимым это должно быть именно подгонкой ... важно адаптироваться к ним в моменте на монете свои рисунки».
Thesis: inside an armed episode a ladder refitted on the episode's own first wicks (depths, spacing, count) catches more of the coin's own drawing than the ladder fitted before the episode.

Seen data only (<= 13.11.2026), a DESCRIPTION, NOT a registered trial, no engine. `levers.py` is imported, never edited: the walk-forward fit, the armed windows of the main selector (top 20, armed 24 h), the exits, the fees and the
tape reader are the levers base. What changes is ONE thing at a time, written before any money of it was seen:
  (a) the ladder is refitted during the episode: a wick (a burst of `coin_fit`: events of one coin and side within 10 min) counts from the first 1-s decision after its extreme print (decision at u uses prints < u, active from u + 4 ms;
      `known = close` = from the close of the 1-min candle of the extreme: the conservative reading of the catalogue). Depth of a wick = `depth_sig` (centre - extreme in sigma at the instant before the extreme, the unit of the base ladder).
        own   = the rungs from the episode's own wicks seen so far (>= 2, else the base ladder of the earlier bursts)
        pool  = the rungs from the earlier bursts known at the window start D + the episode's own wicks seen so far
        wicks = one rung at each own wick depth (count = wicks seen, >= 2, at most 20; else the base ladder)
  (b) the rung count 5 / 10 / 20 a side: the rungs at equally spaced quantiles 15 .. 85 % of the depths (5 rungs = the base quantiles 15 / 30 / 50 / 70 / 85 %), so the spacing follows the depths
  (c) the limits follow the price: the rungs follow the live Kalman centre every second already in the base (level = centre - depth x sigma re-pegged each second); here the EXIT target too follows the live centre (levers P_LIVE).
Episode = a chain of catalogue events of one coin, each within 24 h of the previous (levers_agg.chains). One position per rung (a rung re-arms after its position closed), exits as the levers base (target at the pre-wick centre / half way,
600-s time-out as a taker), 500 $ a position, fees 1.4 / 3.5 bps a leg (levers.py). The variant (resting / virtual, f 1 / 0.5) of every window is the one the levers base chose (stage vf), so only the ladder differs from the base.

stages: vf <attrs> <events> <watch> <levers s2 dir> <out.npz>      the variant of every armed window of the main selector under the base
        run <attrs> <events> <watch> <vf.npz> <out dir> [shard n]  every setting of SETTINGS on the same decoded tape
        agg ...                                                     ladder_ep_agg.py
"""
import multiprocessing as mp
import os
import sys
import time

import numba
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
from coin_fit import AI, MINKNOWN, QS, STEP, grid_filter, known_mask, ladder_of, tick_of

MAIN = lv.MAIN_SEL                                    # top 20, armed 24 h
W_EP = lv.SELECTORS[MAIN]["w"] * 60_000               # the episode chain: each wick within 24 h of the previous
RMAX = 20
VMAP = ((0, 0), (0, 1), (1, 2), (1, 3))               # variant -> (mode, index of the exit fraction)
CAP = 400_000
NAN = float("nan")


def _s(key, name, kind, R, live=False, known="instant"):
    return dict(key=key, name=name, kind=kind, R=R, live=live, known=known)


SETTINGS = [
    _s("base", "base: 5 rungs, the ladder of the earlier bursts, fixed for the episode", "fixed", 5),
    _s("a1", "a1: refit on the episode's own wicks so far (>= 2, else the base ladder), 5 rungs", "own", 5),
    _s("a1c", "a1c: as a1, a wick known at the close of its candle (conservative)", "own", 5, known="close"),
    _s("a2", "a2: refit on the earlier bursts + the episode's own wicks so far, 5 rungs", "pool", 5),
    _s("a3", "a3: one rung at each own wick depth (count = wicks so far, >= 2, <= 20)", "wicks", RMAX),
    _s("b10", "b10: 10 rungs, quantiles of the earlier bursts, fixed", "fixed", 10),
    _s("b20", "b20: 20 rungs, quantiles of the earlier bursts, fixed", "fixed", 20),
    _s("a1b10", "a1 + 10 rungs", "own", 10),
    _s("a1b20", "a1 + 20 rungs", "own", 20),
    _s("a2b10", "a2 + 10 rungs", "pool", 10),
    _s("a2b20", "a2 + 20 rungs", "pool", 20),
    _s("c", "c: the exit target follows the live centre, base ladder", "fixed", 5, live=True),
    _s("a1b10c", "a1 + 10 rungs + live exit target", "own", 10, live=True),
]
KEYS = [s["key"] for s in SETTINGS]


# ---------------------------------------------------------------------------------------------- the kernel (machines2 with a ladder that changes by the second)
@numba.njit(cache=True)
def machines3(t, p, cn, i0, i1, w0, gy, gc, gs, act, soff, send, smin, smax, lad2, tick, mode, f, fixed, touch_fill, vid, prm, out, nout):
    """levers.machines2 with lad2[s, r] = the depth (sigma) of rung r at second s (NaN = the rung does not exist that second: a virtual rung is forgotten, a resting one is not placed). Constant columns = machines2."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    lat = prm[0]
    timeout = prm[1]
    cancel = prm[2]
    turn = prm[3]
    trig = int(prm[4])
    thr = prm[5]
    lag = prm[6]
    live = 1 if (prm[7] > 0 and fixed <= 0) else 0
    stopk = prm[8]
    useoff = prm[9] > 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
    stopw = prm[11]
    for sdi in range(2):
        sd = 1.0 if sdi == 0 else -1.0
        for r in range(lad2.shape[1]):
            i = i0
            touched = False
            tt = 0
            ext = 0.0
            c0 = 0.0
            L0 = 0.0
            iext = 0
            text = 0
            checked = False
            while i < i1:
                s = int((t[i] - lat - w0) // STEP)
                if s < 0 or s >= ns:
                    i += 1
                    continue
                nxt = send[s]
                if act[s] == 0 or (useoff and soff[s] == sd):
                    touched = False
                    i = nxt
                    continue
                d = lad2[s, r]
                if d != d:
                    touched = False
                    i = nxt
                    continue
                ss = gs[s]
                if ss != ss:
                    i = nxt
                    continue
                cc = gc[s]
                raw = cc - sd * d * ss
                if sd > 0:
                    L = np.floor(raw / tick + 1e-9) * tick
                else:
                    L = np.ceil(raw / tick - 1e-9) * tick
                if not touched and sd * (gy[s] - L) <= half:
                    i = nxt
                    continue
                if not touched:
                    fthr = -half if (mode == 1 or touch_fill == 1) else half
                    if sd > 0:
                        if smin[s] >= L - fthr:
                            i = nxt
                            continue
                    elif smax[s] <= L + fthr:
                        i = nxt
                        continue
                if mode == 0:
                    diff = sd * (L - p[i])
                    if diff > half or (touch_fill == 1 and diff > -half):
                        if fixed > 0:
                            tgt = L + sd * fixed * 1e-4 * L
                        else:
                            tgt = L + f * (cc - L)
                        tgt = lv.tick_round(tgt, sd, tick)
                        kx, xp, how, net = lv.exit_trade2(t, p, n, i, L, tgt, sd, cf.MK, tick, lat, timeout, cancel, stopk * ss + stopw * sd * (cc - L), live, f, L, gc, w0, tlat)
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
                            iext = i
                            text = t[i]
                            checked = False
                            c0 = cc
                            L0 = L
                        i += 1
                    else:
                        if sd * (ext - p[i]) > 0:
                            ext = p[i]
                            iext = i
                            text = t[i]
                            checked = False
                        full = sd * (c0 - ext)
                        fire = False
                        if trig == 0:
                            fire = full > 0 and sd * (p[i] - ext) >= turn * full
                        elif (not checked) and t[i] >= text + lag:
                            checked = True
                            if full > 0 and sd * (p[i] - ext) >= tick * 0.999:
                                fire = lv.confirm(t, cn, iext, text, trig, lag, thr)
                        if fire:
                            ta = t[i] + lat
                            j = i + 1
                            while j < n and t[j] < ta:
                                j += 1
                            touched = False
                            if j < n:
                                if fixed > 0:
                                    tgt = L0 + sd * fixed * 1e-4 * L0
                                else:
                                    tgt = L0 + f * (c0 - L0)
                                tgt = lv.tick_round(tgt, sd, tick)
                                if sd * (tgt - p[j]) > half:
                                    kx, xp, how, net = lv.exit_trade2(t, p, n, j, p[j], tgt, sd, cf.TK, tick, lat, timeout, cancel, stopk * ss + stopw * full, live, f, L0, gc, w0, tlat)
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
                        elif t[i] - tt > twait:
                            touched = False
                        i += 1
    return nout


# ---------------------------------------------------------------------------------------------- the ladder by the second
def rungs_of(depths, R):
    """R rungs at equally spaced quantiles 15 .. 85 % of the finite positive depths (R = 5: the base quantiles 15 / 30 / 50 / 70 / 85 %); None when fewer than 2 depths."""
    d = depths[np.isfinite(depths) & (depths > 0)]
    if len(d) < 2:
        return None
    return np.quantile(d, QS if R == 5 else np.linspace(0.15, 0.85, R))


def first_second(kt, w0, strict):
    """The first decision second s (u_s = w0 + s STEP) that knows a wick whose extreme print is at kt: strict (a print at kt is known only to the decision after it) u_s > kt, else u_s >= kt."""
    x = (np.asarray(kt, dtype=np.float64) - w0) / STEP
    return (np.floor(x) + 1).astype(np.int64) if strict else np.ceil(x).astype(np.int64)


def chains(tk, Wms):
    """Armed episodes of one coin: chains of wicks, each known within W of the previous one -> (starts, ends) in ms (end = last wick + W); levers_agg.chains."""
    if not len(tk):
        return np.zeros(0), np.zeros(0)
    br = np.nonzero(np.diff(tk) > Wms)[0]
    st = np.concatenate([[0], br + 1])
    en = np.concatenate([br, [len(tk) - 1]])
    return tk[st].astype(np.float64), (tk[en] + Wms).astype(np.float64)


def ladder_matrix(cfg, w0, nsec, depth, kt, epb, st, kn):
    """lad2 (nsec, R) of one window for one setting + the seconds at which it changes. depth / kt / epb: depth_sig, the instant the wick is known (extreme print or candle close) and the episode index of every burst of the coin;
    st: the episode starts (ms); kn: the bursts known at the window start D (the base pool). A wick counts from the first decision second that knows it; a second belongs to the episode whose start is the last one <= u (armed seconds only matter)."""
    R = cfg["R"]
    lad = np.full((nsec, R), np.nan)
    base = rungs_of(depth[kn], 5 if cfg["kind"] == "wicks" else R)
    if base is None:
        return lad, [0]
    if cfg["kind"] == "fixed":
        lad[:, :len(base)] = base
        return lad, [0]
    s_raw = first_second(kt, w0, cfg["known"] == "instant")
    s_ep = first_second(st, w0, False) if len(st) else np.zeros(0, np.int64)
    pts = np.unique(np.concatenate([[0], s_raw[(s_raw > 0) & (s_raw < nsec)], s_ep[(s_ep > 0) & (s_ep < nsec)]]))
    for j, s0 in enumerate(pts):
        s1 = int(pts[j + 1]) if j + 1 < len(pts) else nsec
        u = w0 + int(s0) * STEP
        e = int(np.searchsorted(st, u, side="right")) - 1 if len(st) else -1
        own = (s_raw <= s0) & (epb == e) if e >= 0 else np.zeros(len(depth), bool)
        if cfg["kind"] == "own":
            r = rungs_of(depth[own], R)
        elif cfg["kind"] == "pool":
            r = rungs_of(depth[own | kn], R)
        else:
            d = depth[own & np.isfinite(depth) & (depth > 0)]
            r = np.sort(d) if 2 <= len(d) <= RMAX else (rungs_of(d, RMAX) if len(d) > RMAX else None)
        if r is None:
            r = base
        lad[int(s0):s1, :len(r)] = r
    return lad, [int(x) for x in pts]


def committed_at_once(t_in, t_out, pos=cf.POS):
    """The most $ held in open positions at once: a sweep over the entry (+) and exit (-) instants of the fills (an exit before an entry at the same instant frees first)."""
    if not len(t_in):
        return 0.0
    ev = np.concatenate([np.stack([t_in, np.ones(len(t_in))], axis=1), np.stack([t_out, -np.ones(len(t_out))], axis=1)])
    ev = ev[np.lexsort((ev[:, 1], ev[:, 0]))]
    return float(np.cumsum(ev[:, 1]).max() * pos)


# ---------------------------------------------------------------------------------------------- the run of one coin
WCOLS = ("coin", "D", "wend", "vf", "tick", "nk", "c0", "sg0", "nchg_a1", "n_own_end")
TCOLS = ("w", "set", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre")
_OUT = None


def _outbuf():
    global _OUT
    if _OUT is None:
        _OUT = np.zeros((CAP, 11))
    return _OUT


def prm_of(cfg):
    p = np.array(lv.BASE_P, dtype=np.float64)
    if cfg["live"]:
        p[lv.P_LIVE] = 1.0
    return p


def run_window(t, p, cn, i0, i1, w0, y, c, sg, act, soff, sec, lad2, tick, vf, prm):
    out = _outbuf()
    mode, fi = VMAP[vf]
    lat = float(prm[lv.P_LAT])
    if lat not in sec:
        sec[lat] = lv.second_arrays(t, p, float(w0), lat, len(c))
    send, smin, smax = sec[lat]
    nout = machines3(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, lad2, tick, mode, lv.FS_BASE[fi], 0.0, 0, vf, prm, out, 0)
    if nout > CAP:
        return None
    return out[:nout].copy()


def coin_job(job):
    """One coin: the armed windows of the main selector that the levers base decided (vf >= 0), every setting of SETTINGS over the same decoded tape. -> (window rows, trade rows, armed intervals)."""
    sym, coin, A, ev, rank_c, vfmap = job
    tape = lv.CoinTape2(sym)
    t_last, depth = A[:, AI["t_last"]], A[:, AI["depth_sig"]]
    t_first, t_ext = A[:, AI["t_first"]], A[:, AI["t_ext"]]
    tk = ev["tk"]
    st, _ = chains(tk, W_EP)
    tkf = (np.floor(t_first / 60_000) + 1) * 60_000                       # the candle close of the first event of the burst = its known time in the catalogue
    epb = (np.searchsorted(st, tkf, side="right") - 1) if len(st) else np.full(len(A), -1)
    kt = {"instant": t_ext, "close": (np.floor(t_ext / 60_000) + 1) * 60_000}
    zret = np.zeros(len(tk))
    wins, trades, armed_iv = [], [], []
    tj = time.time()
    items = lv.build_windows(tk, rank_c, lv.T_END)
    for q, (D0, E) in enumerate(items):
        vf = vfmap.get(int(D0))
        if vf is None:
            continue
        D, wend = float(D0), float(E)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        if nk < MINKNOWN or ladder_of(depth[kn]) is None:
            continue
        w0 = ((int(D - cf.WARM)) // STEP) * STEP
        ns = (int(wend) - w0) // STEP + 1
        us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        m = np.zeros(ns + 1, np.int8)
        m[lo:hi] = lv.gate_masks(us[lo:hi], tk, zret, zret.astype(bool), rank_c, lv.SELECTORS[MAIN], False)
        if not m.any():
            continue
        wi = len(wins)
        d_ = np.diff(np.concatenate([[0], m, [0]]))
        for a_, b_ in zip(np.nonzero(d_ == 1)[0], np.nonzero(d_ == -1)[0]):
            armed_iv.append((wi, us[a_], us[b_ - 1] + STEP))
        if vf < 0:                                                         # the base stands aside: no order, but the armed time counts for the episode and burst counts
            wins.append((coin, D, wend, -1.0, NAN, nk, NAN, NAN, 0, 0))
            continue
        a, b = D - cf.WARM, wend + cf.TIMEOUT + 60_000
        t, pe8, nv, ok = tape.slice2(a, b, need_a=D)
        if not ok or len(t) < 1000:
            wins.append((coin, D, wend, -2.0, NAN, nk, NAN, NAN, 0, 0))     # cannot happen for a window the base decided (status 0); kept loud in the table
            continue
        p = pe8.astype(np.float64) / 1e8
        cn = np.concatenate([[0.0], np.cumsum(nv)])
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        soff = np.zeros(ns + 1, np.int8)
        s0 = min(max((int(D) - w0) // STEP, 0), ns)
        sec = {}
        nchg, own_end, ovf = 0, 0, False
        for si, cfg in enumerate(SETTINGS):
            lad2, pts = ladder_matrix(cfg, w0, len(c), depth, kt[cfg["known"]], epb, st, kn)
            if si == 1:
                nchg = len(pts) - 1
                e_end = int(np.searchsorted(st, wend, side="right")) - 1 if len(st) else -1
                own_end = int(((epb == e_end) & (t_ext < wend)).sum()) if e_end >= 0 else 0
            rows = run_window(t, p, cn, i0, i1, w0, y, c, sg, m, soff, sec, lad2, tick, int(vf), prm_of(cfg))
            if rows is None:
                ovf = True
                continue
            if len(rows):
                trades.append(np.column_stack([np.full(len(rows), wi), np.full(len(rows), si), rows]))
        wins.append((coin, D, wend, float(vf) if not ovf else -9.0, tick, nk, c[s0], sg[s0], nchg, own_end))
        if len(wins) % 50 == 0:
            print(f"  {sym}: window {q} / {len(items)}, {time.time() - tj:.0f} s", flush=True)
    W = np.array(wins, dtype=np.float64).reshape(-1, len(WCOLS))
    T = np.concatenate(trades) if trades else np.zeros((0, len(TCOLS)))
    return W, T, np.array(armed_iv, dtype=np.float64).reshape(-1, 3)


def load_vf(path):
    z = np.load(path, allow_pickle=True)
    out = {}
    for s, d, v in zip(z["sym"], z["D"], z["vf"]):
        out.setdefault(str(s), {})[int(d)] = int(v)
    return out


def stage_run(attrs_path, events_path, watch_path, vf_path, outd, shard, nsh):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    vfm = load_vf(vf_path)
    coins = [c for c in np.unique(M[:, AI["coin"]]).astype(int) if str(asyms[c]) in vfm and int((M[:, AI["coin"]] == c).sum()) >= MINKNOWN + 1]
    coins.sort(key=lambda c: -len(vfm[str(asyms[c])]))
    only = os.environ.get("ONLY_SYMS", "")
    if only:
        keep = set(only.split(","))
        coins = [c for c in coins if str(asyms[c]) in keep]
    mine = coins[shard::nsh]
    lim = int(os.environ.get("SMOKE", "0"))
    if lim:
        mine = mine[:lim]
    os.makedirs(outd, exist_ok=True)
    t0 = time.time()
    Ws, Ts, Is, off = [], [], [], 0
    for c in mine:
        sym = str(asyms[c])
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=np.sort(((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64)))
        W, T, I = coin_job((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), vfm[sym]))
        if len(T):
            T = T.copy()
            T[:, 0] += off
        if len(I):
            I = I.copy()
            I[:, 0] += off
        off += len(W)
        Ws.append(W)
        Ts.append(T)
        Is.append(I)
        print(f"shard {shard}: {sym} windows {len(W)} trades {len(T)}  {time.time() - t0:.0f} s", flush=True)
    W = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    T = np.concatenate(Ts) if Ts else np.zeros((0, len(TCOLS)))
    I = np.concatenate(Is) if Is else np.zeros((0, 3))
    np.savez_compressed(f"{outd}/shard{shard}.npz", W=W, T=T, I=I, wcols=np.array(WCOLS), tcols=np.array(TCOLS), coins=np.array([str(asyms[c]) for c in mine]), keys=np.array(KEYS))
    print(f"shard {shard} done: coins {len(mine)}, windows {len(W)}, trades {len(T)}, wall {time.time() - t0:.0f} s", flush=True)


def _run_shard(args):
    stage_run(*args)


def stage_vf(attrs_path, events_path, watch_path, s2dir, out_path):
    """The variant of every armed window of the main selector under the levers base (the choice of coin_fit_agg on the money of the coin's last 8 earlier burst windows), -1 = stands aside."""
    import levers_agg as la
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    W, T, I = la.load(s2dir)
    SH = la.h_money(W, T)
    pool = la.pools(W)
    vf, _ = la.decide(W, SH[0], pool)
    armed = set(I[I["sel"] == MAIN]["w"])
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    rows = [(sym_of[int(W.at[w, "coin"])], int(W.at[w, "D"]), int(vf[w])) for w in sorted(armed) if vf.get(w, NAN) == vf.get(w, NAN)]
    np.savez(out_path, sym=np.array([r[0] for r in rows]), D=np.array([r[1] for r in rows], dtype=np.int64), vf=np.array([r[2] for r in rows], dtype=np.int64))
    v = np.array([r[2] for r in rows])
    print(f"armed windows of the main selector with a decision: {len(rows)}; stand aside {int((v < 0).sum())}; variants {np.bincount(v[v >= 0], minlength=4).tolist()}; coins {len({r[0] for r in rows})}", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "vf":
        stage_vf(*sys.argv[2:7])
    elif cmd == "run":
        attrs, events, watch, vfp, outd = sys.argv[2:7]
        if len(sys.argv) >= 9:
            stage_run(attrs, events, watch, vfp, outd, int(sys.argv[7]), int(sys.argv[8]))
        else:
            n = int(os.environ.get("NSHARDS", "8"))
            with mp.Pool(n) as pool:
                pool.map(_run_shard, [(attrs, events, watch, vfp, outd, s, n) for s in range(n)])
    elif cmd == "agg":
        import ladder_ep_agg
        ladder_ep_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
