#!/usr/bin/env python3
"""TK-1125 R6: the selector as a run. «top N by the H-h NATR, re-ranked every hour, NO wick memory» on the E1 composed base (1-s grid clock, one order per price across windows, no cap, no re-entry, centre exit, maker 0.014 %, taker 0.035 %, 4 ms), month 14.10-13.11.2026.
Owner: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «мы можем вычислять такие монеты» · the owner questioned the 24-h vs 3-h selector windows (spec v2 §4 review table) · «все нужно в ПРОЦЕНТАХ!»
Thesis: the selector «top 20 by NATR only, no wick memory» (A3 arm and A5 >= 5 known wicks removed) changes the coin list, and its per-coin results differ from the E1 base by the critic's rule (record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R6; ceiling unknown).

What changes against the E1 base (`wick_r3.py`, cell nogate-capnone-reoff = the E1 base fill by fill):
  A1  the list: rank 1..N of the hour by the H-h NATR (H = 1 / 3 / 6 h = 60 / 180 / 360 one-minute candles before the minute), among coins with a trailing 24-h quote volume >= 1 M$ (A2 stays), re-ranked every hour from data before it.
  A3  gone: no «>= 1 known wick in the last 24 h». The coin is armed for every second of every hour it is on the list.
  A5  gone: no «>= 5 earlier known wicks». The window is skipped only when the engine has nothing to place. I1 (the coin's own floor = the p15 of the depths of its EARLIER KNOWN wicks) needs >= 2 depths (`wick_burst.coin_floor`); a coin with fewer than 2 known wicks at the window start has no
      own floor and takes the pooled `wick_burst.DFLOOR` = 15 sigma (the pooled p15 of the earlier-wick depth, the floor the coin's own floor replaced in H6). Every window carries nk (known wicks) and fl_src (1 own floor, 0 pooled), so the table can split by them.
  Windows: the list stretches of a coin merged when closer than 10 min (GAP_MERGE) and cut into pieces of at most 2 h (MAXSPAN) from the stretch start, over the whole history and then kept when they overlap the month (as E1 does for the armed windows); a fit restarts at each piece start.
Everything else is `wick_r3.coin_job`'s and `wick_r3_kernel.gen_r3`'s with the cell (gate 0, cap 0, re-armed, re-entry 0): the same Kalman centre, the same 1.5 sigma gate, the same ten rungs, one order per price over the coin's open positions across windows, the centre exit.
CONTROL (R6_MODE=old): the old selector (armed 24 h after a wick, A5) on the stored windows, i.e. `wick_r3.coin_job` with the cell above; the fills must equal R3's cell nogate-capnone-reoff fill by fill.
Cells: R6_CELLS = "N:H,N:H,..." (list size : NATR hours); a worker takes all cells of a coin in time order, one ledger per cell.
Usage: R6_CELLS=20:3 R6_TAG=c1 python wick_r6.py count|run <attrs.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import json
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_h6 as h6
import wick_e1_kernel as ek
import wick_r3_kernel as rk
from coin_fit import AI, STEP, WARM, grid_filter, known_mask, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
LATV = 4.0
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
CELL = (0.0, 0, 1, 0)                                        # gate share 0, cap 0, re-armed, re-entry 0 = the E1 composed base
MINDEP = 2                                                   # `wick_burst.coin_floor` needs >= 2 finite positive depths
FCOLS = ("cfg", "coin", "D", "src", "rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "target", "sec", "kx", "t_out", "how", "net", "mfe", "mae", "nth", "share", "nsame")
WCOLS = ("cfg", "coin", "D", "wend", "src", "status", "n_act", "floor", "n_fills", "rej_target", "rej_gate", "rej_price", "rej_cap", "nk", "fl_src", "fallback")
# status: 0 ran, 1 tape missing, 2 tape short, 5 no armed second   (nk = known wicks at D, fl_src 1 = the coin's own floor, 0 = pooled DFLOOR)


def parse_cells(s):
    out = []
    for x in (s or "20:3").split(","):
        n, h = x.split(":")
        out.append((int(n), int(h)))
    return out


CELLS = parse_cells(os.environ.get("R6_CELLS", ""))
MODE = os.environ.get("R6_MODE", "list")


def cell_name(c):
    return f"top{c[0]}-natr{c[1]}h"


# ---------------------------------------------------------------------------------------------- the rank tables (NATR 1 h / 3 h / 6 h)
def _init_look(look):
    import setups
    setups.LOOK = int(look)


def rank_table_for(names, look, nproc):
    """rank[h, coin] for the NATR of `look` one-minute candles (180 = the stored watch.npz): the same `lv.coin_series` / `lv.rank_table`, only setups.LOOK differs."""
    with mp.Pool(nproc, initializer=_init_look, initargs=(look,)) as pool:
        res = pool.map(lv.coin_series, list(names), chunksize=4)
    ok = [r is not None for r in res]
    assert all(ok), f"minute bars missing for {[n for n, o in zip(names, ok) if not o][:5]}"
    NAT = np.stack([r[0] for r in res], axis=1)
    Q24 = np.stack([r[1] for r in res], axis=1)
    return lv.rank_table(NAT, Q24)


def get_ranks(watch_path, hours, outd, nproc):
    """{H: rank (NH, ncoin) int16} for the hours asked; H = 3 is the stored watch.npz and the recomputation is checked against it (one number)."""
    w = np.load(watch_path, allow_pickle=True)
    names = [str(s) for s in w["syms"]]
    ranks = {3: w["rank"]}
    info = {}
    for H in sorted(set(hours)):
        if H == 3 and os.environ.get("R6_RECHECK", "0") != "1":
            continue
        cache = f"{outd}/rank-natr{H}h.npz"
        if os.path.exists(cache):
            r = np.load(cache)["rank"]
        else:
            t0 = time.time()
            r = rank_table_for(names, 60 * H, nproc)
            np.savez_compressed(cache, rank=r)
            print(f"rank table NATR {H} h: {r.shape}, wall {time.time() - t0:.0f} s", flush=True)
        if H == 3:
            info["recheck_3h_equal_to_watch"] = bool(np.array_equal(r, w["rank"]))
            print("recheck 3 h vs watch.npz equal:", info["recheck_3h_equal_to_watch"], flush=True)
        else:
            ranks[H] = r
    return names, ranks, info


# ---------------------------------------------------------------------------------------------- the windows of a list
def list_windows(rank_c, N, t_end):
    """The stretches of a coin on the list (rank 1..N) as decision windows [(D, E)] (ms): merged when closer than GAP_MERGE, cut into pieces of at most MAXSPAN from the stretch start, ends clamped to t_end (`lv.build_windows` without the wick arms)."""
    nmin = lv.NH * 60 + 1
    cov = np.zeros(nmin, bool)
    on = np.repeat((rank_c >= 1) & (rank_c <= N), 60)
    cov[:len(on)] = on
    if not cov.any():
        return []
    dc = np.diff(np.concatenate([[0], cov.astype(np.int8), [0]]))
    st, en = np.nonzero(dc == 1)[0], np.nonzero(dc == -1)[0]
    segs = []
    for a_, b_ in zip(st, en):
        if segs and a_ - segs[-1][1] < lv.GAP_MERGE // 60_000:
            segs[-1][1] = b_
        else:
            segs.append([a_, b_])
    out = []
    for a_, b_ in segs:
        D0, E = lv.T0_MS + int(a_) * 60_000, min(lv.T0_MS + int(b_) * 60_000, t_end)
        while D0 < E:
            e1 = min(D0 + lv.MAXSPAN, E)
            if e1 - D0 >= 60_000:
                out.append((D0, e1))
            D0 = e1
    return [(d, e) for d, e in out if e > MS0 and d < MS1]


def old_windows(srcd):
    """The stored armed windows of the E1 base that overlap the month: {coin id: [(D, E, src)]} (the 5 713 stored + the 5 976 the base rule did not keep)."""
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    out = {}
    for c in np.unique(U[:, 0]).astype(int):
        w = U[U[:, 0] == c]
        w = w[np.argsort(w[:, 1])]
        out[c] = [(float(a), float(b), int(s)) for a, b, s in zip(w[:, 1], w[:, 2], w[:, 4])]
    return out


# ---------------------------------------------------------------------------------------------- one coin
def coin_job(job):
    sym, coin, A, rank_by_cell, wins, ev = job                # coin = the index of the symbol in the saved syms (the watch names)
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    nC = len(CELLS)
    led = [(np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)) for _ in range(nC)]
    out = np.zeros((16384, rk.NOUT))
    F, Wr = [], []
    twait = 600_000.0
    if ev is not None:                                       # the control: the old selector's wick events
        tk, tx, half = ev["tk"], ev["tx"], ev["half"]
        retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
        retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    sel_new = [dict(name="", n=c[0], k=0, w=lv.H24, extra="") for c in CELLS]
    for k, D, wend, src in wins:                              # (cell index, D, wend, src) in time order
        D, wend, src = float(D), float(wend), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        dep = depth[kn]
        dep = dep[np.isfinite(dep) & (dep > 0)]
        old = MODE == "old"
        wrow = [k, coin, D, wend, src, 0, 0, np.nan, 0, 0, 0, 0, 0, nk, 0, 0]
        if old and (len(dep) < 2 or nk < cf.MINKNOWN):       # A5 stays only in the control
            wrow[5] = 4
            Wr.append(wrow)
            continue
        if len(dep) >= MINDEP:
            dfl, wrow[14] = float(wb.coin_floor(depth[kn])), 1
        else:
            dfl, wrow[14] = float(wb.DFLOOR), 0
        w0 = ((int(D - WARM)) // STEP) * STEP
        fb0 = tape.fallback
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        wrow[15] = tape.fallback - fb0
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        sel = np.zeros(ns + 1, np.int8)
        if old:
            predA = lv.predict_class(cls, t_last, D)[0] == 0
            sel[lo:hi] = lv.gate_masks(us[lo:hi], ev["tk"], retk, retflag, rank_by_cell[k], lv.SELECTORS[wo.MAIN_SEL], predA)
        else:
            sel[lo:hi] = lv.gate_masks(us[lo:hi], np.zeros(0, np.int64), None, None, rank_by_cell[k], sel_new[k], False)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        act = wo.gate_mask(sel, r1, sg, 1.5)
        wrow[6], wrow[7] = int(act.sum()), dfl
        if not act.any():
            wrow[5] = 5
            Wr.append(wrow)
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LATV, len(c))
        r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
        r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
        lt, lp, ls, ln = led[k]
        nrej = np.zeros(4, np.int64)
        nc = rk.gen_r3(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, LATV, 0.25, twait, lt, lp, ls, ln, r10a, r60a, CELL[0], CELL[1], CELL[2], CELL[3], out, nrej)
        if nc > out.shape[0]:
            raise RuntimeError(f"fill buffer overflow {nc}")
        wrow[8:13] = [int(nc), int(nrej[0]), int(nrej[1]), int(nrej[2]), int(nrej[3])]
        Wr.append(wrow)
        if nc:
            F.append(np.column_stack([np.full(nc, k), np.full(nc, coin), np.full(nc, D), np.full(nc, src), out[:nc]]))
    return sym, F, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def build_jobs(attrs_path, events_path, watch_path, srcd, outd, nproc):
    z = np.load(attrs_path, allow_pickle=True)
    M, asyms = z["M"], [str(s) for s in z["syms"]]
    names, ranks, info = get_ranks(watch_path, [c[1] for c in CELLS], outd, nproc)
    widx = {s: i for i, s in enumerate(names)}
    aidx = {s: i for i, s in enumerate(asyms)}
    jobs, plan = [], []
    if MODE == "old":
        import setups
        df = setups.load_events(events_path)
        df = df[df["tx_ms"].notna()].copy()
        ow = old_windows(srcd)
        for c, ws in ow.items():
            sym = asyms[c]
            A = M[M[:, AI["coin"]] == c]
            g = df[df["sym"] == sym].sort_values("tx_ms")
            ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
            order = np.argsort(ev["tk"], kind="stable")
            ev = {k: v[order] for k, v in ev.items()}
            rk_c = ranks[3][:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16)
            assert sym in widx, f"{sym}: no minute bars, no rank column"
            jobs.append((sym, widx[sym], A, [rk_c], [(0, a, b, s) for a, b, s in ws], ev))
    else:
        for sym in names:
            wins = []
            for k, (N, H) in enumerate(CELLS):
                for D, E in list_windows(ranks[H][:, widx[sym]], N, lv.T_END):
                    wins.append((k, D, E, 0))
                plan.append((k, sym, N, H))
            if not wins:
                continue
            wins.sort(key=lambda x: (x[1], x[0]))
            c = aidx.get(sym, -1)
            A = M[M[:, AI["coin"]] == c] if c >= 0 else np.zeros((0, M.shape[1]))
            jobs.append((sym, widx[sym], A, [ranks[H][:, widx[sym]] for (N, H) in CELLS], wins, None))
    return jobs, names, info


def stage_count(attrs_path, events_path, watch_path, srcd, outd, nproc=4):
    """The sizes, before any engine pass: per cell the coins on the list in the month, the windows, the list-seconds, and what is new against the E1 base's armed windows (`old_windows` with an armed second: R3's status 0); the tape that is not in the cache."""
    os.makedirs(outd, exist_ok=True)
    jobs, names, info = build_jobs(attrs_path, events_path, watch_path, srcd, outd, nproc)
    ow = old_windows(srcd)
    z = np.load(attrs_path, allow_pickle=True)
    asyms = [str(s) for s in z["syms"]]
    old_by_sym = {asyms[c]: ws for c, ws in ow.items()}
    rows = []
    for k, (N, H) in enumerate(CELLS):
        n_win = n_new = n_cov = n_fb = 0
        coins, coins_new = set(), set()
        sec = sec_new = 0.0
        for sym, c, A, rk_by, wins, ev in jobs:
            wk = [(D, E) for kk, D, E, s in wins if kk == k]
            if not wk:
                continue
            coins.add(sym)
            ov = old_by_sym.get(sym, [])
            cache = None
            p = f"{wo.TAPE_CACHE}/{sym}.npz" if wo.TAPE_CACHE else ""
            if p and os.path.exists(p):
                zc = np.load(p)
                cache = (zc["a"], zc["b"])
            for D, E in wk:
                n_win += 1
                sec += E - D
                if not any(a < E and b > D for a, b, _ in ov):
                    n_new += 1
                    sec_new += E - D
                    coins_new.add(sym)
                a0, b0 = D - WARM, E + cf.TIMEOUT + 60_000
                hit = False
                if cache is not None:
                    kk = int(np.searchsorted(cache[0], a0, side="right")) - 1
                    hit = kk >= 0 and b0 <= cache[1][kk]
                n_fb += 0 if hit else 1
        rows.append(dict(cell=cell_name((N, H)), coins_on_list=len(coins), windows=n_win, windows_with_no_old_window_of_the_coin=n_new, list_hours=sec / 3.6e6, list_hours_new=sec_new / 3.6e6,
                         windows_not_in_tape_cache=n_fb, coins_with_new_windows=len(coins_new)))
    old_syms = set(old_by_sym)
    res = dict(cells=rows, old_windows_in_month=int(sum(len(v) for v in ow.values())), old_coins_with_windows=len(old_syms), **info)
    json.dump(res, open(f"{outd}/count.json", "w"), indent=1)
    print(json.dumps(res, indent=1), flush=True)


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=4):
    os.makedirs(outd, exist_ok=True)
    t0 = time.time()
    jobs, names, info = build_jobs(attrs_path, events_path, watch_path, srcd, outd, nproc)
    only = set(os.environ.get("R6_ONLY", "").split(",")) - {""}
    if only:
        jobs = [j for j in jobs if j[0] in only]
    jobs.sort(key=lambda j: -len(j[4]))
    print(f"jobs {len(jobs)}, windows {sum(len(j[4]) for j in jobs)}, cells {len(CELLS)}, mode {MODE}, prep {time.time() - t0:.0f} s", flush=True)
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, F, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            if F:
                Fs.append(np.concatenate(F))
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {sum(len(x) for x in F)}, fallbacks {f}, {time.time() - t0:.0f} s", flush=True)
    Fa = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wa = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    tag = os.environ.get("R6_TAG", "main")
    np.savez_compressed(f"{outd}/run-{tag}.npz", F=Fa, W=Wa, syms=np.array(names), fcols=np.array(FCOLS), wcols=np.array(WCOLS), cells=np.array(CELLS, dtype=np.float64),
                        cfgs=np.array([cell_name(c) if MODE != "old" else "old-selector-control" for c in CELLS]))
    print(f"run {tag}: coins {len(jobs)}, cells {len(CELLS)}, windows {len(Wa)}, fills {len(Fa)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    args = sys.argv[2:7]
    np_ = int(sys.argv[7]) if len(sys.argv) > 7 else 4
    if cmd == "run":
        stage_run(*args, nproc=np_)
    elif cmd == "count":
        stage_count(*args, nproc=np_)
    else:
        raise SystemExit(f"unknown command {cmd}")
