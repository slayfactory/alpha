#!/usr/bin/env python3
"""TK-1125 E1: composed base (one run) + the owner's exit grid + entry-gate features + latency, in ONE pass over the month's armed windows. Run stage (tables and layer: `wick_e1_agg.py`).
Owner: «выходы нужно добавлять - стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «стопа и таймаута нет - что стопа нет это прикол конечно» · «задержку я сказал титровать до 2 мс» ·
«одна заявка на цену … бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «почему фиксация на сутки монет? почему не на те же 3 часа?» · «причем тут 9 месяцев если я говорил вообще про один?»
Thesis: on one composed base, some exit rules from the owner's list beat the centre exit on more coins than they lose, outside the noise band; and UAI 08.11 / SIREN 16.10 / Q 27.10 are cut by an exit, not by refusing entries.

Windows = every armed window of the main selector (the 5 713 stored + the 5 976 the base rule did not keep, as K1) that overlaps the month 14.10-13.11.2026 (UTC); fills are cut by the entry instant. Per window (`wick_e1_kernel`):
  recon   `wick_burst_kernel.machines4` exactly as K1 (h6c-all: maker, re-entry of every rung, no guard) -> the fills of the reconcile against the 2 717
  base    `gen_candidates`: every rung once per window, target guard, one order per price over the coin's open positions ACROSS windows (ledger), no cap, no stand-aside
  grid    `grid_exits`: every exit rule (singles and pairs) over every base candidate, one walk each
  chains  `chain_rung` for the base + every single rule, reading 1 (a) / reading 2 (b) of the re-entry
  feats   per candidate, known before the decision second: wick age (h), approach share R10 / R60, V10, depth in V and in floors
E1_LAT (ms, default 4): the order delay of entries AND exits (run 5). E1_ONLY: comma list of symbols. E1_NO_RECON=1 skips machines4 (latency runs).
Usage: python wick_e1.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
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
import wick_burst_kernel as bk
import wick_h6 as h6
import wick_e1_kernel as ek
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
LATV = float(os.environ.get("E1_LAT", "4"))
S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)
CAND_COLS = ("rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "target", "sec", "kx0", "t_out0", "net0")
FEAT_COLS = ("age_h", "share", "v10", "depth_v", "depth_floor", "floor", "r10", "r60")
XCOLS = ("kx", "t_out", "p_out", "how", "net", "mfe", "mae", "cut")
CH_COLS = ("cand", "nth", "ie", "t_in", "p_in", "kx", "t_out", "p_out", "how", "net", "mfe", "mae")
WCOLS = ("coin", "D", "wend", "status", "n_act", "floor", "n_cand", "rej_target", "rej_price", "n_recon")


def build_rules():
    """-> (names, params (R, 10), families (R,) as a string 'S+T'). Singles = the curves of the critic's section 3 (38 points), pairs = every pair of families on a coarse 3 x 3 grid (BE: 3 x 2)."""
    names, rows, fams = ["base"], [np.zeros(ek.NP)], [""]

    def row(**kw):
        r = np.zeros(ek.NP)
        for k, v in kw.items():
            r[{"stop": 0, "tm": 1, "tx": 2, "ta": 3, "tb": 4, "tti": 5, "ttf": 6, "ttk": 7, "be": 8, "cut": 9}[k]] = v
        return r

    single = {"S": [], "T": [], "TS": [], "TTi": [], "TTii": [], "BE": [], "C": []}
    for k in (0.25, 0.5, 1, 2, 4):
        single["S"].append((f"stop{k:g}d", row(stop=k)))
    for f in (0.25, 0.5, 0.75, 1.0):
        single["T"].append((f"take{f:g}d", row(tm=1, tx=f)))
    for k in (1, 2, 4):
        single["T"].append((f"take{k:g}V", row(tm=2, tx=k)))
    for a in (0, 0.25, 0.5):
        for b in (0.25, 0.5, 1):
            single["TS"].append((f"tstop_a{a:g}_b{b:g}", row(ta=a, tb=b)))
    for k in (1, 2, 4):
        single["TTi"].append((f"ttakeI{k:g}V", row(tti=k)))
    for f in (0.5, 0.75, 1.0):
        for k in (1, 2, 4):
            single["TTii"].append((f"ttakeII_f{f:g}_k{k:g}V", row(ttf=f, ttk=k)))
    for a in (0.25, 0.5):
        single["BE"].append((f"be{a:g}d", row(be=a)))
    for k in (0.5, 1, 2):
        single["C"].append((f"cut{k:g}d", row(cut=k)))
    for fam, lst in single.items():
        for nm, r in lst:
            names.append(nm)
            rows.append(r)
            fams.append(fam)
    coarse = {
        "S": [(f"stop{k:g}d", row(stop=k)) for k in (0.5, 1, 2)],
        "T": [("take0.5d", row(tm=1, tx=0.5)), ("take1d", row(tm=1, tx=1.0)), ("take2V", row(tm=2, tx=2))],
        "TS": [(f"tstop_a0.25_b{b:g}", row(ta=0.25, tb=b)) for b in (0.25, 0.5, 1)],
        "TTi": [(f"ttakeI{k:g}V", row(tti=k)) for k in (1, 2, 4)],
        "TTii": [("ttakeII_f0.5_k1V", row(ttf=0.5, ttk=1)), ("ttakeII_f0.5_k2V", row(ttf=0.5, ttk=2)), ("ttakeII_f1_k2V", row(ttf=1.0, ttk=2))],
        "BE": [(f"be{a:g}d", row(be=a)) for a in (0.25, 0.5)],
        "C": [(f"cut{k:g}d", row(cut=k)) for k in (0.5, 1, 2)],
    }
    for fa, fb in itertools.combinations(coarse.keys(), 2):
        for (na, ra), (nb, rb) in itertools.product(coarse[fa], coarse[fb]):
            names.append(f"{na}+{nb}")
            rows.append(ra + rb)
            fams.append(f"{fa}+{fb}")
    for k in (1, 2, 4):                                                          # trailing stop + trailing take (i) + trailing take (ii) together (owner: «и трейл тейк и трейл стоп»)
        names.append(f"tstop_a0.25_b0.5+ttakeI{k:g}V+ttakeII_f0.5_k2V")
        rows.append(row(ta=0.25, tb=0.5) + row(tti=k) + row(ttf=0.5, ttk=2))
        fams.append("TS+TTi+TTii")
    return names, np.array(rows, dtype=np.float64), np.array(fams)


RULE_NAMES, RULES, RULE_FAMS = build_rules()
CH_RULES = [i for i in range(len(RULE_NAMES)) if "+" not in RULE_FAMS[i]]            # base + every single: the re-entry readings


def coin_job(job):
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    tks = np.sort(tk)
    do_recon = os.environ.get("E1_NO_RECON", "") != "1"
    prm = wo._prm()
    prm[0] = LATV
    buf = np.zeros((wb.CAP, 13))
    cand = np.zeros((64, 14))
    nR = len(RULE_NAMES)
    led_t, led_p, led_s = np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER)
    led_n = np.zeros(1, np.int64)
    C, Xs, F, CH, REC, Wr = [], [], [], [], [], []
    chbuf = np.zeros((4096, 12))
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
        lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LATV, ns1)
        nofade = np.full(ns1, np.nan)
        if do_recon:
            nrec = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, 0, 1.0, vf, prm, nofade, nofade, buf, 0)
            if nrec > wb.CAP:
                raise RuntimeError(f"row buffer overflow {nrec}")
            wrow[9] = int(nrec)
            if nrec:
                REC.append(np.column_stack([np.full(nrec, coin), np.full(nrec, D), buf[:nrec]]))
        nrej = np.zeros(2, np.int64)
        nc = ek.gen_candidates(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, LATV, 0.25, twait, led_t, led_p, led_s, led_n, cand, nrej)
        wrow[6], wrow[7], wrow[8] = int(nc), int(nrej[0]), int(nrej[1])
        Wr.append(wrow)
        if nc == 0:
            continue
        cw = cand[:nc].copy()
        X = np.zeros((nc, nR, 8))
        ek.grid_exits(t, p, cw, nc, c, w0, tick, LATV, RULES, X)
        sec = cw[:, 10].astype(np.int64)
        R10, R60 = feats[10][2][sec], feats[60][2][sec]
        d_ = cw[:, 1] * (cw[:, 6] - cw[:, 5])
        usd = (w0 + sec * STEP).astype(np.float64)
        kk = np.searchsorted(tks, usd, side="right") - 1
        age = np.where(kk >= 0, (usd - tks[np.maximum(kk, 0)]) / 3.6e6, np.nan)
        share = np.where(R60 > 0, R10 / np.where(R60 > 0, R60, 1.0), np.nan)
        ft = np.column_stack([age, share, cw[:, 8], d_ / cw[:, 8], d_ / (dfl * cw[:, 7]), np.full(nc, dfl), R10, R60])
        C.append(np.column_stack([np.full(nc, coin), np.full(nc, D), np.full(nc, wend), np.full(nc, src), cw, ft]))
        Xs.append(X.astype(np.float64))
        for ri in CH_RULES:
            for rd in (1, 2):
                m = ek.chain_rung(t, p, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, LAD, tick, LATV, 0.25, twait, cw, nc, RULES[ri], rd, chbuf, 0)
                if m > len(chbuf):
                    raise RuntimeError(f"chain buffer overflow {m}")
                if m:
                    CH.append(np.column_stack([np.full(m, len(C) - 1), np.full(m, ri), np.full(m, rd), chbuf[:m]]))
    return sym, C, Xs, CH, REC, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=6):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("E1_ONLY", "").split(",")) - {""}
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
    Cs, Xl, CHs, RECs, Ws, fb = [], [], [], [], [], 0
    nR = len(RULE_NAMES)
    with mp.Pool(nproc) as pool:
        for k, (sym, C, Xs, CH, REC, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            off = sum(len(x) for x in Cs)
            if C:
                Cc = np.concatenate(C)
                Cs.append(Cc)
                Xl.append(np.concatenate(Xs))
                if CH:
                    # the chain rows carry the index of the window block in C; rebase to the index of the candidate in the concatenation
                    sizes = np.cumsum([0] + [len(x) for x in C])
                    for r in CH:
                        blk = int(r[0, 0])
                        r[:, 3] = r[:, 3] + sizes[blk] + off                  # column 3 = the candidate index inside the window
                        CHs.append(r[:, 1:])
            RECs.extend(REC)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, cand {sum(len(x) for x in C)}, {time.time() - t0:.0f} s", flush=True)
    Cc = np.concatenate(Cs) if Cs else np.zeros((0, 4 + len(CAND_COLS) + len(FEAT_COLS)))
    X = np.concatenate(Xl) if Xl else np.zeros((0, nR, 8))
    CHa = np.concatenate(CHs) if CHs else np.zeros((0, 2 + len(CH_COLS)))
    REC = np.concatenate(RECs) if RECs else np.zeros((0, 15))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/run.npz", C=Cc, X=X.astype(np.float64), CH=CHa, REC=REC, W=Wr, syms=np.array([str(s) for s in asyms]),
                        ccols=np.array(("coin", "D", "wend", "src") + CAND_COLS + FEAT_COLS), xcols=np.array(XCOLS), chcols=np.array(("rule", "reading") + CH_COLS), wcols=np.array(WCOLS),
                        rule_names=np.array(RULE_NAMES), rules=RULES, rule_fams=RULE_FAMS, lat=np.array([LATV]))
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, candidates {len(Cc)}, chain rows {len(CHa)}, recon fills {len(REC)}, decoder fallbacks {fb}, lat {LATV} ms, rules {nR}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 6)
    else:
        raise SystemExit(f"unknown command {cmd}")
