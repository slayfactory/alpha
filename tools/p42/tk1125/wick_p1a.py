#!/usr/bin/env python3
"""TK-1125 P1a: the phase and the step of the decision grid on h6c, per coin, month 14.10-13.11.2026. Run stage (tables: `wick_p1a_agg.py`).
Owner: «по калману и шагу сказать нечего кроме того что не великоват ли шаг» · «от секунды до секунды это что значит? почему не по ивентам?» · «супер быстро?» · «причем тут 9 месяцев если я говорил вообще про один?»
Thesis: the grid phase sets the per-coin noise band, and the 1-s grid step is not on an edge: 250 ms / 500 ms / 2 s stay inside that band on most coins.

Base = h6c (setting 13 of `wick_h6.py`: leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor, gate 1-s range >= 1.5 sigma, exit at the live centre, 500 $, 4 ms) on EVERY armed window of the month (the 5 713 stored + 5 976 the base rule did not keep, as K1 / E1;
windows overlapping 14.10 00:00 .. 14.11 00:00 UTC, fills cut by the entry instant), maker entries only, ONE ORDER PER PRICE (`wick_p1a_kernel`, across the coin's windows) and NO RE-ENTRY (a rung fills at most once per window). No cap, no stand-aside.
Every variant is one config of the same code; the process runs ONE step (env P1A_STEP, ms: the compile-time STEP of every kernel, so one numba cache dir per step) and loops over the configs of that step:
  step 1000: phase +0 / +250 / +500 / +750 ms (the grid origin w0 + phase; the gain 0.05 a step)
  step 250 / 500 / 2000: phase 0, the Kalman gain RESCALED to the 1-s time constant (kg = 1 - 0.95^(step / 1000)) and UNSCALED (kg = 0.05 a step)
What changes with the step: the grid (the centre, sigma, the level of a rung, the live centre target: all re-decided every step), the range of the last step (the gate), V_10 (the largest STEP range inside the last 10 s). What stays in seconds: the 10-s extreme window, sigma's history 1 800 s,
the 300-s warm-up, the 10-s recomputation of sigma, the 4-sigma clip, the 2-bps sigma floor, the 4-ms latency.
Reference configs at step 1000 / phase 0 only: REC = `wick_burst_kernel.machines4` as K1 (re-entry, no guard: the reconcile to the 2 717 fills of h6c-all) and ONE-PRICE+RE-ENTRY (what the no-re-entry rule removes).
Usage: P1A_STEP=1000 python wick_p1a.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
STEP = int(os.environ.get("P1A_STEP", "1000"))
import coin_fit as cf
if cf.STEP != STEP:
    cf.STEP = STEP                                            # BEFORE the kernels import STEP (numba freezes it): nothing else of the package may have been imported yet
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_burst_kernel as bk
import wick_h6 as h6
import wick_p1a_kernel as pk
from coin_fit import AI, MINKNOWN, WARM, known_mask, ladder_of, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
KG0 = cf.KG
NW_S, SMIN_S, REC_S, WIN_S = 1800, 300, 10, 10                # seconds: sigma history, warm-up, recomputation, the burst window
FCOLS = ("cfg", "coin", "D", "src", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit", "rule", "mfe", "mae", "t_res", "nmsg")
WCOLS = ("cfg", "coin", "D", "wend", "src", "status", "n_act", "floor", "n_fills", "n_rej_price")
# status: 0 ran, 1 tape missing, 2 tape short, 4 fewer than MINKNOWN earlier wicks, 5 no armed second


def kg_of(step, scaled):
    """The gain a step: the 1-s gain 0.05 made to the same time constant, 1 - (1 - 0.05)^(step / 1000); unscaled = 0.05 a step. At step 1000 both are exactly 0.05."""
    if step == 1000 or not scaled:
        return KG0
    return 1.0 - (1.0 - KG0) ** (step / 1000.0)


def build_configs(step):
    """[(name, phase ms, scaled, kind)]: kind 'p' = ONE PRICE + NO RE-ENTRY (the variants), 'rec' = machines4 as K1, 'pre' = one price with re-entry (reference)."""
    if step == 1000:
        cfgs = [(f"step1000-phase+{ph}", ph, True, "p") for ph in (0, 250, 500, 750)]
        cfgs += [("ref-h6c-all-machines4", 0, True, "rec"), ("ref-one-price-reentry", 0, True, "pre")]
        return cfgs
    return [(f"step{step}-scaled", 0, True, "p"), (f"step{step}-unscaled", 0, False, "p")]


CFGS = build_configs(STEP)


def burst_features_p(t, p, w0, ns1, y, c, wsteps):
    """`wick_burst.burst_features` for the one window W = 10 s, the window counted in steps: dict {10: (low, high, R, V)}; V = the largest range of ONE STEP inside the window. Prints before the step only."""
    _, lo, hi = lv.second_arrays(t, p, float(w0), 0.0, ns1)
    has = np.isfinite(lo)
    lo_p = np.full(ns1, np.inf)
    hi_p = np.full(ns1, -np.inf)
    lo_p[1:] = np.where(has[:-1], lo[:-1], np.inf)
    hi_p[1:] = np.where(has[:-1], hi[:-1], -np.inf)
    r_p = np.where(np.isfinite(lo_p), hi_p - lo_p, 0.0)
    yy = y[:ns1]
    low = np.minimum(wb._roll(lo_p, wsteps, np.min, np.inf), yy)
    high = np.maximum(wb._roll(hi_p, wsteps, np.max, -np.inf), yy)
    return {10: (low, high, high - low, wb._roll(r_p, wsteps, np.max, 0.0))}


def check_steps():
    """Every module that froze STEP at import must hold the step of this process."""
    for m in (cf, lv, wo, bk, pk):
        assert m.STEP == STEP, (m.__name__, m.STEP, STEP)
    import wick_k8_kernel, wick_h9_kernel, wick_kernel
    for m in (wick_k8_kernel, wick_h9_kernel, wick_kernel):
        assert m.STEP == STEP, (m.__name__, m.STEP, STEP)


def ledger_arrays(carry, D):
    """(lg_t, lg_p, lg_n) of the coin's earlier positions still open at D: carry = list of (side index, entry price, exit time)."""
    lg_t = np.zeros((2, pk.KMAX))
    lg_p = np.zeros((2, pk.KMAX))
    lg_n = np.zeros(2, np.int64)
    for sdi, pin, tout in carry:
        if tout > D and lg_n[sdi] < pk.KMAX:
            lg_t[sdi, lg_n[sdi]] = tout
            lg_p[sdi, lg_n[sdi]] = pin
            lg_n[sdi] += 1
    return lg_t, lg_p, lg_n


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    check_steps()
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    prm = wo._prm()
    buf = np.zeros((wb.CAP, 13))
    out = np.zeros((wb.CAP, 18))
    nw, smin_, rec_, wst = NW_S * 1000 // STEP, SMIN_S * 1000 // STEP, max(1, REC_S * 1000 // STEP), WIN_S * 1000 // STEP
    carry = {k: [] for k in range(len(CFGS))}
    F, Wr = [], []
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            Wr.extend([[k, coin, D, wend, src, 4, 0, np.nan, 0, 0] for k in range(len(CFGS))])
            continue
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            Wr.extend([[k, coin, D, wend, src, 1 if not ok else 2, 0, np.nan, 0, 0] for k in range(len(CFGS))])
            continue
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        dfl = float(wb.coin_floor(depth[kn]))
        for k, (name, phase, scaled, kind) in enumerate(CFGS):
            w0 = ((int(D - WARM)) // STEP) * STEP + phase
            ns = (int(t[-1]) - w0) // STEP + 1
            y, c, sg = pk.grid_filter_p(t, p, w0, ns, STEP, kg_of(STEP, scaled), cf.CL, nw, smin_, rec_)
            us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
            lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
            sel = np.zeros(ns + 1, np.int8)
            sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA)
            r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
            act = wo.gate_mask(sel, r1, sg, 1.5)
            if not act.any():
                Wr.append([k, coin, D, wend, src, 5, 0, dfl, 0, 0])
                continue
            feats = burst_features_p(t, p, w0, ns + 1, y, c, wst)
            lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
            lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
            ns1 = len(c)
            send, smn, smx = lv.second_arrays(t, p, float(w0), wb.LAT, ns1)
            nrej = np.zeros(1, np.int64)
            if kind == "rec":
                nofade = np.full(ns1, np.nan)
                n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smn, smx, LAD, tick, 0, 1.0, vf, prm, nofade, nofade, buf, 0)
                if n > wb.CAP:
                    raise RuntimeError(f"row buffer overflow {n}")
                rows = np.zeros((n, 18))
                rows[:, :13] = buf[:n]
            else:
                lg_t, lg_p, lg_n = ledger_arrays(carry[k], D)
                n = pk.machines_p1a(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smn, smx, LAD, tick, 0, 1.0, vf, prm, 1, 1 if kind == "pre" else 0, lg_t, lg_p, lg_n, out, 0, nrej)
                if n > wb.CAP:
                    raise RuntimeError(f"row buffer overflow {n}")
                rows = out[:n].copy()
                carry[k] = [x for x in carry[k] if x[2] > wend] + [(0 if r_[1] > 0 else 1, r_[4], r_[5]) for r_ in rows]
            Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, int(n), int(nrej[0])])
            if n:
                F.append(np.column_stack([np.full(n, k), np.full(n, coin), np.full(n, D), np.full(n, src), rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=2):
    check_steps()
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("P1A_ONLY", "").split(",")) - {""}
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
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr) // len(CFGS)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/run-step{STEP}.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), cfgs=np.array([c[0] for c in CFGS]), kinds=np.array([c[3] for c in CFGS]),
                        phases=np.array([c[1] for c in CFGS]), scaled=np.array([c[2] for c in CFGS]), step=np.array([STEP]), kg=np.array([kg_of(STEP, c[2]) for c in CFGS]), syms=np.array([str(s) for s in asyms]))
    print(f"run: step {STEP} ms, configs {[c[0] for c in CFGS]}, coins {len(jobs)}, windows {len(Wr) // len(CFGS)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    else:
        raise SystemExit(f"unknown command {cmd}")
