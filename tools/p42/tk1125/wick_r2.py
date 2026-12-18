#!/usr/bin/env python3
"""TK-1125 R2: the entry depth in PERCENT of the price, the leg window W and ONE slide gate, titrated JOINTLY on two clocks (the 1-s grid of the E1 base and the event clock of R1), per coin, month 14.10-13.11.2026. Run stage (tables: `wick_r2_agg.py`).
Owner: «почему 10 секунд? что за магические числа?» · «почему 15 процентиль?» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): titrating the entry depth in %, the leg window W and one slide gate JOINTLY cuts the largest drawdown to about 17-21 % at >= 90 % of the ex-UAI money, with about half the fills and messages gone (critic record §4 R2).

The windows, the selector, the tape slice, the ladder multiples, the one-price ledger across windows, no re-entry, the target guard, maker 1.4 / taker 3.5 bps and 4 ms are those of `wick_e1.py` (grid) and `wick_r1.py` (event clock): the same 1 835 armed windows of the month.
A CELL = (clock, W, floor, gate):
  W      the leg window in s (the extreme and the burst unit V of the rungs): 10 / 20 / 30 / 60 / 90 / 120 (any entry of WINS)
  floor  'p15' = the coin's own p15 floor in sigma (the base); 'none' = no floor; a number = a floor in % of the price (the rung must lie at least that far from the live centre)
  gate   'none'; 'd<v>' = the rung lies at most v V from the live centre; 'a<th>@<q>' = the approach share R_short / R_long >= th (q = 0 / 1 / 2 = windows 5 / 30, 10 / 60, 20 / 120 s)
Cells are given in env R2_CELLS = "W:floor:gate,..." (floor: p15 | none | 1 | 2 | 3; gate: none | d10 | d15 | a0.2@1 ...). R2_CLOCK = grid | event; the event clock's memory and hold: R2_TAU (default 5) and R2_H (default 8) s = R1's best cell.
Usage: R2_CLOCK=grid R2_CELLS=... R2_TAG=flags python wick_r2.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb

WINS = (5, 10, 20, 30, 60, 90, 120)                          # 90 added for TK-1125 round-2 P8 (W 90 / 120); each window's features are independent, so the cells of W <= 60 are unchanged (P8 checks it: the W60 cell of the run equals P4's)
wb.WINDOWS_S = WINS                                          # burst_features reads the module constant at call time (default (10, 60)); set before the pool forks

import wick_h6 as h6
import wick_e1_kernel as ek
import wick_r1_kernel as rk
import wick_r2_kernel as k2
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
LAT = float(wb.LAT)
CLOCK = os.environ.get("R2_CLOCK", "grid")
PHASE = int(os.environ.get("R2_PHASE", "0"))                 # ms: the grid origin shift w0 + PHASE (TK-1125 round-2 P1, as P1a: 0 / 250 / 500 / 750); 0 = the runs of R2 exactly
assert PHASE == 0 or CLOCK == "grid", "the phase is a grid-clock argument"
TAU = float(os.environ.get("R2_TAU", "5"))
HOLD = float(os.environ.get("R2_H", "8"))
SHP = ((5, 30), (10, 60), (20, 120))                         # the approach share windows (s), q = 0 / 1 / 2
MTM_HOOK = None                                              # TK-1125 P3: a callable (cell k, tape t, p, the window's candidate rows) set by `wick_p3.py`; None = off (the R2 run is unchanged)
FCOLS = ("cfg", "coin", "D", "src", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "mfe", "mae", "level", "centre", "sigma", "unit", "depth_pct", "depth_v", "sh_5_30", "sh_10_60", "sh_20_120", "nmsg", "nmsg_1s", "t_place")
WCOLS = ("cfg", "coin", "D", "wend", "src", "status", "n_orders", "floor_sig", "n_fills", "n_rej_price", "n_rej_target")
# status: 0 ran, 1 tape missing, 2 tape short, 4 fewer than MINKNOWN earlier wicks, 5 no armed second / no placement


def parse_cell(s):
    """'W:floor:gate[:cN]' -> dict(W s, floor 'p15' | 'none' | pct, gate ('none',) | ('d', v) | ('a', th, q), cap N = R3's cap (0 = none; grid clock only, TK-1125 gap row 8))."""
    parts = s.split(":")
    w, fl, g = parts[:3]
    cap = 0
    for x in parts[3:]:
        assert x.startswith("c"), f"cell field {x}"
        cap = int(x[1:])
    floor = fl if fl in ("p15", "none") else float(fl)
    if g == "none":
        gate = ("none",)
    elif g.startswith("d"):
        gate = ("d", float(g[1:]))
    elif g.startswith("a"):
        th, q = g[1:].split("@")
        gate = ("a", float(th), int(q))
    else:
        raise ValueError(f"gate {g}")
    return dict(W=int(w), floor=floor, gate=gate, cap=cap)


def cell_name(c):
    fl = c["floor"] if isinstance(c["floor"], str) else f"f{c['floor']:g}"
    g = c["gate"]
    gn = "none" if g[0] == "none" else (f"d{g[1]:g}" if g[0] == "d" else f"a{g[1]:g}@{SHP[g[2]][0]}/{SHP[g[2]][1]}")
    return f"W{c['W']}-{fl}-{gn}" + (f"-cap{c['cap']}" if c.get("cap", 0) > 0 else "")


DEFAULT_CELLS = "10:p15:none," + ",".join(f"{w}:none:none" for w in (10, 20, 30, 60))
CELLS = [parse_cell(x) for x in os.environ.get("R2_CELLS", DEFAULT_CELLS).split(",")]


def ledger_arrays(carry, D):
    """(lg_t, lg_p, lg_n) of the coin's earlier positions still open at D: carry = list of (side index, entry price, exit time)."""
    lg_t = np.zeros((2, rk.KMAX))
    lg_p = np.zeros((2, rk.KMAX))
    lg_n = np.zeros(2, np.int64)
    for sdi, pin, tout in carry:
        if tout > D and lg_n[sdi] < rk.KMAX:
            lg_t[sdi, lg_n[sdi]] = tout
            lg_p[sdi, lg_n[sdi]] = pin
            lg_n[sdi] += 1
    return lg_t, lg_p, lg_n


def count_orders_grid(lb, lu, gy, gc, gs, dfloor, dmaxv, act, lo, hi, tick):
    """Rung orders of the 1-s grid: the (second, rung) pairs of the armed seconds [lo, hi) whose level is placed (finite, floor, depth gate, on the right side of the last print) = an upper bound of the order messages (the book is amended once a second; an unchanged level is no message)."""
    tot = 0
    a = act[lo:hi] != 0
    with np.errstate(invalid="ignore"):
        for sdi, sd in ((0, 1.0), (1, -1.0)):
            un, bs, ss, cc, yy = lu[sdi, lo:hi], lb[sdi, lo:hi], gs[lo:hi], gc[lo:hi], gy[lo:hi]
            base = a & np.isfinite(un) & np.isfinite(bs) & np.isfinite(ss) & (un > 0)
            for d in LAD:
                raw = bs - sd * d * un
                L = np.floor(raw / tick + 1e-9) * tick if sd > 0 else np.ceil(raw / tick - 1e-9) * tick
                ok = base.copy()
                if dfloor > 0.0:
                    ok &= ~(sd * (cc - L) < dfloor * ss)
                if dmaxv > 0.0:
                    ok &= ~(sd * (cc - L) > dmaxv * un)
                ok &= ~(sd * (yy - L) <= 0.5 * tick)
                tot += int(ok.sum())
    return tot


def grid_job(sym, coin, A, ev, rank_c, wins):
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    cand = np.zeros((256, len(k2.CAND_COLS)))
    ledg = [(np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)) for _ in CELLS]
    F, Wr = [], []
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            Wr.extend([[k, coin, D, wend, src, 4, 0, np.nan, 0, 0, 0] for k in range(len(CELLS))])
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP + PHASE
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            Wr.extend([[k, coin, D, wend, src, 1 if not ok else 2, 0, np.nan, 0, 0, 0] for k in range(len(CELLS))])
            continue
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        sel = np.zeros(ns + 1, np.int8)
        sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        act = wo.gate_mask(sel, r1, sg, 1.5)
        dfl = float(wb.coin_floor(depth[kn]))
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
        rungs, shares = {}, {}
        for q, (a_, b_) in enumerate(SHP):
            Rb = feats[b_][2]
            with np.errstate(invalid="ignore", divide="ignore"):
                shares[q] = np.where(Rb > 0, feats[a_][2] / np.where(Rb > 0, Rb, 1.0), np.nan)
        for k, cell in enumerate(CELLS):
            W = cell["W"]
            if W not in rungs:
                lb, lu = wb.rung_arrays(dict(S13, W=W), feats, y, c, sg)
                rungs[W] = (np.ascontiguousarray(lb), np.ascontiguousarray(lu))
            lb, lu = rungs[W]
            fl = cell["floor"]
            if fl == "p15":
                dfloor, gs, fsig = dfl, sg, dfl
            elif fl == "none":
                dfloor, gs, fsig = 0.0, sg, 0.0
            else:
                dfloor, gs, fsig = 1.0, np.ascontiguousarray(fl / 100.0 * c), np.nan
            g = cell["gate"]
            dmaxv = g[1] if g[0] == "d" else 0.0
            act_c = act
            if g[0] == "a":
                with np.errstate(invalid="ignore"):
                    act_c = np.where(shares[g[2]] >= g[1], act, 0).astype(act.dtype)
            if not act_c.any():
                Wr.append([k, coin, D, wend, src, 5, 0, fsig, 0, 0, 0])
                continue
            nrej = np.zeros(3, np.int64)
            led_t, led_p, led_s, led_n = ledg[k]
            nc = k2.gen_candidates_r2(t, p, i0, i1, w0, y, c, gs, lb, lu, dfloor, dmaxv, act_c, send, smin, smax, LAD, tick, LAT, led_t, led_p, led_s, led_n, cand, nrej, int(cell.get("cap", 0)))
            if nc > len(cand):
                raise RuntimeError(f"candidate buffer overflow {nc}")
            norders = count_orders_grid(lb, lu, y, c, gs, dfloor, dmaxv, act_c, lo, hi, tick)
            Wr.append([k, coin, D, wend, src, 0, norders, fsig, int(nc), int(nrej[1]), int(nrej[0])])
            if nc == 0:
                continue
            cw = cand[:nc]
            if MTM_HOOK is not None:
                MTM_HOOK(k, t, p, cw)
            sec = cw[:, 10].astype(np.int64)
            sdv = cw[:, 1]
            d_ = sdv * (cw[:, 6] - cw[:, 4])
            sh = [shares[q][sec] for q in range(3)]
            F.append(np.column_stack([np.full(nc, k), np.full(nc, coin), np.full(nc, D), np.full(nc, src), cw[:, 1], cw[:, 0], cw[:, 3], cw[:, 4], cw[:, 12], cw[:, 17], cw[:, 16], cw[:, 13], cw[:, 14], cw[:, 15],
                                      cw[:, 5], cw[:, 6], cw[:, 7], cw[:, 8], 100.0 * d_ / cw[:, 6], d_ / cw[:, 8], sh[0], sh[1], sh[2], np.full(nc, np.nan), np.full(nc, np.nan), cw[:, 3]]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def alloc_pl(cap, nr):
    return (np.zeros(cap, np.int64), np.zeros(cap, np.int64), np.zeros(cap), np.zeros(cap), np.zeros(cap), np.zeros((cap, 2 * nr)), np.zeros(cap), np.zeros(cap), np.zeros(cap), np.zeros((cap, 3)))


def event_cell(tt, p, c, sg, i0, i1, sel, cell, dfl, lad, tick, carry_k, D, vid, bufs):
    """One cell over one window -> (rows (n, 23), n placements, rung orders, nrej)."""
    nr = len(lad)
    cap = bufs["cap"]
    fl = cell["floor"]
    dfloor = dfl if fl == "p15" else 0.0
    fpct = 0.0 if isinstance(fl, str) else fl / 100.0
    g = cell["gate"]
    dmaxv = g[1] if g[0] == "d" else 0.0
    shp, shth = (g[2], g[1]) if g[0] == "a" else (-1, 0.0)
    stat = np.zeros(1)
    while True:
        pl = bufs["pl"]
        npl = k2.place_pass_r2(tt, p, c, sg, i0, i1, sel, HOLD * 1000.0, LAT, rk.GATE_K, lad, tick, dfloor, fpct, dmaxv, shp, shth, rk.RANGE_WIN, cell["W"] * 1000.0, k2.SHW, *pl, stat)
        if npl >= 0:
            break
        cap *= 4
        if cap > 8_000_000:
            raise RuntimeError("placement buffer overflow")
        bufs["cap"] = cap
        bufs["pl"] = alloc_pl(cap, nr)
    out = bufs["out"]
    nrej = np.zeros(2, np.int64)
    lg_t, lg_p, lg_n = ledger_arrays(carry_k, D)
    n = k2.machines_r2(tt, p, c, TAU * 1000.0, i0, i1, npl, pl[0], pl[1], pl[2], pl[3], pl[4], pl[5], pl[6], pl[7], pl[8], pl[9], HOLD * 1000.0, nr, tick, LAT, float(bufs["timeout"]), vid, lg_t, lg_p, lg_n, out, 0, nrej)
    if n > out.shape[0]:
        raise RuntimeError(f"row buffer overflow {n}")
    return out[:n].copy(), npl, int(stat[0]), nrej


def event_job(sym, coin, A, ev, rank_c, wins):
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    prm = wo._prm()
    bufs = {"cap": 20_000, "out": np.zeros((4 * len(LAD), 23)), "pl": alloc_pl(20_000, len(LAD)), "timeout": prm[1]}
    carry = {k: [] for k in range(len(CELLS))}
    F, Wr = [], []
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            Wr.extend([[k, coin, D, wend, src, 4, 0, np.nan, 0, 0, 0] for k in range(len(CELLS))])
            continue
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            Wr.extend([[k, coin, D, wend, src, 1 if not ok else 2, 0, np.nan, 0, 0, 0] for k in range(len(CELLS))])
            continue
        p = pe8.astype(np.float64) / 1e8
        t = np.asarray(t, dtype=np.float64)
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        dfl = float(wb.coin_floor(depth[kn]))
        sel = lv.gate_masks(t[i0:i1].astype(np.int64), tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA).astype(np.int8)
        c, sg = rk.centre_sigma(t, p, TAU * 1000.0, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)
        for k, cell in enumerate(CELLS):
            fsig = dfl if cell["floor"] == "p15" else (0.0 if cell["floor"] == "none" else np.nan)
            rows, npl, norders, nrej = event_cell(t, p, c, sg, i0, i1, sel, cell, dfl, LAD, tick, carry[k], D, vf, bufs)
            if npl == 0:
                Wr.append([k, coin, D, wend, src, 5, 0, fsig, 0, int(nrej[0]), int(nrej[1])])
                continue
            n = len(rows)
            carry[k] = [x for x in carry[k] if x[2] > wend] + [(0 if r_[1] > 0 else 1, r_[4], r_[5]) for r_ in rows]
            Wr.append([k, coin, D, wend, src, 0, norders, fsig, n, int(nrej[0]), int(nrej[1])])
            if n:
                sdv = rows[:, 1]
                d_ = sdv * (rows[:, 10] - rows[:, 9])
                F.append(np.column_stack([np.full(n, k), np.full(n, coin), np.full(n, D), np.full(n, src), rows[:, 1], rows[:, 2], rows[:, 3], rows[:, 4], rows[:, 5], rows[:, 6], rows[:, 7], rows[:, 8], rows[:, 14], rows[:, 15],
                                          rows[:, 9], rows[:, 10], rows[:, 11], rows[:, 12], 100.0 * d_ / rows[:, 10], d_ / rows[:, 12], rows[:, 20], rows[:, 21], rows[:, 22], rows[:, 17], rows[:, 19], rows[:, 13]]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    return (grid_job if CLOCK == "grid" else event_job)(sym, coin, A, ev, rank_c, wins)


def warm_up():
    """Compile the kernels of the clock in the parent before the pool forks (one numba cache)."""
    rng = np.random.default_rng(1)
    n = 6000
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.float64) + 1.79e12
    p = 100.0 + np.cumsum(rng.normal(0, 0.02, n))
    if CLOCK == "event":
        c, sg = rk.centre_sigma(t, p, TAU * 1000.0, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)
        bufs = {"cap": 100, "out": np.zeros((64, 23)), "pl": alloc_pl(100, len(LAD)), "timeout": wo._prm()[1]}
        for cell in CELLS[:1] + [dict(W=10, floor=1.0, gate=("a", 0.2, 1)), dict(W=10, floor="p15", gate=("d", 10.0))]:
            event_cell(t, p, c, sg, n // 2, n - 100, np.ones(n - 100 - n // 2, np.int8), cell, 1.0, LAD, 0.01, [], 0.0, 0, bufs)


def build_jobs(attrs_path, events_path, watch_path, srcd):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("R2_ONLY", "").split(",")) - {""}
    jobs = []
    for c in np.unique(U[:, 0]).astype(int):
        sym = str(asyms[c])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        w = U[U[:, 0] == c]
        w = w[np.argsort(w[:, 1])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [1, 2, 3, 4]]))
    jobs.sort(key=lambda j: -len(j[5]))
    return jobs, asyms


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=2):
    assert LAT == 4.0, f"latency {LAT}"
    warm_up()
    jobs, asyms = build_jobs(attrs_path, events_path, watch_path, srcd)
    nwin = int(sum(len(j[5]) for j in jobs))
    print(f"clock {CLOCK}, tau {TAU} s, H {HOLD} s, latency {LAT} ms; windows {nwin} on {len(jobs)} coins; cells {[cell_name(c) for c in CELLS]}", flush=True)
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.get_context("fork").Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr) // len(CELLS)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("R2_TAG", CLOCK)
    np.savez_compressed(f"{outd}/run-{CLOCK}-{tag}.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), cfgs=np.array([cell_name(c) for c in CELLS]), syms=np.array([str(s) for s in asyms]), clock=np.array([CLOCK]), tau=np.array([TAU]), hold=np.array([HOLD]), phase=np.array([PHASE]))
    print(f"run: clock {CLOCK}, cells {len(CELLS)}, coins {len(jobs)}, windows {nwin}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    else:
        raise SystemExit(f"unknown command {cmd}")
