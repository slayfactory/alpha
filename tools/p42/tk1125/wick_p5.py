#!/usr/bin/env python3
"""TK-1125 round-2 P5: R5's stack stop cells on the fills of ONE base cell at ONE grid phase (the grid clock, month 14.10-13.11.2026). Run stage (tables: `wick_p4_agg.py`).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): R0's gate cell (approach share >= 0.33 on the E1 base) holds its tail across phases; R5's stop cells cut it further (critic round 2 §6 P5).

The fills are the engine's (one order per price across windows, no re-entry, the cap across windows, maker 1.4 bps = 0.014 %, taker 3.5 bps = 0.035 %, 4 ms); an exit does not move an entry: every stack cell walks the SAME fills of the base cell
(`wick_r5_kernel.stack_walk`, every open same-side fill of the coin in the window is one stack, as in `wick_r5.py`). The BASE is one of two engines, one per process:
  P5_ENGINE=r2   a cell of `wick_r2.py` ('W:floor:gate', e.g. '10:p15:a0.33@0') = `wick_r2_kernel.gen_candidates_r2` rows
  P5_ENGINE=r3   a cell of `wick_r3.py` ('share:cap:mode:re', e.g. '0.33:0:1:0' = R0's gate cell) = `wick_r3_kernel.gen_r3` rows, mapped to the candidate layout (the first 12 columns are the same; net / mfe / mae / how / t_out are re-ordered)
P5_CELL = the base cell string, P5_PHASE = the grid origin shift in ms (R2_PHASE / R3_PHASE of the engines), P5_STACK = comma list of R5 cell names (default `ctrl-live,stk-stopcap2,tog-stopcap2+takepx2`; names and parameters are `wick_r5.build_cells`'s),
P5_CAPS = csv (column `coin`, `capital`: the coin's one capital in $, the stop of x % of the capital reads it; a coin without a capital gets no capital stop).
`ctrl-live` has every parameter 0: it must reproduce the engine's own exit of every fill (t_out and net), the reconcile of the run (columns t_out0 / net0).
P5c (18.12): the walker gets what R5's engine gave it, past data only: (1) `natf` = the coin's NATR at the fill's decision second (`setups.coin_bars`: the mean true range of the 180 one-minute candles strictly BEFORE the minute of that second, a fraction of the price) for the NATR stop / take / risk-reward cells;
(2) the centre with memory tau (`wick_r5_kernel.centre_tau`: the causal filter of the base's own y and sigma with the gain 1 / tau) for the `stk-mem*` cells. Without them 13 of the 89 cells equalled `ctrl-live` (P5b). The other 76 cells read neither (the kernel reads `natf` only when stopnat / takenat > 0), the run proves it: `wick_p5c_check.py`.
Usage: P5_ENGINE=r2 P5_CELL=10:p15:a0.33@0 P5_PHASE=0 P5_TAG=ph0 python wick_p5.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

ENGINE = os.environ.get("P5_ENGINE", "r2")
PHASE = int(os.environ.get("P5_PHASE", "0"))
if ENGINE == "r2":
    os.environ["R2_PHASE"] = str(PHASE)
    os.environ.setdefault("R2_CLOCK", "grid")
    os.environ["R2_CELLS"] = os.environ.get("P5_CELL", "10:p15:a0.33@0")
else:
    os.environ["R3_PHASE"] = str(PHASE)
    os.environ["R3_CELLS"] = os.environ.get("P5_CELL", "0.33:0:1:0")

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_e1_kernel as ek
import wick_r5_kernel as k5
import wick_p3_kernel as pk                                    # the 1-s marks of P3: every open position marked at each 1-s close, the exit index of the walker
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

if ENGINE == "r2":
    import wick_r2 as wr                                      # first: it reads R2_CELLS at import (the base cell), `wick_r5` below resets the variable but finds the module already imported
    import wick_r2_kernel as k2
    LAT = wr.LAT
else:
    import wick_r3 as wr
    import wick_r3_kernel as rk
    LAT = wr.LATV
import wick_r5 as r5                                          # the stack cell parameters (`build_cells`); its own R2 import only sets wb.WINDOWS_S, which the r3 features do not depend on (feats[10], feats[60])

FCOLS = ("cfg", "coin", "D", "src", "rung", "sd", "ie", "t_in", "p_in", "kx", "t_out", "p_out", "how", "net", "mfe", "mae", "cut", "level", "centre", "unit", "sec", "t_out0", "net0", "how0", "nsame", "sigma", "kx0", "natf")
WCOLS = ("coin", "D", "wend", "src", "status", "n_act", "n_cand", "n_nonat")
MCOLS = ("cfg", "coin", "dd_mtm_usd", "dd_real_usd", "float_min_usd", "n_marks", "n_fills")      # per coin and stack cell: the largest drawdown of the MTM and of the realised equity on the SAME 1-s grid ($; the tables turn them into % of the coin's capital)
OFF = 172_800                                                # seconds kept before ms0 in a coin's series (a window's fills may start before the month)
STACK_DEFAULT = "ctrl-live,stk-stopcap2,tog-stopcap2+takepx2"
_ALL = {c["name"]: c for c in r5.build_cells() if c["kind"] == "stack"}
_NAMES = [x for x in os.environ.get("P5_STACK", STACK_DEFAULT).split(",") if x]
CELLS = [_ALL[n] for n in _NAMES]                             # the stack cells walked on the base fills
MS0 = wr.MS0
MS1 = wr.MS1
NS = int((MS1 - MS0) // 1000) + 2 * OFF


def natr_at(natr, w0, sec):
    """NATR (a fraction of the price) at each fill's decision second: second `sec` of the grid that starts at `w0` ms lies in the minute floor((w0 + sec x STEP - T0) / 60 000); `natr[m]` is the mean true range of the 180 candles BEFORE minute m
    (`setups.bar_events`), so nothing after the decision is read; nan for a minute outside the stored window or without 180 clean candles before it."""
    n = len(sec)
    if len(natr) == 0:
        return np.full(n, np.nan)
    usd = (w0 + np.asarray(sec, dtype=np.int64) * STEP).astype(np.float64)
    mi = ((usd - lv.T0_MS) // 60_000).astype(np.int64)
    okm = (mi >= 0) & (mi < len(natr))
    return np.ascontiguousarray(np.where(okm, natr[np.clip(mi, 0, len(natr) - 1)], np.nan), dtype=np.float64)


def load_caps():
    path = os.environ.get("P5_CAPS", "")
    if not path:
        return {}
    import pandas as pd
    b = pd.read_csv(path).set_index("coin")
    return {str(k): float(v) for k, v in b.capital.items()}


def base_rows(cw3):
    """gen_r3 output rows (NOUT = 20) -> the 18-column candidate layout of `wick_r2_kernel.CAND_COLS` (rung sd ie t_in p_in level centre sigma unit target sec kx t_out net mfe mae how p_out)."""
    n = len(cw3)
    cw = np.zeros((n, 18))
    cw[:, :12] = cw3[:, :12]
    cw[:, 12] = cw3[:, 12]
    cw[:, 13] = cw3[:, 14]
    cw[:, 14] = cw3[:, 15]
    cw[:, 15] = cw3[:, 16]
    cw[:, 16] = cw3[:, 13]
    cw[:, 17] = np.nan
    return cw


def coin_job(job):
    sym, coin, A, ev, rank_c, wins, caps = job
    import setups
    tape = wo.Tape(sym)
    nb = setups.coin_bars(sym)                                                 # (NATR over the 180 candles before each minute, events) or None
    natr = nb[0] if nb is not None else np.zeros(0, np.float32)
    tau_set = sorted({cl["tau"] for cl in CELLS if cl["tau"] > 0})              # the centre-memory cells (stk-mem*)
    cap_usd = float(caps.get(sym, 0.0))
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    cell = wr.CELLS[0]
    led_t, led_p, led_s, led_n = np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)
    cand = np.zeros((256, len(k2.CAND_COLS))) if ENGINE == "r2" else None
    out3 = np.zeros((16384, rk.NOUT)) if ENGINE == "r3" else None
    F, Wr = [], []
    ser_u = [np.zeros(NS) for _ in CELLS]
    ser_s = [np.zeros(NS) for _ in CELLS]
    nmarks = [0] * len(CELLS)
    nfill = [0] * len(CELLS)
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, src, 0, 0, 0, 0]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[4] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP + PHASE
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[4] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        n = len(t)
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
        wrow[5] = int(act.sum())
        if not act.any():
            wrow[4] = 5
            Wr.append(wrow)
            continue
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
        if ENGINE == "r2":
            W = cell["W"]
            lb, lu = wb.rung_arrays(dict(wr.S13, W=W), feats, y, c, sg)
            lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
            fl = cell["floor"]
            if fl == "p15":
                dfloor, gs = dfl, sg
            elif fl == "none":
                dfloor, gs = 0.0, sg
            else:
                dfloor, gs = 1.0, np.ascontiguousarray(fl / 100.0 * c)
            g = cell["gate"]
            dmaxv = g[1] if g[0] == "d" else 0.0
            act_c = act
            if g[0] == "a":
                a_, b_ = wr.SHP[g[2]]
                Rb = feats[b_][2]
                with np.errstate(invalid="ignore", divide="ignore"):
                    share = np.where(Rb > 0, feats[a_][2] / np.where(Rb > 0, Rb, 1.0), np.nan)
                    act_c = np.where(share >= g[1], act, 0).astype(act.dtype)
            if not act_c.any():
                wrow[4] = 5
                Wr.append(wrow)
                continue
            nrej = np.zeros(2, np.int64)
            nc = k2.gen_candidates_r2(t, p, i0, i1, w0, y, c, gs, lb, lu, dfloor, dmaxv, act_c, send, smin, smax, wr.LAD, tick, LAT, led_t, led_p, led_s, led_n, cand, nrej)
            if nc > len(cand):
                raise RuntimeError(f"candidate buffer overflow {nc}")
            cw = cand[:nc].copy()
        else:
            lb, lu = wb.rung_arrays(wr.S13, feats, y, c, sg)
            lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
            r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
            r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
            nrej = np.zeros(4, np.int64)
            nc = rk.gen_r3(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, wr.LAD, tick, LAT, 0.25, 600_000.0, led_t, led_p, led_s, led_n, r10a, r60a, float(cell[0]), int(cell[1]), int(cell[2]), int(cell[3]), out3, nrej)
            if nc > out3.shape[0]:
                raise RuntimeError(f"fill buffer overflow {nc}")
            cw = base_rows(out3[:nc].copy())
        wrow[6] = int(nc)
        Wr.append(wrow)
        if nc == 0:
            continue
        o = np.argsort(cw[:, 2], kind="stable")
        cw = np.ascontiguousarray(cw[o])
        sdv = cw[:, 1]
        nsame = np.zeros(nc)
        for i in range(nc):                                                      # same-side fills of the window open at the entry under the base exit (the base stack depth)
            nsame[i] = float(((cw[:i, 1] == sdv[i]) & (cw[:i, 12] > cw[i, 3])).sum())
        natf = natr_at(natr, w0, cw[:, 10])
        wrow[7] = int(np.isnan(natf).sum())
        taus = {tau: np.ascontiguousarray(k5.centre_tau(y, sg, 1.0 / tau)) for tau in tau_set}
        for i, cl in enumerate(CELLS):
            X = np.zeros((nc, 8))
            if cl["tau"] > 0:
                k5.stack_walk(t, p, n, tick, LAT, taus[cl["tau"]], False, w0, cw, nc, natf, cap_usd, cl["par"], X)
            else:
                k5.stack_walk(t, p, n, tick, LAT, c, True, w0, cw, nc, natf, cap_usd, cl["par"], X)
            fmin = np.empty(nc)
            nmarks[i] += pk.mtm_add(t, p, float(MS0), OFF, cw[:, 2].astype(np.int64), X[:, 0].astype(np.int64), cw[:, 1].astype(np.float64), cw[:, 4].astype(np.float64), X[:, 4].astype(np.float64), ser_u[i], ser_s[i], fmin)
            nfill[i] += nc
            F.append(np.column_stack([np.full(nc, i), np.full(nc, coin), np.full(nc, D), np.full(nc, src), cw[:, 0], cw[:, 1], cw[:, 2], cw[:, 3], cw[:, 4], X[:, 0], X[:, 1], X[:, 2], X[:, 3], X[:, 4], X[:, 5], X[:, 6], X[:, 7],
                                      cw[:, 5], cw[:, 6], cw[:, 8], cw[:, 10], cw[:, 12], cw[:, 13], cw[:, 16], nsame, cw[:, 7], cw[:, 11], natf]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    M = []
    for i in range(len(CELLS)):
        real = np.cumsum(ser_s[i])
        dm = pk.drawdown(real + ser_u[i])[0]
        dr = pk.drawdown(real)[0]
        M.append([i, coin, dm, dr, float(ser_u[i].min()), nmarks[i], nfill[i]])
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback, np.array(M, dtype=np.float64).reshape(-1, len(MCOLS))


def build_jobs(attrs_path, events_path, watch_path, srcd):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("P5_ONLY", "").split(",")) - {""}
    caps = load_caps()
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
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [1, 2, 3, 4]], caps))
    jobs.sort(key=lambda j: -len(j[5]))
    return jobs, asyms


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=1):
    assert LAT == 4.0, f"latency {LAT}"
    jobs, asyms = build_jobs(attrs_path, events_path, watch_path, srcd)
    nwin = int(sum(len(j[5]) for j in jobs))
    cellname = wr.cell_name(wr.CELLS[0])
    print(f"P5: engine {ENGINE}, base cell {cellname}, phase +{PHASE} ms, windows {nwin} on {len(jobs)} coins, stack cells {[c['name'] for c in CELLS]}", flush=True)
    t0 = time.time()
    Fs, Ws, Ms, fb = [], [], [], 0
    with mp.get_context("fork").Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f, Mr) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            Ms.append(Mr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fill rows {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    Mm = np.concatenate(Ms) if Ms else np.zeros((0, len(MCOLS)))
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("P5_TAG", f"ph{PHASE}")
    np.savez_compressed(f"{outd}/run-{ENGINE}-{tag}.npz", F=F, W=Wr, M=Mm, fcols=np.array(FCOLS), wcols=np.array(WCOLS), mcols=np.array(MCOLS), cfgs=np.array([c["name"] for c in CELLS]), syms=np.array([str(s) for s in asyms]),
                        base=np.array([f"{ENGINE}:{cellname}"]), phase=np.array([PHASE]))
    print(f"run {tag}: base {ENGINE}:{cellname}, stack cells {len(CELLS)}, coins {len(jobs)}, windows {nwin}, fill rows {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


def warm_up():
    """Compile the walker before the pool forks (one numba cache)."""
    rng = np.random.default_rng(1)
    n = 3000
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.int64) + 1_790_000_000_000
    p = 100.0 + np.cumsum(rng.normal(0, 0.02, n))
    cand = np.zeros((2, 18))
    cand[0, :] = [0, 1, 100, t[100], p[100], p[100], p[100] + 0.5, 0.1, 0.1, p[100] + 0.5, 5, 0, 0, 0, 0, 0, 0, 0]
    cand[1, :] = cand[0]
    cand[1, 2] = 200
    cand[1, 3] = t[200]
    gc = np.full(int((t[-1] - t[0]) // 1000) + 10, p[0])
    X = np.zeros((2, 8))
    for cl in CELLS:
        k5.stack_walk(t, p, n, 0.01, 4.0, gc, True, int(t[0]), cand, 2, np.full(2, np.nan), 1000.0, cl["par"], X)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        warm_up()
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 1)
    else:
        raise SystemExit(f"unknown command {cmd}")
