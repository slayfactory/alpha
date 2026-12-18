#!/usr/bin/env python3
"""TK-1125 R1: the h6c ladder on event clocks (no 1-s grid), per coin, month 14.10-13.11.2026. Run stage (tables: `wick_r1_agg.py`).
Owner: «почему не по ивентам?» · «почему 10 секунд? что за магические числа?» · «все нужно в ПРОЦЕНТАХ!» · «а нужно чтобы он не денег добавил а идиотизма сократил»
Thesis: an event clock (centre updated on every print, gate on a sliding window at every print) removes the grid-phase noise band and lowers the largest drawdown while keeping >= 90 % of the ex-UAI money (critic record §4 R1).

The windows, the selector, the coin's own floor, the ladder multiples, the tape slice, the one-price ledger across the windows, no re-entry and the target guard are those of `wick_p1a.py` / `wick_e1.py` (the same 1 835 armed windows of the month); only the clocks are `wick_r1_kernel.py`.
A CELL = (tau s, hold H s, tape shift ms, anchor ms): tau = the memory of the centre, H = the time a placed ladder is held, the tape shift = every print time + shift ms (the tape-shift test: no grid, so nothing changes), the anchor = the first
decision of every window is not before D + anchor ms (the placement chain starts later). Cells are given in env R1_CELLS = "tau:H[:shift[:anchor]],..." (default: the 12 cells of the record).
Usage: R1_CELLS=... R1_TAG=grid python wick_r1.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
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
import wick_h6 as h6
import wick_r1_kernel as rk
from coin_fit import AI, MINKNOWN, WARM, known_mask, ladder_of, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
LAT = float(wb.LAT)
FCOLS = ("cfg", "coin", "D", "src", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit", "t_place", "mfe", "mae", "t_res", "nmsg", "hold_s", "nmsg_1s")
WCOLS = ("cfg", "coin", "D", "wend", "src", "status", "n_place", "floor", "n_fills", "n_rej_price", "n_rej_target")
# status: 0 ran, 1 tape missing, 2 tape short, 4 fewer than MINKNOWN earlier wicks, 5 no placement
DEFAULT_CELLS = [(tau, h, 0, 0) for tau in (5.0, 20.0, 40.0) for h in (0.5, 1.0, 2.0, 4.0)]


def parse_cells(s):
    if not s:
        return list(DEFAULT_CELLS)
    out = []
    for x in s.split(","):
        a = x.split(":")
        out.append((float(a[0]), float(a[1]), int(a[2]) if len(a) > 2 else 0, int(a[3]) if len(a) > 3 else 0))
    return out


CELLS = parse_cells(os.environ.get("R1_CELLS", ""))


def cell_name(c):
    s = f"tau{c[0]:g}s-H{c[1]:g}s"
    if c[2]:
        s += f"-shift{c[2]}"
    if c[3]:
        s += f"-anchor{c[3]}"
    return s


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


def run_cell(tt, p, c, sg, i0, i1, sel, tau_ms, hold_ms, lad, tick, dfl, prm, carry_k, D, vid, bufs):
    """One cell over one window -> (rows (n, 20), n placements, n_rej array)."""
    nr = len(lad)
    cap = bufs["cap"]
    while True:
        pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit = bufs["pl"]
        npl = rk.place_pass(tt, p, c, sg, i0, i1, sel, hold_ms, LAT, rk.GATE_K, lad, tick, dfl, rk.RANGE_WIN, rk.LEG_WIN, pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit)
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
    n = rk.machines_r1(tt, p, c, tau_ms, i0, i1, npl, pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit, hold_ms, nr, tick, LAT, float(prm[1]), vid, lg_t, lg_p, lg_n, out, 0, nrej)
    if n > out.shape[0]:
        raise RuntimeError(f"row buffer overflow {n}")
    return out[:n].copy(), npl, nrej


def alloc_pl(cap, nr):
    return (np.zeros(cap, np.int64), np.zeros(cap, np.int64), np.zeros(cap), np.zeros(cap), np.zeros(cap), np.zeros((cap, 2 * nr)), np.zeros(cap), np.zeros(cap), np.zeros(cap))


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    prm = wo._prm()
    bufs = {"cap": 20_000, "out": np.zeros((4 * len(LAD), 20)), "pl": alloc_pl(20_000, len(LAD))}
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
        sel_all = lv.gate_masks(t[i0:i1].astype(np.int64), tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA).astype(np.int8)
        cache = {}
        for k, (tau, hold, shift, anchor) in enumerate(CELLS):
            key = (tau, shift)
            tt = t + float(shift)
            if key not in cache:
                if len(cache) >= 4:
                    cache.clear()
                cache[key] = rk.centre_sigma(tt, p, tau * 1000.0, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)
            c, sg = cache[key]
            sel = sel_all
            if anchor:
                sel = sel_all.copy()
                sel[t[i0:i1] < D + anchor] = 0
            rows, npl, nrej = run_cell(tt, p, c, sg, i0, i1, sel, tau * 1000.0, hold * 1000.0, LAD, tick, dfl, prm, carry[k], D + shift, vf, bufs)
            if npl == 0:
                Wr.append([k, coin, D, wend, src, 5, 0, dfl, 0, int(nrej[0]), int(nrej[1])])
                continue
            n = len(rows)
            carry[k] = [x for x in carry[k] if x[2] > wend + shift] + [(0 if r_[1] > 0 else 1, r_[4], r_[5]) for r_ in rows]
            Wr.append([k, coin, D, wend, src, 0, npl, dfl, n, int(nrej[0]), int(nrej[1])])
            if n:
                rows[:, 3] -= shift                                 # the tape-shift test reports the times back on the original axis
                rows[:, 5] -= shift
                rows[:, 13] -= shift
                rows[:, 16] -= shift
                F.append(np.column_stack([np.full(n, k), np.full(n, coin), np.full(n, D), np.full(n, src), rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def warm_up():
    """Compile every kernel in the parent before the pool forks (one numba cache)."""
    rng = np.random.default_rng(1)
    n = 6000
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.float64) + 1.79e12
    p = 100.0 + np.cumsum(rng.normal(0, 0.02, n))
    c, sg = rk.centre_sigma(t, p, 20_000.0, rk.CLIP, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)
    bufs = {"cap": 100, "out": np.zeros((64, 20)), "pl": alloc_pl(100, len(LAD))}
    run_cell(t, p, c, sg, n // 2, n - 100, np.ones(n - 100 - n // 2, np.int8), 20_000.0, 1000.0, LAD, 0.01, 1.0, wo._prm(), [], 0.0, 0, bufs)


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=2):
    warm_up()
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("R1_ONLY", "").split(",")) - {""}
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
    with mp.get_context("fork").Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr) // len(CELLS)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("R1_TAG", "grid")
    np.savez_compressed(f"{outd}/run-{tag}.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), cfgs=np.array([cell_name(c) for c in CELLS]), cells=np.array(CELLS, dtype=np.float64), syms=np.array([str(s) for s in asyms]))
    print(f"run: cells {[cell_name(c) for c in CELLS]}, coins {len(jobs)}, windows {len(Wr) // len(CELLS)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    else:
        raise SystemExit(f"unknown command {cmd}")
