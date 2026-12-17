#!/usr/bin/env python3
"""TK-1125 wick-only v3, lever 1: the EXIT decided by the price's return reaction (owner words in `kb/task/TK-1125.md`; this module: the run stage).

Owner: «… можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание … важно адаптироваться к ним в моменте на монете свои рисунки» ·
«короче. нужно четкое обоснование для таймаута. он не может просто так быть».

Same machinery as v2 (`wick_only.py`: the frozen variant of every armed window, the selector, the 11 live / reference / control rows of the block of rule a, the live Kalman centre, 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms),
same FILLS: the kernel `wick_kernel4.machines4` scans the next fill after RULE A's exit, so the five reaction rules are run on exactly the fills of v2's rule a (a paired comparison, no re-fill after a cut). No clock anywhere.
Rules (`RULES`; each a TAKER exit decided at the start of a grid second from the prints before it, 4 ms order delay, only after the bounce has taken the price above the entry limit):
  a    the v2 exit (maker at the live centre, held to the centre or the end of the tape of the window): the reference
  s75, s90  STALL: no new best price for X, X = the p75 / p90 of the longest pause between two new best prints of the coin's OWN earlier fills of the same row that reached the centre (>= 5 such fills closed before the window start, else no rule)
  g75, g90  TRAIL with the coin's own size: the give-back from the best price (live sigma, close of the previous second) beyond the p75 / p90 of the largest give-back of the coin's earlier fills of the same row that reached the centre (>= 5, else no rule)
  t8, t20   TRAIL: the close of the previous second is 8 / 20 live sigma (the MAD sigma of 1 800 s) or more below the best price; 8 / 20 = the pooled p50 / p75 of the 10-s range at the extreme of the earlier bursts (stage `stats` of v2, no money)
  p    TAPE: the print count of the last 10 s is back at or below its pre-burst level = the median of that count over the 1 800 s that ended 1 800 s before the fill
Null (the shuffle of the card's pstack bars): per fill of the headline row 1 000 random cut times uniform over its own holding time (`wick_kernel4.random_cuts`), kept in `run.npz` as `RN`; `wick_v3_agg.py` draws k of the coin's fills at random.
Usage: python wick_v3.py run <attrs.npz> <events.npz> <watch.npz> <v2 out dir (frozen.npz, stats/)> <out dir> [nproc]   |   python wick_v3.py agg ... (see wick_v3_agg.py)."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_kernel4 as wk4
from coin_fit import AI, MINKNOWN, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

CAP = 200_000
ND = 1000                                                    # draws of the shuffle null
# (key, kind, parameter, the reason written before the run)
RULES = (("a", 0, None, "the v2 exit: maker limit at the live Kalman centre re-pegged every second, no clock; closed as a taker only at the end of the tape of the window (the reference)"),
         ("s75", wk4.K_STALL, 0.75, "stall: no new best price for the coin's own p75 pause: 75 % of the coin's earlier positions that reached the centre never paused longer between two new best prints (>= 5 such, else no rule)"),
         ("s90", wk4.K_STALL, 0.90, "stall: as s75 at p90"),
         ("t8", wk4.K_TRAIL, 8.0, "trail: the close of the previous second is 8 live sigma or more under the best price; 8 = the pooled median 10-s range at the extreme of earlier bursts: a give-back larger than the noise of a burst"),
         ("t20", wk4.K_TRAIL, 20.0, "trail: as t8 at 20 = the pooled p75 of the 10-s range at the extreme of earlier bursts"),
         ("g75", wk4.K_TRAIL, 0.75, "trail, the coin's own size: the close of the previous second is more under the best price than 75 % of the coin's earlier positions that reached the centre ever gave back (live sigma; >= 5 such, else no rule)"),
         ("g90", wk4.K_TRAIL, 0.90, "trail, the coin's own size: as g75 at p90"),
         ("p", wk4.K_TAPE, None, "tape: the print count of the last 10 s is at or below its pre-burst level (median over the 1 800 s that ended 1 800 s before the fill): the bounce has no tape behind it any more"))
RK = tuple(r[0] for r in RULES)
KINDS = np.array([r[1] for r in RULES[1:]], dtype=np.int64)
FIXED_TRAIL = {"t8": 8.0, "t20": 20.0}
R = len(KINDS)
OUTW = 9 + 4 * (R + 1)
S3 = [s for s in wo.SETTINGS if s["exit"] == 0]               # the 11 rows of the block of rule a (ids 1 .. 11 as in v2)
NB_ROWS = len(S3)
HEAD_ID = wo.headline_id(0)
FCOLS3 = ("coin", "D", "setting", "vid", "sd", "rung", "d_sig", "t_in", "p_in", "level", "centre") + tuple(f"{c}_{k}" for k in RK for c in ("t_out", "p_out", "how", "net"))
NFC = len(FCOLS3)
WCOLS3 = ("coin", "D", "wend", "vf", "nk", "status", "n_sel", "n_hist_head", "n_win_head", "x75_head_ms", "x90_head_ms", "g75_head", "g90_head", "tape_end_ms")


def tape_arrays(t, w0, ns1):
    """(tstat, tref) per grid second, known at its start: tstat[s] = the print count of the 10 s before u_s (NaN for s < 10); tref[s] = the median of tstat over the 1 801 seconds that ended 1 800 s before s (>= 300 values, else NaN)."""
    b = (t - w0) // STEP
    ok = (b >= 0) & (b < ns1)
    cnt = np.bincount(b[ok].astype(np.int64), minlength=ns1)[:ns1].astype(np.float64)
    cs = np.concatenate([[0.0], np.cumsum(cnt)])
    idx = np.arange(ns1)
    stat = cs[idx] - cs[np.maximum(idx - 10, 0)]
    stat[:10] = np.nan
    ref = pd.Series(stat).rolling(cf.NW + 1, min_periods=300).median().shift(cf.NW).to_numpy()
    return np.ascontiguousarray(stat, dtype=np.float64), np.ascontiguousarray(ref, dtype=np.float64)


def own_quantile(t_out, how, vals, D, q, minn=MINKNOWN, floor=0.0):
    """The q-quantile (the next order statistic up) of `vals` over the coin's earlier fills of one row under rule a that reached the centre (how 0 / 1) and were closed by D; NaN when fewer than `minn`. -> (value, fills used)."""
    t_out, how, vals = np.asarray(t_out, float), np.asarray(how, float), np.asarray(vals, float)
    m = (t_out <= D) & ((how == 0) | (how == 1))
    if int(m.sum()) < minn:
        return np.nan, int(m.sum())
    return max(float(np.quantile(vals[m], q, method="higher")), floor), int(m.sum())


def own_stall(t_out, how, mp_ms, D, q, minn=MINKNOWN):
    """The coin's own stall time (ms) at the window start D for one row: the q-quantile (the next order statistic up) of the longest pause between two new best prints, over the coin's earlier fills of the same row under rule a that
    reached the centre (how 0 / 1) and were closed by D. NaN when fewer than `minn` such fills. Floor 1 s (the decision grid)."""
    return own_quantile(t_out, how, mp_ms, D, q, minn, 1000.0)


def run_window3(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, kref, r1, r10, buf, tstat, tref, xs, settings=None, seed=0, nd=ND):
    """All rows over one window for the frozen variant vf -> (fills (m, 1 + NFC - 2 ...) see `FCOLS3` without coin / D, the ie / kx_a columns, the random-cut nets of the headline row (m_h, nd) float32 or None, armed counts).
    xs = {setting id: (x75 ms, x90 ms, g75, g90)} the coin's own stall times and give-back sizes (NaN = no rule). Raises on a row-buffer overflow."""
    settings = S3 if settings is None else settings
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    cache = {}
    rows, ies, rns = [], [], []
    for st in settings:
        gate = st["gate"]
        if gate is None:
            act = sel
        else:
            kind, w, k = gate
            kk = kref if kind == "ref" else k
            if not (kk == kk):
                continue
            key = (w, kk)
            if key not in cache:
                cache[key] = wo.gate_mask(sel, r1 if w == 1 else r10, sg, kk)
            act = cache[key]
        if not act.any():
            continue
        if st["lad"][0] == "known":
            lad = np.ascontiguousarray(ladder[list(st["lad"][1])], dtype=np.float64)
        else:
            lad = np.array(st["lad"][1], dtype=np.float64)
        x75, x90, g75, g90 = xs.get(st["id"], (np.nan,) * 4)
        own = {"s75": x75, "s90": x90, "g75": g75, "g90": g90}
        par = np.array([own.get(r[0], FIXED_TRAIL.get(r[0], 0.0)) for r in RULES[1:]], dtype=np.float64)
        n = wk4.machines4(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, st["prm"], KINDS, par, tstat, tref, buf, 0)
        if n > CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        if not n:
            continue
        r = buf[:n]
        rows.append(np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 5], r[:, 6], r[:, 7], r[:, 8], r[:, 9:]]))
        ies.append(np.column_stack([np.full(n, st["id"]), r[:, 3], r[:, 4], r[:, 1], r[:, 6], r[:, 12]]))              # setting, ie, kx_a, side, entry p, net_a (bps)
        if st["id"] == HEAD_ID and nd:
            rn = np.zeros((n, nd), np.float32)
            tmp = np.zeros(nd)
            wk4.seed_rng(seed)
            fee_in = cf.MK if mode == 0 else cf.TK
            for q in range(n):
                wk4.random_cuts(t, p, len(t), int(r[q, 3]), int(r[q, 4]), r[q, 1], r[q, 6], fee_in, wo.LAT, r[q, 12], tmp)
                rn[q] = tmp
            rns.append(rn)
    arm = {k: int(a.sum()) for k, a in cache.items()}
    fills = np.concatenate(rows) if rows else np.zeros((0, NFC - 2))
    meta = np.concatenate(ies) if ies else np.zeros((0, 6))
    rn = np.concatenate(rns) if rns else np.zeros((0, nd), np.float32)
    return fills, meta, rn, arm


def coin_job3(job):
    """One coin: every frozen window in time order under the 11 rows with rule a and the five reaction rules (the coin's own stall times from its EARLIER windows' rule-a fills) -> (fills, window rows, headline random-cut nets, fallbacks)."""
    sym, coin, A, ev, rank_c, wins, bs = job
    tape = wo.Tape(sym)
    t_first, t_last, depth, cls = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((CAP, OUTW))
    F, Wr, RN = [], [], []
    hist = {s["id"]: [[], [], [], []] for s in S3}                          # row id -> t_out, how, longest pause (ms), largest give-back (sigma) of the coin's earlier rule-a fills
    for wi, (D, wend, vf, nk0) in enumerate(wins):
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        wrow = [coin, D, wend, vf, nk, 0, 0, 0, 0, np.nan, np.nan, np.nan, np.nan, np.nan]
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
        wrow[13] = float(t[-1])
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
        kref = wo.known_k(bs, kn, wo.REF_Q)
        tstat, tref = tape_arrays(t, w0, ns + 1)
        xs = {}
        for st in S3:
            h = hist[st["id"]]
            x75, nw = own_stall(h[0], h[1], h[2], D, 0.75)
            x90, _ = own_stall(h[0], h[1], h[2], D, 0.90)
            g75, _ = own_quantile(h[0], h[1], h[3], D, 0.75, MINKNOWN, 1.0)
            g90, _ = own_quantile(h[0], h[1], h[3], D, 0.90, MINKNOWN, 1.0)
            xs[st["id"]] = (x75, x90, g75, g90)
            if st["id"] == HEAD_ID:
                wrow[7], wrow[8], wrow[9], wrow[10], wrow[11], wrow[12] = len(h[0]), nw, x75, x90, g75, g90
        seed = int((coin * 1_000_003 + int(D // 1000)) % 2_000_000_011)
        fl, meta, rn, arm = run_window3(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, kref, r1, r10, buf, tstat, tref, xs, None, seed)
        wrow[6] = int(sel.sum())
        if len(fl):
            F.append(np.column_stack([np.full(len(fl), coin), np.full(len(fl), D), fl]))
            RN.append(rn)
            for st in S3:
                m = meta[:, 0] == st["id"]
                if m.any():
                    f_ = fl[m]
                    mps = np.array([wk4.max_pause(t, p, int(a), int(b), float(sd), float(ep)) for a, b, sd, ep in zip(meta[m, 1], meta[m, 2], meta[m, 3], meta[m, 4])])
                    mgs = np.array([wk4.max_giveback(t, p, len(t), int(a), int(b), float(sd), float(ep), wo.LAT, y, sg, w0) for a, b, sd, ep in zip(meta[m, 1], meta[m, 2], meta[m, 3], meta[m, 4])])
                    h = hist[st["id"]]
                    h[0].extend(f_[:, 9].tolist())
                    h[1].extend(f_[:, 11].tolist())
                    h[2].extend(mps.tolist())
                    h[3].extend(mgs.tolist())
        Wr.append(wrow)
    Fa = np.concatenate(F) if F else np.zeros((0, NFC))
    Rn = np.concatenate(RN) if RN else np.zeros((0, ND), np.float32)
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS3)), Rn, tape.fallback


def stage_run(attrs_path, events_path, watch_path, v2dir, outd, nproc=8):
    """v2dir holds frozen.npz and stats/bstats.npz (they do not depend on the exit rule); writes outd/run.npz."""
    os.makedirs(outd, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    z = np.load(f"{v2dir}/frozen.npz")
    Wf = z["Wf"]
    S = np.load(f"{v2dir}/stats/bstats.npz")["S"]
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
        sc = S[S[:, 0] == c]
        bs = np.full(len(A), np.nan)
        bs[sc[:, 1].astype(int)] = sc[:, 3]
        w = Wf[Wf[:, 1] == c]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]], bs))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Ws, Rs, fb = [], [], [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, Rn, f) in enumerate(pool.imap_unordered(coin_job3, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            Rs.append((Fa, Rn))
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, NFC))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS3)))
    RN = np.concatenate([rn for fa, rn in Rs]) if Rs else np.zeros((0, ND), np.float32)
    assert len(RN) == int((F[:, 2] == HEAD_ID).sum()), "random-cut rows differ from headline fills"
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, RN=RN, fcols=np.array(FCOLS3), wcols=np.array(WCOLS3), settings=np.array([s["name"] for s in S3]), rules=np.array(RK))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 8)
    elif cmd == "agg":
        import wick_v3_agg
        wick_v3_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
