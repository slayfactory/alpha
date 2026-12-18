#!/usr/bin/env python3
"""TK-1125 N2: the guards of N1 redone in the coin's own unit V, after the turbo-critic of N1 (`docs/research/reviews/tk1125-turbo-critic-2026-12-18-n1.md`) and the owner's new rules: ONE ORDER PER PRICE always on, NO RE-ENTRY of a freed rung, latency 4 ms and 2 ms. Run stage.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «почему некоторые сделки задвоены некоторые затроены?» · «причем тут 9 месяцев если я говорил вообще про один?» ·
«одна заявка на цену - это про дубли чтоли? ну да одна заявка на цену это бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «задержку я сказал титровать до 2 мс» · «стопа и таймаута нет - что стопа нет это прикол конечно» ·
«если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?»
Thesis (brief): the nonsense can be cut by guards that fire only on nonsense, so the good coins (AIN, BULLA, AGT, IRYS) keep their result, unlike N1's four guards.
Same windows, selector, gate, floor, tape and ladder as K8 / N1; the kernel is `wick_n2_kernel.machines_n2`. Setting ids written to the fills: 300 + variant. Seen days only (2025-12-12 .. 2026-11-13), a description, nothing registered.
  [N2_LAT=2] PYTHONPATH=<code> python wick_n2.py run <attrs> <events> <watch> <out dir (frozen.npz)> [nproc]   |   python wick_n2.py agg <out dir> <kb dir> <ref dir>
N2_LAT (ms, default 4) sets the latency of the whole chain (grid, decision, entry, exit); run it with its own NUMBA_CACHE_DIR (numba freezes module constants into the cached code).
N2_XW (default 1): the cap, the one price and the clock count the positions of the coin's EARLIER windows that are still open at the fill instant (the windows of a coin run in time order, one carry per variant); N2_XW=0 = every window alone, the first N2 run (kept to reproduce it).
Verifier RETURN on the first run: «cap 1 holds only inside one 2 h window, so wk-n2 has 2 doubled positions in 282 fills (AIN 06.11 04:53, ICNT 07.11 11:22); cap 2 exceeds its limit 4 times»."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import wick_only as wo
import wick_burst as wb

LATV = os.environ.get("N2_LAT")
if LATV:                                                          # before any numba function is compiled (the module constants are baked into the compiled code)
    cf.LAT = int(LATV)
    wo.LAT = float(LATV)
    wb.LAT = float(LATV)

import levers as lv
import wick_h6 as h6
import wick_n2_kernel as n2k
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

XW = os.environ.get("N2_XW", "1") != "0"
CAP = 100_000
S13 = h6.S13
G_CAP, G_DUP, G_GATE, G_LEG, G_STK, G_STALE, G_BE = n2k.G_CAP, n2k.G_DUP, n2k.G_GATE, n2k.G_LEG, n2k.G_STK, n2k.G_STALE, n2k.G_BE
DUP = G_DUP


def pv(cap=0, gate=0.0, leg=0.0, stopk=0.0, rearm=1.0, clock_s=0.0, tout_s=0.0, nore=1):
    """the parameter vector of a variant (gcap, gate V, leg V, stopk V, rearm V, clock ms, tout ms, norearm)."""
    return np.array([cap, gate, leg, stopk, rearm, clock_s * 1000.0, tout_s * 1000.0, float(nore)], dtype=np.float64)


# (variant id, label, guard mask, parameter vector). Id 0 = h6c as stored (the reconcile), 1 = h6c + one price (re-entry on), 2 = h6c without re-entry, 3 = the base of N2 (no re-entry, one price): every variant from 4 on stands on it.
VAR = (
    (0, "h6c", 0, pv(nore=0)),
    (1, "h6c+Gd", DUP, pv(nore=0)),
    (2, "nr", 0, pv()),
    (3, "nr+Gd", DUP, pv()),
    (4, "nr+Gd+cap2", DUP | G_CAP, pv(cap=2)),
    (5, "c: cap1", DUP | G_CAP, pv(cap=1)),
    (6, "a: gate10", DUP | G_GATE, pv(gate=10)),
    (7, "a: gate8", DUP | G_GATE, pv(gate=8)),
    (8, "a: gate12", DUP | G_GATE, pv(gate=12)),
    (9, "a: gate15", DUP | G_GATE, pv(gate=15)),
    (10, "b: gate10+cap1", DUP | G_GATE | G_CAP, pv(gate=10, cap=1)),
    (11, "d: gate10+BE60", DUP | G_GATE | G_STALE | G_BE, pv(gate=10, clock_s=60)),
    (12, "d: gate10+BE120", DUP | G_GATE | G_STALE | G_BE, pv(gate=10, clock_s=120)),
    (13, "d: gate10+BE300", DUP | G_GATE | G_STALE | G_BE, pv(gate=10, clock_s=300)),
    (14, "d2: gate10+tout60", DUP | G_GATE, pv(gate=10, tout_s=60)),
    (15, "d2: gate10+tout120", DUP | G_GATE, pv(gate=10, tout_s=120)),
    (16, "d2: gate10+tout300", DUP | G_GATE, pv(gate=10, tout_s=300)),
    (17, "e: gate10+stop10V", DUP | G_GATE | G_STK, pv(gate=10, stopk=10)),
    (18, "e: gate10+stop15V", DUP | G_GATE | G_STK, pv(gate=10, stopk=15)),
    (19, "e: gate10+stop20V", DUP | G_GATE | G_STK, pv(gate=10, stopk=20)),
    (20, "f: gate10+leg1V", DUP | G_GATE | G_LEG, pv(gate=10, leg=1.0)),
    (21, "f: gate10+leg0.5V", DUP | G_GATE | G_LEG, pv(gate=10, leg=0.5)),
    (22, "f: gate10+leg2V", DUP | G_GATE | G_LEG, pv(gate=10, leg=2.0)),
    (23, "g: gate10+stop15V+tout120", DUP | G_GATE | G_STK, pv(gate=10, stopk=15, tout_s=120)),
)
SETTING = {v[0]: 300 + v[0] for v in VAR}
NAMES = {v[0]: v[1] for v in VAR}
FCOLS = wb.FCOLS3 + ("rule", "mfe", "mae", "t_res", "nmsg")
WCOLS = ("coin", "D", "wend", "vf", "nk", "n_sel", "status", "tape_end_ms", "variant", "fills", "n_ref_cap", "n_ref_gate", "n_ref_leg", "n_ref_off", "n_ref_stale", "n_ref_dup", "n_ref_stk")


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, 18))
    prm = wo._prm()
    prm[lv.P_LAT] = float(wb.LAT)
    F, Wr = [], []
    lad = np.array(S13["mult"], dtype=np.float64)
    NOFF = [-1, 0] + [0] * n2k.NREJ
    carry = {var: (np.zeros((2, 4, n2k.KMAX)), np.zeros(2, np.int64)) for var, _, _, _ in VAR}    # per variant: the open positions of the coin's earlier windows (windows run in time order)
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan]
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
        mode, fi = wo.VARIANT[vf]
        name, w, k = S13["gate"]
        act = wo.gate_mask(sel, r1 if w == 1 else r10, sg, k)
        if not act.any():
            Wr.append(wrow + NOFF)
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        dfl = float(wb.coin_floor(depth[kn]))
        for var, label, gm, par in VAR:
            nrej = np.zeros(n2k.NREJ, np.int64)
            cr, crn = carry[var]
            if not XW:
                crn[:] = 0
            n = n2k.machines_n2(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, lad, tick, mode, 1.0, vf, prm, gm, par, buf, 0, nrej, cr, crn)
            if n > CAP:
                raise RuntimeError(f"row buffer overflow {n}")
            Wr.append(wrow[:8] + [var, n] + [int(x) for x in nrej])
            if not n:
                continue
            r = buf[:n]
            rows = np.column_stack([np.full(n, coin), np.full(n, D), np.full(n, SETTING[var]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:18]])
            F.append(rows)
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=4):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    z = np.load(f"{outd}/frozen.npz")
    Wf = z["Wf"]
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
        w = Wf[Wf[:, 1] == c]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]]))
    jobs.sort(key=lambda j: -len(j[5]))
    print(f"latency: cf.LAT {cf.LAT}, wo.LAT {wo.LAT}, wb.LAT {wb.LAT}, prm {float(wo._prm()[lv.P_LAT])} (the prm is set to wb.LAT per coin)", flush=True)
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), names=np.array([NAMES[v[0]] for v in VAR]), vids=np.array([v[0] for v in VAR]), syms=np.array([str(s) for s in asyms]), lat=np.array([wb.LAT]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, latency {wb.LAT} ms, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 4)
    elif cmd == "agg":
        import wick_n2_agg
        wick_n2_agg.main(["agg"] + sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
