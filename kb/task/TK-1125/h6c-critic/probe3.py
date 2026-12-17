#!/usr/bin/env python3
"""Turbo-critic probe of h6c (TK-1125, 18.12.2026): setting 13 (own floor, no rung rule) re-run under latency / entry-mode / floor-scale variants + tape features of every base fill. Read-only: writes to /data/tk1125/critic-h6c only."""
import os, sys, time, multiprocessing as mp
import numpy as np
sys.path.insert(0, "/data/tk1125/code-h6c")
import coin_fit as cf, levers as lv, wick_only as wo, wick_burst as wb, wick_burst_kernel as bk, wick_h6 as h6
from coin_fit import AI, STEP, WARM, MINKNOWN, ladder_of, tick_of, grid_filter, known_mask

OUT = "/data/tk1125/critic-h6c"
# name, lat ms, forced mode (-1 = the frozen one), floor scale
VARS = [("b", 4.0, -1, 1.0), ("l20", 20.0, -1, 1.0), ("l50", 50.0, -1, 1.0), ("l100", 100.0, -1, 1.0), ("l250", 250.0, -1, 1.0),
        ("mk", 4.0, 0, 1.0), ("rx", 4.0, 1, 1.0), ("f50", 4.0, -1, 0.5), ("f75", 4.0, -1, 0.75), ("f150", 4.0, -1, 1.5), ("f200", 4.0, -1, 2.0)]
VARS = [v for v in VARS if v[0] in os.environ.get("VARSEL", ",".join(x[0] for x in VARS)).split(",")]
FEAT = os.environ.get("NOFEAT", "") != "1"
TAG = os.environ.get("TAG", "probe")
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
FE = ("off_ms", "cd60", "cd300", "cd900", "cd3600", "sg_bps", "ydev", "r1s", "r10s", "act_run", "act60", "act300", "act1800", "dprev_bps", "nv_thr1s", "nv_at1s", "nv_ms", "nv10", "nv1800", "npr1",
      "mae", "mfe", "px1", "px10", "px60", "px300", "px900", "t_x25", "t_x50", "t_y05", "px_y05", "t_y1", "px_y1", "t_y2", "px_y2", "t_mfe", "t_mae", "n_path")


def run_var(t, p, i0, i1, w0, y, c, sg, act, lb, lu, tick, vf, buf, lat, fmode, dfl):
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), lat, ns1)
    mode, fi = wo.VARIANT[vf]
    if fmode >= 0:
        mode = fmode
    prm = wo._prm()
    prm[lv.P_LAT] = lat
    nofade = np.full(ns1, np.nan)
    n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, mode, 1.0, vf, prm, nofade, nofade, buf, 0)
    return buf[:n].copy()


def feats_of(r, t, p, nv, w0, y, c, sg, act, lb, lu, r1, r10, tick, cact):
    sd, rung, t_in, p_in, t_out, L = r[1], int(r[2]), r[3], r[4], r[5], r[9]
    half = 0.5 * tick
    s = int((t_in - 4.0 - w0) // STEP)
    u = w0 + s * STEP
    sdi = 0 if sd > 0 else 1
    f = dict.fromkeys(FE, np.nan)
    f["off_ms"] = t_in - u
    for k in (60, 300, 900, 3600):
        if s - k >= 0:
            f[f"cd{k}"] = (c[s] - c[s - k]) / c[s] * 1e4
    f["sg_bps"] = sg[s] / c[s] * 1e4
    f["ydev"] = sd * (c[s] - y[s]) / sg[s]
    f["r1s"], f["r10s"] = r1[s] / sg[s], r10[s] / sg[s]
    k = s
    while k >= 0 and act[k]:
        k -= 1
    f["act_run"] = s - k
    for w in (60, 300, 1800):
        f[f"act{w}"] = cact[s + 1] - cact[max(0, s + 1 - w)]
    if s >= 1 and act[s - 1] and lu[sdi, s - 1] > 0:
        f["dprev_bps"] = sd * ((lb[sdi, s - 1] - sd * LAD[rung] * lu[sdi, s - 1]) - L) / L * 1e4
    i = int(np.searchsorted(t, t_in, side="left"))
    j1 = int(np.searchsorted(t, t_in + 1000, side="right"))
    seg_p, seg_v = p[i:j1], nv[i:j1]
    f["nv_thr1s"] = float(seg_v[sd * (L - seg_p) > half].sum())
    f["nv_at1s"] = float(seg_v[sd * (L - seg_p) > -half].sum())
    jm = int(np.searchsorted(t, t_in, side="right"))
    f["nv_ms"] = float(nv[i:jm][sd * (L - p[i:jm]) > half].sum())
    a10, a0 = np.searchsorted(t, [u - 10_000, u], side="left")
    a1800 = int(np.searchsorted(t, u - 1_810_000, side="left"))
    f["nv10"] = float(nv[a10:a0].sum())
    f["nv1800"] = float(nv[a1800:a10].sum())
    f["npr1"] = int(a0 - np.searchsorted(t, u - 1000, side="left"))
    j0 = int(np.searchsorted(t, t_in + 4, side="left"))
    kx = int(np.searchsorted(t, t_out, side="right"))
    if kx > j0:
        path = sd * (p[j0:kx] - p_in) / p_in * 1e4
        tt = t[j0:kx]
        f["mae"], f["mfe"] = float(path.min()), float(path.max())
        f["t_mae"], f["t_mfe"], f["n_path"] = float(tt[int(path.argmin())] - t_in), float(tt[int(path.argmax())] - t_in), float(len(path))
        for h, nm in ((1000, "px1"), (10_000, "px10"), (60_000, "px60"), (300_000, "px300"), (900_000, "px900")):
            q = int(np.searchsorted(tt, t_in + h, side="left"))
            if q < len(tt):
                f[nm] = float(path[q])
        c0 = r[10]
        dist = sd * (c0 - L)
        if dist > 0:
            for x, nm in ((0.25, "t_x25"), (0.5, "t_x50")):
                tg = lv.tick_round(L + sd * x * dist, sd, tick)
                h = np.nonzero(sd * (p[j0:kx] - tg) > half)[0]
                if len(h):
                    f[nm] = float(tt[h[0]] - t_in)
            for yv, nm in ((0.5, "y05"), (1.0, "y1"), (2.0, "y2")):
                st = L - sd * yv * dist
                h = np.nonzero(sd * (st - p[j0:kx]) >= 0)[0]
                if len(h):
                    q = int(np.searchsorted(tt, tt[h[0]] + 4, side="left"))
                    if q < len(tt):
                        f["t_" + nm] = float(tt[q] - t_in)
                        f["px_" + nm] = float(path[q])
    return [f[k] for k in FE]


def job(a):
    sym, coin, A, ev, rank_c, wins = a
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wb.CAP, 13))
    F, G, Wn = [], [], []
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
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
        fl = wb.coin_floor(depth[kn])
        Wn.append([coin, D, wend, vf, int(sel.sum()), int(act.sum()), fl, (wend - D) / 1000.0])
        if not act.any():
            continue
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        cact = np.concatenate([[0], np.cumsum(act)])
        for vi, (nm, lat, fm, fs) in enumerate(VARS):
            rows = run_var(t, p, i0, i1, w0, y, c, sg, act, lb, lu, tick, vf, buf, lat, fm, fl * fs)
            if not len(rows):
                continue
            F.append(np.column_stack([np.full(len(rows), vi), np.full(len(rows), coin), np.full(len(rows), D), rows]))
            if vi == 0 and FEAT:
                nvf = nv.astype(np.float64)
                G.append(np.array([[coin, D, r[1], r[2], r[3]] + feats_of(r, t, p, nvf, w0, y, c, sg, act, lb, lu, r1, r10, tick, cact) for r in rows]))
    Fa = np.concatenate(F) if F else np.zeros((0, 16))
    Ga = np.concatenate(G) if G else np.zeros((0, 5 + len(FE)))
    return sym, coin, Fa, Ga, np.array(Wn, dtype=np.float64).reshape(-1, 8)


def main():
    attrs, events, watch, frozen = "/data/tk1125/coin-fit/s1/attrs.npz", "/data/tk1125/setups/tape/events.npz", "/data/tk1125/levers/watch/watch.npz", os.environ.get("WINS", "/data/tk1125/wick-h6c/frozen.npz")
    M, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    Wf = np.load(frozen)["Wf"]
    only = set(os.environ.get("ONLY_SYMS", "").split(",")) - {""}
    jobs = []
    for cn in np.unique(Wf[:, 1]).astype(int):
        sym = str(asyms[cn])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == cn]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        w = Wf[Wf[:, 1] == cn]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, cn, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]]))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Gs, Ws, names = [], [], [], {}
    with mp.Pool(int(os.environ.get("NPROC", "4"))) as pool:
        for k, (sym, coin, Fa, Ga, Wn) in enumerate(pool.imap_unordered(job, jobs, chunksize=1)):
            Fs.append(Fa); Gs.append(Ga); Ws.append(Wn); names[int(coin)] = sym
            print(f"{k + 1} / {len(jobs)} {sym}: fills {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    import pandas as pd
    F = pd.DataFrame(np.concatenate(Fs), columns=["var", "coin", "D", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit"])
    F["var"] = F["var"].astype(int).map(lambda i: VARS[i][0]); F["sym"] = F["coin"].astype(int).map(names); F["usd"] = F["net"] * 500 / 1e4
    F.to_csv(f"{OUT}/{TAG}-fills.csv.gz", index=False)
    G = pd.DataFrame(np.concatenate(Gs), columns=["coin", "D", "sd", "rung", "t_in"] + list(FE)); G["sym"] = G["coin"].astype(int).map(names)
    G.to_csv(f"{OUT}/{TAG}-feats.csv.gz", index=False)
    W = pd.DataFrame(np.concatenate(Ws), columns=["coin", "D", "wend", "vf", "n_sel", "n_act", "floor", "win_s"]); W["sym"] = W["coin"].astype(int).map(names)
    W.to_csv(f"{OUT}/{TAG}-windows.csv.gz", index=False)
    print(f"done: fills {len(F)}, first var {int((F['var'] == VARS[0][0]).sum())}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main()
