#!/usr/bin/env python3
"""TK-1125 R5: the owner's exit list applied per STACK on the R2 gated base (1-s grid clock), per coin, month 14.10-13.11.2026. Run stage (tables: `wick_r5_agg.py`).
Owner: «стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «я сказал и то и это, и трейл тейк и трейл стоп» · «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): exits applied per STACK (all open fills of a coin), not per fill, on the gated base, cut the largest drawdown below the gated 17.6 % at >= 90 % of the ex-UAI money (critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R5 and §5).

The BASE is the R2 grid RUN W60 s / floor 2 % of the price / approach share >= 0.33 on windows 5 / 30 s with the gate inside the engine (`wick_r2_kernel.gen_candidates_r2`; branch t3/tk1125-r2-depth-window-gate, 1 472 fills, 51 coins): the windows, the selector, the ladder, the tape slice, the one-price ledger across windows, no re-entry, maker 1.4 bps = 0.014 %,
taker 3.5 bps = 0.035 %, 4 ms are R2's. The fills are fixed once per window; every exit cell walks the SAME fills (an exit does not move an entry; the one-price ledger is re-checked per cell afterwards, `wick_r5_agg.py`).
A CELL is one exit reading (`CELLS`): kind 'stack' = `wick_r5_kernel.stack_walk` (every open same-side fill of the coin in the window is one stack), kind 'fill' = E1 / E2's per-fill `wick_e2_kernel.walk_rule2` as a REFERENCE on the same fills.
Env: R5_ONLY = comma list of symbols; R5_CELLS = comma list of cell names (default all); R5_CAPS = csv of the coin's capital (the E1 base's `base-per-coin.csv`, column `capital`, index `coin`).
Usage: R5_TAG=main python wick_r5.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

os.environ.setdefault("R2_CLOCK", "grid")
os.environ["R2_CELLS"] = "60:2:a0.33@0"                      # the base cell: W 60 s, floor 2 % of the price, approach share >= 0.33 on windows 5 / 30 s (R2 q = 0)

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_burst as wb
import wick_r2 as r2                                          # sets wb.WINDOWS_S = (5, 10, 20, 30, 60, 120) at import
import wick_r2_kernel as k2
import wick_e2 as e2
import wick_e2_kernel as e2k
import wick_r5_kernel as k5
from coin_fit import AI, MINKNOWN, STEP, WARM, grid_filter, known_mask, ladder_of, tick_of

MS0 = r2.MS0
MS1 = r2.MS1
LAT = r2.LAT
LAD = r2.LAD
FCOLS = ("cfg", "coin", "D", "src", "rung", "sd", "ie", "t_in", "p_in", "kx", "t_out", "p_out", "how", "net", "mfe", "mae", "cut", "natf", "level", "centre", "unit", "sec", "t_out0", "net0", "how0", "nsame")
WCOLS = ("coin", "D", "wend", "src", "status", "n_act", "n_cand", "rej_target", "rej_price", "n_nonat")
TAUS = (5.0, 20.0, 80.0)                                     # the centre memory in seconds (gain 1 / tau); 20 s = the base gain 0.05 = the control


def sp(**kw):
    """A stack parameter vector from names: stopcap stoppx stopnat takepx takenat rr avgarm avgoff cutk cutf bea tsa tsb ttk cmode far rgk rgx (the last two: TK-1125 P5d, the stop from the deepest rung)."""
    v = np.zeros(k5.NPAR)
    names = ("stopcap", "stoppx", "stopnat", "takepx", "takenat", "rr", "avgarm", "avgoff", "cutk", "cutf", "bea", "tsa", "tsb", "ttk", "cmode", "far", "rgk", "rgx")
    for k, x in kw.items():
        v[names.index(k)] = x
    if v[k5.P_CUTK] > 0 and v[k5.P_CUTF] == 0:
        v[k5.P_CUTF] = 0.5
    return v


def build_cells():
    """-> list of dict(name, fam, kind, par | rule, tau, ours). `ours` = the reading is the executor's, not the owner's words."""
    cells = []

    def add(name, fam, par, tau=0.0, ours=False, note=""):
        cells.append(dict(name=name, fam=fam, kind="stack", par=par, tau=tau, ours=ours, note=note))

    add("ctrl-live", "CTRL", sp(), 0.0, False, "the gated base: the live centre, no stack rule (reconciles to R2's 1 472 fills)")
    for x in (0.5, 1, 2, 3, 5, 8):
        add(f"stk-stopcap{x:g}", "STOP-cap", sp(stopcap=x), 0.0, False, "stack stop on the stack's loss in % of the coin's capital (critic §5.1)")
    for x in (1, 2, 4, 8):
        add(f"stk-stoppx{x:g}", "STOP-px", sp(stoppx=x), 0.0, True, "stack stop x % beyond the stack's average price")
    for x in (2, 4, 8):
        add(f"stk-stopnat{x:g}", "STOP-nat", sp(stopnat=x), 0.0, True, "stack stop x NATR beyond the stack's average price")
    for x in (0.25, 0.5, 1, 2, 4):
        add(f"stk-takepx{x:g}", "TAKE-px", sp(takepx=x), 0.0, True, "stack take at the average price x % in profit (the owner's «выход по прибыль(какой то)» read as a percent)")
    for x in (0.5, 1, 2):
        add(f"stk-takenat{x:g}", "TAKE-nat", sp(takenat=x), 0.0, True, "stack take at x NATR in profit («выход по натру»)")
    for s in (1, 2, 4):
        for rr in (1, 2):
            add(f"stk-rr-px{s:g}-{rr:g}", "RR-px", sp(stoppx=s, rr=rr), 0.0, True, "risk-reward: stop s % beyond the average price, take rr x s % in profit")
    for s in (2, 4):
        for rr in (1, 2):
            add(f"stk-rr-nat{s:g}-{rr:g}", "RR-nat", sp(stopnat=s, rr=rr), 0.0, True, "risk-reward in NATR: stop s NATR, take rr x s NATR")
    for a in (2, 3, 4):
        for off in (0.0, 0.028):
            add(f"stk-avg{a}-off{off:g}", "AVG", sp(avgarm=a, avgoff=off), 0.0, True, "exit at the stack's average price (from the a-th open fill; offset 0.028 % = the round trip of both maker fees)")
    for k in (2, 3, 4, 6):
        add(f"stk-cut{k}", "CUT", sp(cutk=k), 0.0, False, "size cut: half of every open fill leaves (market) when the k-th rung of the stack fills (critic §5.1 / §5.4)")
    for a in (0.25, 0.5, 1, 2):
        add(f"stk-be{a:g}", "BE", sp(bea=a), 0.0, False, "breakeven at the stack's average price + both fees after a % in profit (critic §5.5)")
    for a in (0.5, 1, 2):
        for b in (0.25, 0.5, 1):
            add(f"stk-ts{a:g}-{b:g}", "TS", sp(tsa=a, tsb=b), 0.0, False, "trailing stop: b % behind the best print once a % in profit")
    for k in (0.25, 0.5, 1, 2):
        add(f"stk-tti{k:g}", "TT-i", sp(ttk=k), 0.0, False, "trailing take (i): the take follows the worst print + k %, the first bounce is the exit")
    for tau in TAUS:
        add(f"stk-mem{tau:g}", "CTR-mem", sp(), tau, False, "the exit target is the centre with memory tau s (entries unchanged); 20 s = the control")
    add("stk-frozen", "CTR-frozen", sp(cmode=1), 0.0, False, "the centre frozen at the decision second of the fill, no closer")
    for x in (2, 5):
        add(f"stk-frozen-stopcap{x:g}", "CTR-frozen", sp(cmode=1, stopcap=x), 0.0, False, "frozen centre with a closer: the stack stop x % of the capital")
    for m in (1.5, 2, 3):
        add(f"stk-far{m:g}", "CTR-far", sp(far=m), 0.0, True, "half at the live centre, half at the far target = entry + m x (entry -> centre distance)")
    # together («по отдельности и вместе»)
    for sc in (2, 5):
        for tk in (0.5, 1, 2):
            add(f"tog-stopcap{sc}+takepx{tk:g}", "TOG-stop+take", sp(stopcap=sc, takepx=tk), 0.0, False, "stop x take on one stack")
    for sc in (2, 5):
        add(f"tog-stopcap{sc}+ts1-0.5", "TOG-stop+trail", sp(stopcap=sc, tsa=1, tsb=0.5), 0.0, False, "stop x trailing stop")
        add(f"tog-stopcap{sc}+tti1", "TOG-stop+trail", sp(stopcap=sc, ttk=1), 0.0, False, "stop x trailing take (i)")
    for tk in (1, 2):
        add(f"tog-takepx{tk}+ts1-0.5", "TOG-take+trail", sp(takepx=tk, tsa=1, tsb=0.5), 0.0, False, "take x trailing stop")
    add("tog-takepx1+tti1", "TOG-take+trail", sp(takepx=1, ttk=1), 0.0, False, "take x trailing take (i)")
    for sc in (2, 5):
        add(f"tog-stopcap{sc}+takepx1+ts1-0.5", "TOG-stop+take+trail", sp(stopcap=sc, takepx=1, tsa=1, tsb=0.5), 0.0, False, "stop x take x trailing stop on one stack")
    add("tog-stopcap5+takepx2+tti1", "TOG-stop+take+trail", sp(stopcap=5, takepx=2, ttk=1), 0.0, False, "stop x take x trailing take (i)")
    add("tog-be0.5+takepx1", "TOG-other", sp(bea=0.5, takepx=1), 0.0, False, "breakeven x take")
    add("tog-be0.5+stopcap5", "TOG-other", sp(bea=0.5, stopcap=5), 0.0, False, "breakeven x stop")
    add("tog-cut3+stopcap5", "TOG-other", sp(cutk=3, stopcap=5), 0.0, False, "size cut x stop")
    add("tog-cut3+be0.5", "TOG-other", sp(cutk=3, bea=0.5), 0.0, False, "size cut x breakeven")
    add("tog-all", "TOG-all", sp(stopcap=5, takepx=2, tsa=1, tsb=0.5, bea=0.5, cutk=3), 0.0, False, "stop 5 % + take 2 % + trailing stop + breakeven + cut at the 3rd rung on one stack")
    # per-fill references (E1 / E2, the same fills): the rows the critic's table §1.2 names, the owner's two trailing words together, and the E2 percent / NATR / centre readings
    R = e2.row
    refs = [("ref-stop2d", R(stop=2)), ("ref-stop4d", R(stop=4)), ("ref-cut2d", R(cut=2)), ("ref-take0.5d", R(tm=1, tx=0.5)), ("ref-take2V", R(tm=2, tx=2)),
            ("ref-tstop_a0_b0.25", R(ta=0, tb=0.25)), ("ref-tstop_a0.25_b0.5", R(ta=0.25, tb=0.5)), ("ref-ttakeI4V", R(tti=4)), ("ref-ttakeI2V", R(tti=2)), ("ref-ttakeII_f0.5_k2V", R(ttf=0.5, ttk=2)),
            ("ref-be0.25d", R(be=0.25)), ("ref-tstop+ttakeI+ttakeII", R(ta=0.25, tb=0.5, tti=2, ttf=0.5, ttk=2)),
            ("ref-takepct0.5", R(tm=3, tx=0.5)), ("ref-takepct1", R(tm=3, tx=1.0)), ("ref-nstop4N", R(sn=4)), ("ref-nstop8N", R(sn=8)), ("ref-ntake1N", R(tm=4, tx=1)), ("ref-ntake2N", R(tm=4, tx=2)),
            ("ref-rr_s2d_k2", R(stop=2, tm=1, tx=4)), ("ref-nrr_a2N_k1", R(sn=2, tm=4, tx=2)), ("ref-ctrfrz30s", R(cm=1, cf=30)), ("ref-ctrpart50", R(cm=2, cf=0.5))]
    for nm, r in refs:
        cells.append(dict(name=nm, fam="REF", kind="fill", par=None, rule=r, tau=0.0, ours=False, note="E1 / E2 per-fill reading on the same fills"))
    return cells


def selected_cells():
    cs = build_cells()
    only = set(os.environ.get("R5_CELLS", "").split(",")) - {""}
    if only:
        cs = [c for c in cs if c["name"] in only]
    return cs


CELLS = selected_cells()


def load_caps():
    path = os.environ.get("R5_CAPS", "")
    if not path:
        return {}
    import pandas as pd
    b = pd.read_csv(path).set_index("coin")
    return {str(k): float(v) for k, v in b.capital.items()}


def coin_job(job):
    sym, coin, A, ev, rank_c, wins, caps = job
    import setups
    tape = wo.Tape(sym)
    nb = setups.coin_bars(sym)
    natr = nb[0] if nb is not None else np.zeros(0, np.float32)
    cap_usd = float(caps.get(sym, 0.0))
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    cand = np.zeros((256, len(k2.CAND_COLS)))
    led_t, led_p, led_s, led_n = np.zeros(r2.ek.LEDGER), np.zeros(r2.ek.LEDGER), np.zeros(r2.ek.LEDGER), np.zeros(1, np.int64)
    nC = len(CELLS)
    rules = np.array([c["rule"] for c in CELLS if c["kind"] == "fill"], dtype=np.float64).reshape(-1, e2k.NP2)
    ridx = [i for i, c in enumerate(CELLS) if c["kind"] == "fill"]
    cell = r2.CELLS[0]
    F, Wr = [], []
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [coin, D, wend, src, 0, 0, 0, 0, 0, 0]
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < MINKNOWN:
            wrow[4] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[4] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        n = len(t)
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
        wrow[5] = int(act.sum())
        ns1 = len(c)
        send, smin, smax = lv.second_arrays(t, p, float(w0), LAT, ns1)
        a_, b_ = r2.SHP[cell["gate"][2]]
        Rb = feats[b_][2]
        with np.errstate(invalid="ignore", divide="ignore"):
            share = np.where(Rb > 0, feats[a_][2] / np.where(Rb > 0, Rb, 1.0), np.nan)
        lb, lu = wb.rung_arrays(dict(r2.S13, W=cell["W"]), feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        gs = np.ascontiguousarray(cell["floor"] / 100.0 * c)
        with np.errstate(invalid="ignore"):
            act_c = np.where(share >= cell["gate"][1], act, 0).astype(act.dtype)
        if not act_c.any():
            wrow[4] = 5
            Wr.append(wrow)
            continue
        nrej = np.zeros(2, np.int64)
        nc = k2.gen_candidates_r2(t, p, i0, i1, w0, y, c, gs, lb, lu, 1.0, 0.0, act_c, send, smin, smax, LAD, tick, LAT, led_t, led_p, led_s, led_n, cand, nrej)
        if nc > len(cand):
            raise RuntimeError(f"candidate buffer overflow {nc}")
        wrow[6], wrow[7], wrow[8] = int(nc), int(nrej[0]), int(nrej[1])
        if nc == 0:
            Wr.append(wrow)
            continue
        cw = cand[:nc].copy()
        o = np.argsort(cw[:, 2], kind="stable")
        cw = np.ascontiguousarray(cw[o])
        sec = cw[:, 10].astype(np.int64)
        usd = (w0 + sec * STEP).astype(np.float64)
        mi = ((usd - lv.T0_MS) // 60_000).astype(np.int64)
        okm = (mi >= 0) & (mi < len(natr))
        nat = np.where(okm, natr[np.clip(mi, 0, max(len(natr) - 1, 0))] if len(natr) else np.nan, np.nan)
        natf = np.ascontiguousarray(nat, dtype=np.float64)
        wrow[9] = int(np.isnan(natf).sum())
        Wr.append(wrow)
        sdv = cw[:, 1]
        nsame = np.zeros(nc)
        for i in range(nc):                                                      # same-side fills of the window open at the entry under the base exit (the base stack depth)
            nsame[i] = float(((cw[:i, 1] == sdv[i]) & (cw[:i, 12] > cw[i, 3])).sum())
        taus = {}
        for tau in TAUS:
            taus[tau] = np.ascontiguousarray(k5.centre_tau(y, sg, 1.0 / tau))
        cwe = np.zeros((nc, 17))
        cwe[:, :14] = cw[:, :14]
        cwe[:, 14] = nat * cw[:, 4]
        cwe[:, 15] = np.nan
        cwe[:, 16] = np.nan
        Xr = np.zeros((nc, max(len(rules), 1), 8))
        if len(rules):
            e2k.grid_exits2(t, p, cwe, nc, c, w0, tick, LAT, rules, Xr)
        for i, cl in enumerate(CELLS):
            if cl["kind"] == "fill":
                X = Xr[:, ridx.index(i), :]
            else:
                X = np.zeros((nc, 8))
                if cl["tau"] > 0:
                    k5.stack_walk(t, p, n, tick, LAT, taus[cl["tau"]], False, w0, cw, nc, natf, cap_usd, cl["par"], X)
                else:
                    k5.stack_walk(t, p, n, tick, LAT, c, True, w0, cw, nc, natf, cap_usd, cl["par"], X)
            F.append(np.column_stack([np.full(nc, i), np.full(nc, coin), np.full(nc, D), np.full(nc, src), cw[:, 0], cw[:, 1], cw[:, 2], cw[:, 3], cw[:, 4], X[:, 0], X[:, 1], X[:, 2], X[:, 3], X[:, 4], X[:, 5], X[:, 6], X[:, 7],
                                      natf, cw[:, 5], cw[:, 6], cw[:, 8], cw[:, 10], cw[:, 12], cw[:, 13], cw[:, 16], nsame]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS)), tape.fallback


def build_jobs(attrs_path, events_path, watch_path, srcd):
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("R5_ONLY", "").split(",")) - {""}
    caps = load_caps()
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
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [1, 2, 3, 4]], caps))
    jobs.sort(key=lambda j: -len(j[5]))
    return jobs, asyms


def stage_run(attrs_path, events_path, watch_path, srcd, outd, nproc=6):
    assert LAT == 4.0, f"latency {LAT}"
    jobs, asyms = build_jobs(attrs_path, events_path, watch_path, srcd)
    nwin = int(sum(len(j[5]) for j in jobs))
    print(f"R5: base W60 / floor 2 % / approach share >= 0.33 on 5 / 30 s (grid clock), windows {nwin} on {len(jobs)} coins, cells {len(CELLS)} ({sum(c['kind'] == 'stack' for c in CELLS)} stack, {sum(c['kind'] == 'fill' for c in CELLS)} per-fill references)", flush=True)
    t0 = time.time()
    Fs, Ws, fb = [], [], 0
    with mp.get_context("fork").Pool(nproc) as pool:
        for k, (sym, Fa, Wr, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fill rows {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("R5_TAG", "main")
    np.savez_compressed(f"{outd}/run-{tag}.npz", F=F, W=Wr, fcols=np.array(FCOLS), wcols=np.array(WCOLS), cfgs=np.array([c["name"] for c in CELLS]), fams=np.array([c["fam"] for c in CELLS]), kinds=np.array([c["kind"] for c in CELLS]),
                        ours=np.array([c["ours"] for c in CELLS]), notes=np.array([c["note"] for c in CELLS]), syms=np.array([str(s) for s in asyms]))
    print(f"run {tag}: cells {len(CELLS)}, coins {len(jobs)}, windows {nwin}, fill rows {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


def warm_up():
    """Compile the walker before the pool forks (one numba cache)."""
    rng = np.random.default_rng(1)
    n = 3000
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.int64) + 1_790_000_000_000
    p = 100.0 + np.cumsum(rng.normal(0, 0.02, n))
    cand = np.zeros((2, 18))
    cand[0, :] = [0, 1, 100, t[100], p[100], p[100], p[100] + 0.5, 0.1, 0.1, p[100] + 0.5, 5, 0, 0, 0, 0, 0, 0, 0]
    cand[1, :] = cand[0]
    cand[1, 2] = 200
    cand[1, 3] = t[200]
    gc = np.full(int((t[-1] - t[0]) // 1000) + 10, p[0])
    X = np.zeros((2, 8))
    for par in (sp(), sp(far=2, stopcap=1, takepx=1, tsa=1, tsb=1, bea=1, cutk=2, ttk=1, avgarm=2)):
        k5.stack_walk(t, p, n, 0.01, 4.0, gc, True, int(t[0]), cand, 2, np.full(2, 0.01), 1000.0, par, X)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        warm_up()
        stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 6)
    else:
        raise SystemExit(f"unknown command {cmd}")
