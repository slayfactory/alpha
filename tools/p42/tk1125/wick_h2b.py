#!/usr/bin/env python3
"""TK-1125 H2b: H2 with a PER-COIN, IN-THE-MOMENT switch on the buy guard.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «важно адаптироваться к ним в моменте на монете свои рисунки».
Thesis: arming the buy guard per coin, in the moment, only when this coin's own earlier buys in the current regime are under water (walk-forward), keeps H2's fixes on Q / AIN / UAI and stops it from cutting the profitable buys on the coins where v2 buys were in plus.

Machinery = H2 (`wick_h2.py`, kernel `wick_kernel_h2.machines_h2`, unchanged): the v2 headline (ladder A 40 / 55 / 80 sigma around the live Kalman centre, 1-s range >= 1.5 sigma gate, target = the live centre, no time-out, 4 ms, 500 $, maker 1.4 / taker 3.5 bps),
sells always armed as in v2. Only the BUY arming differs:
  buy armed at second s  =  v2 gate(s)  AND  ( NOT UW(s)  OR  G1(s) )
  G1(s) = the H2 phase guard (the ~10-min centre, alpha 1/600, is not falling over the last 300 s), the same rule on every coin;
  UW(s) = the coin's OWN LEDGER of buys is under water at u_s ("in the regime"): the ledger = the coin's virtual v2 buys (every rung armed by the v2 gate, as the v2 headline fills them; a resting virtual limit, the owner's «лимитки виртуальные или реальные»);
          a ledger buy counts at u_s when it is known (t_in + lat < u_s) and is
            - still open (t_out + lat >= u_s) and marked below its entry (y[s] = the last print before u_s < p_in), or
            - closed (t_out + lat < u_s) with a realised loss (net < 0 after fees) and the exit not older than REGIME_MS = 600 s (the stack gap of the tables; the regime = one break / burst).
  UW is a function of the coin's own earlier buys only (no number from the money of any other coin, no pooled value); the switch is per coin and per second. When the ledger is flat or in plus the buy rungs behave as v2; when a ledger buy is under water the H2 guard decides.
  The ledger is the VIRTUAL v2 book, not the real H2b book (the real book has fewer fills once the guard blocks): live the bot keeps the virtual limits of the v2 rungs and marks them at no cost. The count of H2b fills that are not v2 fills is printed (agg).
Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial; trials of this run = 1 switch (the rows v2 and H2 are re-run as the reconcile)."""
import os
import sys
import time
import multiprocessing as mp

import numba
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_h2 as wh
import wick_kernel_h2 as wk2
import wick_only as wo
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

REGIME_MS = 600_000                                       # a closed losing buy counts as under water for this long after its exit (the stack gap of the tables)
ID_V2, ID_H2, ID_H2B = 1, 3, 5                            # the ids of the H2 run for v2 / H2; H2b is new (ids 0 base, 2 sell-only, 4 H2-slow are not re-run)


def build_settings():
    S = {s["id"]: s for s in wh.SETTINGS}
    h2b = dict(S[ID_H2])
    h2b.update(id=ID_H2B, name="H2b: sells as v2, buys as v2 unless one of the coin's own earlier (virtual v2) buys is under water, then only while the slow centre (alpha 1/600) is not falling over 300 s", sides="coin")
    return [S[ID_V2], S[ID_H2], h2b]


SETTINGS = build_settings()


@numba.njit(cache=True)
def underwater_state(ns1, w0, y, t_in, p_in, t_out, net, lat, regime):
    """int8 per grid second: 1 = at u_s = w0 + STEP * s one of the ledger buys is under water. Buy j (long) is KNOWN once t_in + lat < u_s; while t_out + lat >= u_s it is open and counts when the last print y[s] < p_in;
    once t_out + lat < u_s it is closed and counts when net < 0 for `regime` ms after t_out. Only prints and fills before u_s enter (causal): y[s] is the last print before u_s."""
    uw = np.zeros(ns1, np.int8)
    for j in range(t_in.shape[0]):
        s0 = int(np.floor((t_in[j] + lat - w0) / STEP)) + 1                  # first s with u_s > t_in + lat
        s1 = int(np.floor((t_out[j] + lat - w0) / STEP)) + 1                 # first s with u_s > t_out + lat (the exit is known)
        s2 = int(np.floor((t_out[j] + regime - w0) / STEP)) + 1              # first s with u_s > t_out + regime
        if s0 < 0:
            s0 = 0
        for s in range(s0, min(s1, ns1)):
            if y[s] < p_in[j]:
                uw[s] = 1
        if net[j] < 0:
            for s in range(max(s1, 0), min(s2, ns1)):
                uw[s] = 1
    return uw


def run_window_h2b(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, buf):
    """The settings of H2b over one window -> (rows (m, 13) as FCOLS without coin / D, armed seconds (buy, sell) per setting, underwater seconds)."""
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    okc = sg == sg
    gmask = (sel * (okc & (r1 >= wo.LIVE_K1[0] * np.where(okc, sg, 1.0)))).astype(np.int8)
    g1 = wh.guard_state(y, *wh.G1)
    arm = np.zeros((6, 2), np.int64)
    uw_sec = 0
    rows = []
    v2rows = None
    for st in SETTINGS:
        act = gmask                                                             # all three settings use the 1-s gate
        if st["sides"] == "both":
            ab = as_ = act
        elif st["sides"] == "guard":
            ab, as_ = (act * g1).astype(np.int8), act
        else:
            if v2rows is None:
                raise RuntimeError("the v2 row must come first (it is the ledger)")
            b = v2rows[v2rows[:, 2] == 1.0]
            uw = underwater_state(ns1, float(w0), y, np.ascontiguousarray(b[:, 5]), np.ascontiguousarray(b[:, 6]), np.ascontiguousarray(b[:, 7]), np.ascontiguousarray(b[:, 10]), wo.LAT, float(REGIME_MS))
            uw_sec = int((uw * act).sum())
            ab, as_ = (act * np.where(uw == 1, g1, 1)).astype(np.int8), act
        arm[st["id"]] = (int(ab.sum()), int(as_.sum()))
        if not ab.any() and not as_.any():
            if st["sides"] == "both":
                v2rows = np.zeros((0, 13))
            continue
        lad = np.array(st["lad"][1], dtype=np.float64)
        n = wk2.machines_h2(t, p, i0, i1, w0, y, c, sg, ab, as_, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, st["prm"], nofade, nofade, buf, 0)
        if n > wo.CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        r = buf[:n]
        cur = np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11]]) if n else np.zeros((0, 13))
        if st["sides"] == "both":
            v2rows = cur
        if n:
            rows.append(cur)
    return (np.concatenate(rows) if rows else np.zeros((0, 13))), arm, uw_sec


WCOLS = ("coin", "D", "wend", "vf", "nk", "status", "n_sel", "tape_end_ms") + tuple(f"arm_{i}_{sd}" for i in range(6) for sd in ("buy", "sell")) + ("uw_sec",)


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wo.CAP, 11))
    F, Wr = [], []
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan] + [-1] * 12 + [-1]
        if ladder is None or nk < MINKNOWN:
            wrow[5] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
            Wr.append(wrow)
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
        rows, arm, uw_sec = run_window_h2b(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, buf)
        wrow[6] = int(sel.sum())
        wrow[8:20] = arm.reshape(-1).tolist()
        wrow[20] = uw_sec
        Wr.append(wrow)
        if len(rows):
            F.append(np.column_stack([np.full(len(rows), coin), np.full(len(rows), D), rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(wo.FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=3):
    """outd holds frozen.npz (copied from the v2 run); writes run.npz (the fills of the 3 settings, the window rows)."""
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    Wf = np.load(f"{outd}/frozen.npz")["Wf"]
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
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(wo.FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(wo.FCOLS), wcols=np.array(WCOLS), settings=np.array([s["name"] for s in SETTINGS]), ids=np.array([s["id"] for s in SETTINGS]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, settings {len(SETTINGS)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 3)
    elif cmd == "agg":
        import wick_h2b_agg
        wick_h2b_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
