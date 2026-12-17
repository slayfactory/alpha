#!/usr/bin/env python3
"""TK-1125 H2 (turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`, H2): SELL FIRST, the BUY side behind a PHASE GUARD.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно».

Base machinery = the v2 headline (`wick_only.py`: ladder A = 40 / 55 / 80 sigma below / above the LIVE Kalman centre, armed while the 1-s range >= 1.5 live sigma inside the selector window, the target is the live
centre re-pegged every second, NO time-out, 4 ms latency, 500 $ a position, maker 1.4 / taker 3.5 bps), the same frozen windows, the same tape cache, the same fills; only the arming per SIDE changes (`wick_kernel_h2.machines_h2`).
Rows (fixed before any H2 money was seen; the same for every coin, nothing is fitted on money):
  0  base          the stored base (5 known rungs, 600-s exit) - reconcile
  1  v2            ladder A + 1-s gate, both sides (the v2 headline) - reconcile against the stored v2 fills
  2  sell-only     the sell rungs of the v2 headline, the buy rungs OFF (what "sell first" alone is)
  3  H2            sells armed exactly as in v2; buys armed only while the PHASE GUARD G1 holds
  4  H2-slow       as 3 with the slower guard G2
Phase guard (a state of the tape BEFORE the second, in the moment, per coin in the coin's own price units - no number is taken from the coin's money):
  slow centre = an exponential average of the per-second last print (the "crocodile jaw"; the live Kalman centre is the fast one, gain 0.05 = ~20 s):
  G1  centre with a ~10-min memory (alpha 1/600): it is NOT FALLING = slow[s] >= slow[s - 300 s]
  G2  centre with a ~30-min memory (alpha 1/1800): not falling over the last 900 s
  The buy rung is only armed (a resting order may be placed / a touch may fill it) in the seconds the guard holds; a position already filled keeps its exit at the live centre. A wick down of seconds hardly
  moves a 10-30 min average (it only changes the sign in a quiet market), a break of minutes does: the guard cuts the SECOND and later fills of a buy stack inside one break, not the first.
Seen data only (2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial; 5 rows = the trials of this run (2 guards)."""
import os
import sys
import time
import multiprocessing as mp

import numba
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_kernel_h2 as wk2
import wick_only as wo
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

G1 = (1.0 / 600.0, 300)                                   # (alpha, look-back seconds) of the guard G1
G2 = (1.0 / 1800.0, 900)


def build_settings():
    base = dict(wo.SETTINGS[0])
    live = next(s for s in wo.SETTINGS if s["exit"] == 0 and s["fam"] == "live" and s["lad"] == ("live", wo.LIVE_LADDER_A) and s["gate"] == ("live", 1, wo.LIVE_K1[0]))
    gate = live["gate"]
    S = [dict(id=0, v2_id=0, name=base["name"], fam="base", lad=base["lad"], gate=None, sides="both", guard=None, prm=base["prm"], fs=base["fs"]),
         dict(id=1, v2_id=live["id"], name="v2 headline: ladder A (40, 55, 80) sigma, 1-s range >= 1.5 sigma, live centre, no time-out", fam="v2", lad=live["lad"], gate=gate, sides="both", guard=None, prm=live["prm"], fs=live["fs"]),
         dict(id=2, v2_id=-1, name="H2 sell-only: the v2 headline with the buy rungs off", fam="h2", lad=live["lad"], gate=gate, sides="sell", guard=None, prm=live["prm"], fs=live["fs"]),
         dict(id=3, v2_id=-1, name="H2: sells as v2, buys only while the slow centre (alpha 1/600) is not falling over 300 s", fam="h2", lad=live["lad"], gate=gate, sides="guard", guard=G1, prm=live["prm"], fs=live["fs"]),
         dict(id=4, v2_id=-1, name="H2-slow: sells as v2, buys only while the slow centre (alpha 1/1800) is not falling over 900 s", fam="h2", lad=live["lad"], gate=gate, sides="guard", guard=G2, prm=live["prm"], fs=live["fs"])]
    return S


SETTINGS = build_settings()
ID_BASE, ID_V2, ID_SELL, ID_H2, ID_H2S = 0, 1, 2, 3, 4


@numba.njit(cache=True)
def ema_series(y, alpha):
    out = np.empty(len(y))
    out[0] = y[0]
    for s in range(1, len(y)):
        out[s] = out[s - 1] + alpha * (y[s] - out[s - 1])
    return out


def guard_state(y, alpha, lag):
    """int8 per grid second: 1 = the slow centre is NOT falling (slow[s] >= slow[s - lag]); 0 = falling or not yet known. y[s] = the last print before u_s, so the state at s uses prints before u_s only."""
    e = ema_series(np.ascontiguousarray(y, dtype=np.float64), alpha)
    g = np.zeros(len(y), np.int8)
    g[lag:] = (e[lag:] >= e[:-lag]).astype(np.int8)
    return g


def run_window_h2(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, buf):
    """All H2 settings over one window -> (rows (m, 13) as FCOLS without coin / D, armed seconds (buy, sell) per setting)."""
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    okc = sg == sg
    gmask = (sel * (okc & (r1 >= wo.LIVE_K1[0] * np.where(okc, sg, 1.0)))).astype(np.int8)
    gcache = {}
    arm = np.zeros((len(SETTINGS), 2), np.int64)
    rows = []
    zero = np.zeros(ns1, np.int8)
    for st in SETTINGS:
        act = sel if st["gate"] is None else gmask
        if st["sides"] == "both":
            ab = as_ = act
        elif st["sides"] == "sell":
            ab, as_ = zero, act
        else:
            if st["guard"] not in gcache:
                gcache[st["guard"]] = guard_state(y, *st["guard"])
            ab, as_ = (act * gcache[st["guard"]]).astype(np.int8), act
        arm[st["id"]] = (int(ab.sum()), int(as_.sum()))
        if not ab.any() and not as_.any():
            continue
        lad = np.ascontiguousarray(ladder[list(st["lad"][1])], dtype=np.float64) if st["lad"][0] == "known" else np.array(st["lad"][1], dtype=np.float64)
        n = wk2.machines_h2(t, p, i0, i1, w0, y, c, sg, ab, as_, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, st["prm"], nofade, nofade, buf, 0)
        if n > wo.CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        if n:
            r = buf[:n]
            rows.append(np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11]]))
    return (np.concatenate(rows) if rows else np.zeros((0, 13))), arm


WCOLS = ("coin", "D", "wend", "vf", "nk", "status", "n_sel", "tape_end_ms") + tuple(f"arm_{s['id']}_{sd}" for s in SETTINGS for sd in ("buy", "sell"))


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
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan] + [-1] * (2 * len(SETTINGS))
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
        rows, arm = run_window_h2(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, buf)
        wrow[6] = int(sel.sum())
        wrow[8:] = arm.reshape(-1).tolist()
        Wr.append(wrow)
        if len(rows):
            F.append(np.column_stack([np.full(len(rows), coin), np.full(len(rows), D), rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(wo.FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=3):
    """outd holds frozen.npz (copied from the v2 run); writes run.npz (the fills of every setting, the window rows)."""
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
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(wo.FCOLS), wcols=np.array(WCOLS), settings=np.array([s["name"] for s in SETTINGS]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, settings {len(SETTINGS)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 3)
    elif cmd == "agg":
        import wick_h2_agg
        wick_h2_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
