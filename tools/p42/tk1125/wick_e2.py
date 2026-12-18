#!/usr/bin/env python3
"""TK-1125 E2: the exit grid of E1 extended by the owner's second list, on the SAME composed base, in ONE pass over the month's armed windows. Run stage (tables: `wick_e2_agg.py`).
Owner: «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру».
Families (all alone, then each paired with the E1 best: stop4d, cut2d and the trailing stop; `wick_e2_kernel` has the definitions):
  CTR   the centre variants: frozen at the leg start (10 / 30 / 60 s before the decision second), a partial distance to the live centre (25 / 50 / 75 %), the centre with a time cap = m x the coin's own median time-to-centre (m 1 / 2 / 3; in-sample median and causal median)
  PCT   a fixed profit take in % of the entry (0.1 ... 2 %)
  RR    risk-reward: stop at s x d (d = the entry-to-centre distance at the decision), take at k x (stop distance); s 0.5 / 1 / 2 / 4, k 0.5 / 1 / 1.5 / 2 / 3
  NAT   the coin's NATR at the entry (mean true range of the 180 one-minute candles before the minute, a fraction of the previous close): take b x NATR, stop a x NATR, and the risk-reward pairs a x NATR with k
Entries = `wick_e1_kernel.gen_candidates` unchanged (the E1 base: 1 998 fills in the month, the target guard, one order per price across the coin's windows, no cap, no re-entry); the time-cap medians come from the E1 run (`E1_RUN`: the base fills' own time to the centre exit).
Windows, month and coins as E1 (`wick_e1.stage_run`). E2_LAT (ms, default 4): the order delay of entries and exits. E2_ONLY: comma list of symbols.
Usage: python wick_e2.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import itertools
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_h6 as h6
import wick_e1_kernel as ek
import wick_e2_kernel as e2k
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
LATV = float(os.environ.get("E2_LAT", "4"))
E1_RUN = os.environ.get("E1_RUN", "/data/tk1125/wick-e1/run.npz")
LAD = np.array(h6.S13["mult"], dtype=np.float64)
CAND_COLS = ("rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "target", "sec", "kx0", "t_out0", "net0")
EXTRA_COLS = ("natp", "tcap_is", "tcap_c")
XCOLS = ("kx", "t_out", "p_out", "how", "net", "mfe", "mae", "cut")
WCOLS = ("coin", "D", "wend", "status", "n_act", "floor", "n_cand", "rej_target", "rej_price", "n_recon")
KEYS = {"stop": 0, "tm": 1, "tx": 2, "ta": 3, "tb": 4, "tti": 5, "ttf": 6, "ttk": 7, "be": 8, "cut": 9, "cm": 10, "cf": 11, "sn": 12, "tc": 13, "tcm": 14}
CAUSAL_MIN = 5                                               # fills the causal median needs


def row(**kw):
    r = np.zeros(e2k.NP2)
    for k, v in kw.items():
        r[KEYS[k]] = v
    return r


def build_rules():
    """-> (names, params (R, 16), families (R,) 'A' or 'A+B'). Families: CTR, PCT, RR, NAT alone and paired with the E1 best (stop4d = ST, cut2d = CU, the trailing stop = TS); the three companions alone for reference."""
    comp = {"ST": ("stop4d", row(stop=4)), "CU": ("cut2d", row(cut=2)), "TS": ("tstop_a0.5_b1", row(ta=0.5, tb=1.0))}
    alone = {"CTR": [], "PCT": [], "RR": [], "NAT": []}
    for lag in (10, 30, 60):
        alone["CTR"].append((f"ctrfrz{lag}s", row(cm=1, cf=lag)))
    for f in (0.25, 0.5, 0.75):
        alone["CTR"].append((f"ctrpart{int(round(f * 100))}", row(cm=2, cf=f)))
    for m in (1, 2, 3):
        alone["CTR"].append((f"tcapIS{m}x", row(tc=1, tcm=m)))
    for m in (1, 2, 3):
        alone["CTR"].append((f"tcapC{m}x", row(tc=2, tcm=m)))
    for x in (0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0):
        alone["PCT"].append((f"takepct{x:g}", row(tm=3, tx=x)))
    for s in (0.5, 1, 2, 4):
        for k in (0.5, 1, 1.5, 2, 3):
            alone["RR"].append((f"rr_s{s:g}d_k{k:g}", row(stop=s, tm=1, tx=k * s)))
    for b in (0.25, 0.5, 1, 2, 4):
        alone["NAT"].append((f"ntake{b:g}N", row(tm=4, tx=b)))
    for a in (0.5, 1, 2, 4, 8):
        alone["NAT"].append((f"nstop{a:g}N", row(sn=a)))
    for a in (1, 2, 4):
        for k in (0.5, 1, 2):
            alone["NAT"].append((f"nrr_a{a:g}N_k{k:g}", row(sn=a, tm=4, tx=k * a)))
    names, rows, fams = ["base"], [np.zeros(e2k.NP2)], [""]
    for key, (nm, r) in comp.items():                                              # the E1 companions alone, for the reference columns
        names.append(nm)
        rows.append(r)
        fams.append(key)
    for fam, lst in alone.items():
        for nm, r in lst:
            names.append(nm)
            rows.append(r)
            fams.append(fam)
    for fam, lst in alone.items():
        for nm, r in lst:
            for key, (cn, cr) in comp.items():
                if key == "ST" and (r[0] > 0 or r[12] > 0):                        # a rule that has its own stop is not paired with another stop
                    continue
                names.append(f"{nm}+{cn}")
                rows.append(r + cr)
                fams.append(f"{fam}+{key}")
    return names, np.array(rows, dtype=np.float64), np.array(fams)


RULE_NAMES, RULES, RULE_FAMS = build_rules()


def caps_from_e1(path):
    """{coin index: (t_in sorted, cap in-sample ms, cap causal ms)} from the E1 base fills of the month: the coin's own time-to-centre = t_exit0 - t_in."""
    z = np.load(path, allow_pickle=True)
    C, cc = z["C"], list(z["ccols"])
    ix = {c: i for i, c in enumerate(cc)}
    m = (C[:, ix["t_in"]] >= MS0) & (C[:, ix["t_in"]] < MS1)
    out = {}
    for c in np.unique(C[m, ix["coin"]]).astype(int):
        r = C[m & (C[:, ix["coin"]] == c)]
        r = r[np.argsort(r[:, ix["t_in"]], kind="stable")]
        t_in, t_out = r[:, ix["t_in"]], r[:, ix["t_out0"]]
        tt = t_out - t_in
        med_is = float(np.median(tt))
        cau = np.full(len(r), np.nan)
        for i in range(len(r)):
            closed = tt[t_out <= t_in[i]]
            if len(closed) >= CAUSAL_MIN:
                cau[i] = float(np.median(closed))
        out[c] = (t_in, np.full(len(r), med_is), cau)
    z.close()
    return out


def coin_job(job):
    sym, coin, A, ev, rank_c, wins, caps = job
    import setups
    tape = wo.Tape(sym)
    nb = setups.coin_bars(sym)
    natr = nb[0] if nb is not None else np.zeros(0, np.float32)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    prm = wo._prm()
    prm[0] = LATV
    cand = np.zeros((64, 14))
    nR = len(RULE_NAMES)
    led_t, led_p, led_s = np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER)
    led_n = np.zeros(1, np.int64)
    C, Xs, Wr = [], [], []
    twait = 600_000.0
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, 0, 0, np.nan, 0, 0, 0, 0]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[3] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[3] = 1 if not ok else 2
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
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        sel = np.zeros(ns + 1, np.int8)
        sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        act = wo.gate_mask(sel, r1, sg, 1.5)
        dfl = float(wb.coin_floor(depth[kn]))
        wrow[4], wrow[5] = int(act.sum()), dfl
        if not act.any():
            Wr.append(wrow)
            continue
        lb, lu = wb.rung_arrays(h6.S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LATV, ns1)
        nrej = np.zeros(2, np.int64)
        nc = ek.gen_candidates(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, LATV, 0.25, twait, led_t, led_p, led_s, led_n, cand, nrej)
        wrow[6], wrow[7], wrow[8] = int(nc), int(nrej[0]), int(nrej[1])
        Wr.append(wrow)
        if nc == 0:
            continue
        cw = np.zeros((nc, 14 + len(EXTRA_COLS)))
        cw[:, :14] = cand[:nc]
        sec = cw[:, 10].astype(np.int64)
        usd = (w0 + sec * STEP).astype(np.float64)
        mi = ((usd - lv.T0_MS) // 60_000).astype(np.int64)                    # the minute of the decision second: its NATR is the mean over the 180 candles BEFORE it
        okm = (mi >= 0) & (mi < len(natr))
        nat = np.where(okm, natr[np.clip(mi, 0, max(len(natr) - 1, 0))] if len(natr) else np.nan, np.nan)
        cw[:, 14] = nat * cw[:, 4]
        tin = cw[:, 3]
        cap_is = np.full(nc, np.nan)
        cap_c = np.full(nc, np.nan)
        if caps is not None:
            ct, ci, cc_ = caps
            kk = np.searchsorted(ct, tin)
            kk = np.clip(kk, 0, len(ct) - 1)
            hit = ct[kk] == tin
            cap_is[hit] = ci[kk[hit]]
            cap_c[hit] = cc_[kk[hit]]
        cw[:, 15], cw[:, 16] = cap_is, cap_c
        X = np.zeros((nc, nR, 8))
        e2k.grid_exits2(t, p, cw, nc, c, w0, tick, LATV, RULES, X)
        C.append(np.column_stack([np.full(nc, coin), np.full(nc, D), np.full(nc, wend), np.full(nc, src), cw]))
        Xs.append(X.astype(np.float64))
    return sym, C, Xs, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=6):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("E2_ONLY", "").split(",")) - {""}
    caps = caps_from_e1(E1_RUN)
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
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [1, 2, 3, 4]], caps.get(c)))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Cs, Xl, Ws, fb = [], [], [], 0
    nR = len(RULE_NAMES)
    with mp.Pool(nproc) as pool:
        for k, (sym, C, Xs, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            if C:
                Cs.append(np.concatenate(C))
                Xl.append(np.concatenate(Xs))
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, cand {sum(len(x) for x in C)}, {time.time() - t0:.0f} s", flush=True)
    Cc = np.concatenate(Cs) if Cs else np.zeros((0, 4 + len(CAND_COLS) + len(EXTRA_COLS)))
    X = np.concatenate(Xl) if Xl else np.zeros((0, nR, 8))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/run.npz", C=Cc, X=X.astype(np.float64), CH=np.zeros((0, 14)), REC=np.zeros((0, 15)), W=Wr, syms=np.array([str(s) for s in asyms]),
                        ccols=np.array(("coin", "D", "wend", "src") + CAND_COLS + EXTRA_COLS), xcols=np.array(XCOLS), wcols=np.array(WCOLS),
                        rule_names=np.array(RULE_NAMES), rules=RULES, rule_fams=RULE_FAMS, lat=np.array([LATV]))
    nn = int(np.isnan(Cc[:, 4 + len(CAND_COLS)]).sum()) if len(Cc) else 0
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, candidates {len(Cc)}, no NATR {nn}, decoder fallbacks {fb}, lat {LATV} ms, rules {nR}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 6)
    else:
        raise SystemExit(f"unknown command {cmd}")
