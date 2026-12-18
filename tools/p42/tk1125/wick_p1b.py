#!/usr/bin/env python3
"""TK-1125 P1b: why a 10-s leg window and why the 15th percentile floor? A sweep of both, per coin, on plain h6c. Run stage.
Owner: «десятый объём самый большой размах понятно. почему 10 секунд? что за магические числа?» · «нижняя граница. почему 15 процентиль? почему именно 15 и вообще процентиль?» · «супер быстро?» · «причем тут 9 месяцев если я говорил вообще про один?»
Thesis: the 10-s leg window and the p15 floor are not magic: per coin, the result sits on a plateau around them, or a floor in V units does as well without a quantile.
Spec: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md` section 7, run 6.

The base is plain h6c (`wick_h6c.py` setting 13: the leg-speed ladder j x V_W beyond the W-s extreme, 10 rungs a side, gate 1-s range >= 1.5 sigma, maker at the live centre, 500 $, 4 ms, the coin's own floor p15 of its earlier-wick depth in sigma)
on EVERY armed window (the stored 5 713 of `frozen.npz` plus the 5 976 the base rule stood aside from in `skipped.npz`, K1's union, entry mode forced to the maker; no cap, no stand-aside) with the two rules the owner closed:
ONE ORDER PER PRICE (across the coin's windows: the ledger of the positions of the earlier windows still open) and NO RE-ENTRY (a rung fills at most once per window) = `wick_p1b_kernel.machines_p1a` with gprice = 1, reentry = 0, the SAME base as P1a
(so that P1a's noise band applies to it). Nothing but the one parameter changes between the variants of an axis:
  leg window W = 3 / 5 / 10 / 20 / 30 / 60 s  (the extreme ext_W and the speed V_W of the rungs; the floor stays the coin's p15)
  floor       = the coin's own quantile q of its earlier-wick depth, sigma: q 0 (the shallowest wick) / 5 / 15 / 30 / 50 (W = 10 s)
              = k x V_W below the live centre, k = 1 / 2 / 4 (W = 10 s; no history: the leg's own unit; run as dfloor = 1 and the per-second `gs` = k x V_W, the kernel multiplies the two)
              = none (dfloor 0; the end of the quantile curve, extra: the h6n layer of the earlier runs).
Variant 14 = `wick_burst_kernel.machines4` as K1 ran it (re-entry, doubles, no ledger): the reconcile to the stored 2 717 fills of h6c-all, not a point of the sweep.
Month 14.10 .. 13.11.2026 by entry instant in UTC, as N1 / N2 / K1 / P1a (the bounds of the family; times in the tables are GMT+4): the windows that overlap it are run (an entry lies inside its window), P1B_WHOLE=1 runs the whole sample. Seen days only, a description, nothing registered.
  [P1B_WHOLE=1 ONLY_SYMS=A,B] PYTHONPATH=<code> python wick_p1b.py run <attrs> <events> <watch> <srcdir (frozen.npz, skipped.npz)> <out dir> [nproc]   |   python wick_p1b.py agg <out dir> <kb dir> [<K1 run.npz> | - [<noise-band.csv>]]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import wick_only as wo
import wick_burst as wb

WINDOWS = (3, 5, 10, 20, 30, 60)
wb.WINDOWS_S = WINDOWS                                            # burst_features reads the module constant at call time (default (10, 60)); set before the pool forks

import levers as lv
import wick_h6 as h6
import wick_burst_kernel as bk
import wick_p1b_kernel as pk
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

CAP = 100_000
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
MAKER = 0                                                         # the forced entry mode (wick_only.VARIANT: mode 0 = resting maker, 1 = reaction)
TZ4 = 4 * 3600 * 1000
MS0 = 1_791_936_000_000                                           # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                           # 2026-11-14 00:00 UTC (exclusive)

# (variant id, label, axis, window s, floor kind, floor value): kind q = the coin's quantile in sigma, v = k x V_W, none = no floor
VAR = (
    (0, "W10 p15 (base)", "base", 10, "q", 15.0),
    (1, "W3", "window", 3, "q", 15.0), (2, "W5", "window", 5, "q", 15.0), (3, "W20", "window", 20, "q", 15.0), (4, "W30", "window", 30, "q", 15.0), (5, "W60", "window", 60, "q", 15.0),
    (6, "q0", "floor", 10, "q", 0.0), (7, "q5", "floor", 10, "q", 5.0), (8, "q30", "floor", 10, "q", 30.0), (9, "q50", "floor", 10, "q", 50.0),
    (10, "1V", "floor", 10, "v", 1.0), (11, "2V", "floor", 10, "v", 2.0), (12, "4V", "floor", 10, "v", 4.0),
    (13, "nofloor", "floor", 10, "none", 0.0),
    (14, "h6c as K1 (re-entry, doubles)", "reconcile", 10, "q", 15.0),
)
SETTING = {v[0]: 400 + v[0] for v in VAR}
NAMES = {v[0]: v[1] for v in VAR}
FCOLS = wb.FCOLS3 + ("rule", "mfe", "mae", "t_res", "nmsg")
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "status", "tape_end_ms", "src", "variant", "fills", "floor_sig", "n_ref_price")
# status: 0 ran, 1 tape missing, 2 tape short, 4 fewer than MINKNOWN earlier wicks, 5 no armed second


def floor_args(kind, val, depth_known, lu, sg):
    """-> (dfloor, gs, the floor in sigma for the log) of a variant: the kernel refuses a rung whose depth below the live centre is under dfloor x gs[s]. q: the coin's quantile (sigma) x the live sigma; v: 1 x (k x V_W of the second); none: 0."""
    if kind == "q":
        f = float(wb.coin_floor(depth_known, val))
        return f, sg, f
    if kind == "v":
        return 1.0, np.ascontiguousarray(val * lu[0]), np.nan
    return 0.0, sg, 0.0


def ledger_arrays(carry, D):
    """(lg_t, lg_p, lg_n) of the coin's earlier positions still open at D (the P1a ledger): carry = list of (side index, entry price, exit time)."""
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
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    prm = wo._prm()
    prm[lv.P_LAT] = float(wb.LAT)
    buf = np.zeros((CAP, 13))
    out = np.zeros((CAP, 18))
    carry = {v[0]: [] for v in VAR}
    F, Wr = [], []
    NOFF = [-1, 0, np.nan, 0]                                       # variant, fills, floor_sig, refusals
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan, src]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[6] = 4
            Wr.append(wrow + NOFF)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[6] = 1 if not ok else 2
            Wr.append(wrow + NOFF)
            continue
        wrow[7] = float(t[-1])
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
        wrow[5] = int(sel.sum())
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), wb.LAT, ns1)
        name, w, k = S13["gate"]
        act = wo.gate_mask(sel, r1 if w == 1 else r10, sg, k)
        if not act.any():
            wrow[6] = 5
            Wr.append(wrow + NOFF)
            continue
        rungs = {}
        for var, label, axis, W, kind, val in VAR:
            if W not in rungs:
                lb, lu = wb.rung_arrays(dict(S13, W=W), feats, y, c, sg)
                rungs[W] = (np.ascontiguousarray(lb), np.ascontiguousarray(lu))
            lb, lu = rungs[W]
            dfl, gs, fsig = floor_args(kind, val, depth[kn], lu, sg)
            nrej = np.zeros(1, np.int64)
            if axis == "reconcile":                                 # K1's kernel as it was: re-entry, doubles, no ledger (13 columns; mfe / mae / t_res / nmsg are not in it)
                nofade = np.full(ns1, np.nan)
                n = bk.machines4(t, p, i0, i1, w0, y, c, gs, lb, lu, dfl, act, send, smin, smax, LAD, tick, MAKER, 1.0, vf, prm, nofade, nofade, buf, 0)
                if n > CAP:
                    raise RuntimeError(f"row buffer overflow {n}")
                rows = np.full((n, 18), np.nan)
                rows[:, :13] = buf[:n]
            else:
                lg_t, lg_p, lg_n = ledger_arrays(carry[var], D)
                n = pk.machines_p1a(t, p, i0, i1, w0, y, c, gs, lb, lu, dfl, act, send, smin, smax, LAD, tick, MAKER, 1.0, vf, prm, 1, 0, lg_t, lg_p, lg_n, out, 0, nrej)
                if n > CAP:
                    raise RuntimeError(f"row buffer overflow {n}")
                rows = out[:n].copy()
                carry[var] = [x for x in carry[var] if x[2] > wend] + [(0 if r_[1] > 0 else 1, r_[4], r_[5]) for r_ in rows]
            Wr.append(wrow + [var, n, fsig, int(nrej[0])])
            if n:
                F.append(np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[var]), rows[:, 0], rows[:, 1], rows[:, 2], LAD[rows[:, 2].astype(int)], rows[:, 3:18]]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=2):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]                       # columns [?, coin, D, wend, vf, nk]
    sk = np.load(f"{srcd}/skipped.npz")
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]), np.column_stack([sk["Wf"][:, 1], sk["Wf"][:, 2], sk["Wf"][:, 3], sk["Wf"][:, 4], 1 + sk["why"].astype(int)])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"          # [coin, D, wend, vf, src]; src 0 = stored, 1 = the base rule stood aside, 2 = not decided
    whole = os.environ.get("P1B_WHOLE") == "1"
    if not whole:
        U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]                   # the window [D, wend] overlaps the month
    only = set(os.environ.get("ONLY_SYMS", "").split(",")) - {""}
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
    nwin = int(sum(len(j[5]) for j in jobs))
    print(f"latency: cf.LAT {cf.LAT}, wo.LAT {wo.LAT}, wb.LAT {wb.LAT}; windows {nwin} (src 0 / 1 / 2: {[int((U[:, 4] == s).sum()) for s in (0, 1, 2)]}) on {len(jobs)} coins (month {'OFF: whole sample' if whole else 'only'}); leg windows {wb.WINDOWS_S}", flush=True)
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr) // len(VAR)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), names=np.array([NAMES[v[0]] for v in VAR]), vids=np.array([v[0] for v in VAR]), syms=np.array([str(s) for s in asyms]), lat=np.array([wb.LAT]))
    print(f"run: coins {len(jobs)}, windows {nwin}, fills {len(F)}, decoder fallbacks {fb}, latency {wb.LAT} ms, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    elif cmd == "agg":
        import wick_p1b_agg
        wick_p1b_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
