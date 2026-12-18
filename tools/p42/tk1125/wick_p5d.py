#!/usr/bin/env python3
"""TK-1125 round-2 P5d: stops FROM THE RUNG (the stop sized from the coin's ladder, not a doubling grid) on the STORED fills of ONE base cell at ONE grid phase (the grid clock, month 14.10-13.11.2026). Run stage (tables: `wick_p5d_agg.py`).
Owner: «4% зачем стоп тестировал» · «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): the stop grid 1 / 2 / 4 / 8 % beyond the stack's average entry price was a doubling grid, not sized from the wicks. A stop placed a fixed distance beyond the coin's deepest ladder rung (the rung depth known at the decision second, from the ladder in force) should cut the tail without cutting normal wicks.

The fills are NOT regenerated: they are the stored `ctrl-live` rows of a P5 / P5b run file (`wick_p5.py`: the engine's own fills, one order per price across windows, no re-entry, maker 1.4 bps = 0.014 %, taker 3.5 bps = 0.035 %, 4 ms). Per stored window the tape slice, the tick and the 1-s centre grid are rebuilt as `wick_p5.coin_job` builds them
(`slice2(D - WARM, wend + TIMEOUT + 60 s)`, `grid_filter`), the candidate rows of the walker are rebuilt from the stored columns (rung, side, ie, t_in, p_in, level, centre, sigma, unit, sec, exit of the engine) and the target = tick_round(centre) (the engine's `f = 1`), and every cell walks them with `wick_r5_kernel.stack_walk`
(every open same-side fill of the coin in the window is one stack). RECONCILE in the run (printed and saved): the rebuilt `ctrl-live` against the stored `ctrl-live` rows (exit index, time, net, how), and `stk-stopcap2` / `stk-stoppx4` against the stored rows of the same name when the stored file has them.

The deepest rung of a fill, from its own decision second (no look-ahead; the ladder is the burst's, `wick_burst.MULT['V']` = the multiples j x V beyond the running extreme): level_j = base - sd x j x unit (floored / ceiled to the tick); the base is not stored, so base = level + sd x j_r x unit (j_r = the fill's rung multiple, error under one tick) and
deepest = level - sd x (j_max - j_r) x unit, rounded outward to the tick; D = sd x (centre - deepest) is the deepest rung's distance from the centre of the decision second. Every rung of the ladder (all ten multiples) is placed whenever the ladder is in force (the floor gate keeps only the shallow ones out), so the deepest one is a known price.
Cells (P5D_STACK, names as below): `stk-rgk{k}` = the stop k x D beyond the deepest rung; `stk-rgx{x}` = x % of the deepest rung's price beyond it; the reference cells `ctrl-live`, `stk-stopcap2`, `stk-stoppx4` of R5's grid. A rung stop is a taker order 4 ms after the trigger that closes the whole stack (how 19); the trigger is the first print at or beyond the stop level of ANY open fill of the stack.
Usage: P5_ENGINE=r2|r3 P5_CELL=<the base cell of the stored file> P5_PHASE=<ms> P5_TAG=ph<ms> P5_CAPS=<capitals.csv> python wick_p5d.py run <stored run npz> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p5 as p5                                          # the engine modules for the constants, the walker, the 1-s marks (its env: P5_ENGINE / P5_CELL / P5_PHASE / P5_CAPS)
import wick_only as wo
import wick_p3_kernel as pk
import wick_r5 as r5
import wick_r5_kernel as k5
import coin_fit as cf
from coin_fit import STEP, WARM, grid_filter, tick_of

ENGINE, PHASE, LAT, MS0, MS1, OFF, NS, FCOLS, MCOLS = p5.ENGINE, p5.PHASE, p5.LAT, p5.MS0, p5.MS1, p5.OFF, p5.NS, p5.FCOLS, p5.MCOLS
LAD = p5.wr.LAD                                               # the ladder multiples of the base (S13 = the V family: 0.5 1 1.5 2 3 4 6 8 12 16)
MAXM = float(LAD.max())
RG_K = (0.25, 0.5, 1.0)                                       # the margin k x D beyond the deepest rung (D = its distance from the centre)
RG_X = (0.5, 1.0)                                             # the fixed margin in % of the deepest rung's price
REFS = ("ctrl-live", "stk-stopcap2", "stk-stoppx4")
GCOLS = ("coin", "D", "t_in", "rung", "sd", "p_in", "level", "centre", "deep", "Dd")


def build_cells():
    allc = {c["name"]: c for c in r5.build_cells() if c["kind"] == "stack"}
    cells = [allc[n] for n in REFS]
    for k in RG_K:
        cells.append(dict(name=f"stk-rgk{k:g}", par=r5.sp(rgk=k), note=f"stop {k:g} x D beyond the deepest rung"))
    for x in RG_X:
        cells.append(dict(name=f"stk-rgx{x:g}", par=r5.sp(rgx=x), note=f"stop {x:g} % beyond the deepest rung"))
    only = set(os.environ.get("P5D_STACK", "").split(",")) - {""}
    return [c for c in cells if not only or c["name"] in only]


CELLS = build_cells()
G = {}                                                         # shared, set before the fork: the stored run file


def load_stored(path):
    z = np.load(path, allow_pickle=True)
    fc = [str(c) for c in z["fcols"]]
    cf0 = [str(c) for c in z["cfgs"]]
    G["fc"] = {c: i for i, c in enumerate(fc)}
    G["cfgs"] = cf0
    G["syms"] = [str(s) for s in z["syms"]]
    G["F"] = z["F"]
    G["W"] = z["W"]
    G["base"] = str(z["base"][0])
    G["phase"] = int(z["phase"][0])
    assert G["phase"] == PHASE, f"stored phase {G['phase']} != P5_PHASE {PHASE}"
    assert G["base"].startswith(ENGINE + ":"), f"stored base {G['base']} vs engine {ENGINE}"
    assert fc == list(FCOLS), "the stored fill columns differ from wick_p5.FCOLS"


def deepest_rung(rung, sd, level, unit, centre, tick):
    """The deepest ladder rung of each fill (price) and its distance from the centre of the decision second, from the fill's own rung data (module docstring)."""
    jr = LAD[rung.astype(np.int64)]
    raw = level - sd * (MAXM - jr) * unit
    deep = np.where(sd > 0, np.floor(raw / tick + 1e-9) * tick, np.ceil(raw / tick - 1e-9) * tick)
    return deep, sd * (centre - deep)


def coin_job(cid):
    sym = G["syms"][cid]
    c_ = G["fc"]
    F0 = G["F"]
    Wm = G["W"]
    caps = p5.load_caps()
    cap_usd = float(caps.get(sym, 0.0))
    Fc = F0[(F0[:, c_["cfg"]] == 0) & (F0[:, c_["coin"]] == cid)]
    wend = {(int(r[0]), float(r[1])): float(r[2]) for r in Wm if int(r[0]) == cid}
    tape = wo.Tape(sym)
    ncell = len(CELLS)
    ser_u = [np.zeros(NS) for _ in CELLS]
    ser_s = [np.zeros(NS) for _ in CELLS]
    nmarks = [0] * ncell
    nfill = [0] * ncell
    F, Gr = [], []
    rec = np.zeros((ncell, 4))                                  # per cell: fills compared with the stored rows of the same name, exit index equal, time equal, net equal
    stored_idx = [G["cfgs"].index(cl["name"]) if cl["name"] in G["cfgs"] else -1 for cl in CELLS]
    keys = np.unique(Fc[:, [c_["D"], c_["src"]]], axis=0)
    for D, src in keys:
        R = Fc[(Fc[:, c_["D"]] == D) & (Fc[:, c_["src"]] == src)]
        R = R[np.argsort(R[:, c_["ie"]], kind="stable")]
        nc = len(R)
        we = wend[(cid, float(D))]
        t, pe8, nv, ok = tape.slice2(D - WARM, we + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            raise RuntimeError(f"{sym} window D {D}: the tape slice failed (ok {ok}, {len(t)} prints)")
        w0 = ((int(D - WARM)) // STEP) * STEP + PHASE
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        n = len(t)
        i0 = int(np.searchsorted(t, D, side="left"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        sd, lvl, cen = R[:, c_["sd"]], R[:, c_["level"]], R[:, c_["centre"]]
        x = lvl + 1.0 * (cen - lvl)
        tgt = np.where(sd > 0, np.ceil(x / tick - 1e-9) * tick, np.floor(x / tick + 1e-9) * tick)      # `levers.tick_round` of the engine's target (f = 1)
        cw = np.zeros((nc, 18))
        for j, v in enumerate((R[:, c_["rung"]], R[:, c_["sd"]], R[:, c_["ie"]], R[:, c_["t_in"]], R[:, c_["p_in"]], R[:, c_["level"]], R[:, c_["centre"]], R[:, c_["sigma"]], R[:, c_["unit"]], tgt, R[:, c_["sec"]])):
            cw[:, j] = v
        cw[:, 11], cw[:, 12], cw[:, 13], cw[:, 16] = R[:, c_["kx0"]], R[:, c_["t_out0"]], R[:, c_["net0"]], R[:, c_["how0"]]
        cw[:, 14] = np.nan
        cw[:, 15] = np.nan
        cw[:, 17] = np.nan
        deep, Dd = deepest_rung(cw[:, 0], cw[:, 1], cw[:, 5], cw[:, 8], cw[:, 6], tick)
        rg = np.ascontiguousarray(np.column_stack([deep, Dd]))
        Gr.append(np.column_stack([np.full(nc, cid), np.full(nc, D), cw[:, 3], cw[:, 0], cw[:, 1], cw[:, 4], cw[:, 5], cw[:, 6], deep, Dd]))
        natf = np.full(nc, np.nan)
        for i, cl in enumerate(CELLS):
            X = np.zeros((nc, 8))
            k5.stack_walk(t, p, n, tick, LAT, c, True, w0, cw, nc, natf, cap_usd, cl["par"], X, rg)
            fmin = np.empty(nc)
            nmarks[i] += pk.mtm_add(t, p, float(MS0), OFF, cw[:, 2].astype(np.int64), X[:, 0].astype(np.int64), cw[:, 1].astype(np.float64), cw[:, 4].astype(np.float64), X[:, 4].astype(np.float64), ser_u[i], ser_s[i], fmin)
            nfill[i] += nc
            if stored_idx[i] >= 0:                              # the stored rows of this cell in the same window and the same order
                S = F0[(F0[:, c_["cfg"]] == stored_idx[i]) & (F0[:, c_["coin"]] == cid) & (F0[:, c_["D"]] == D) & (F0[:, c_["src"]] == src)]
                S = S[np.argsort(S[:, c_["ie"]], kind="stable")]
                assert len(S) == nc and np.array_equal(S[:, c_["ie"]], cw[:, 2]), "stored rows differ in count or order"
                rec[i] += [nc, int((S[:, c_["kx"]] == X[:, 0]).sum()), int((S[:, c_["t_out"]] == X[:, 1]).sum()), int((np.abs(S[:, c_["net"]] - X[:, 4]) < 1e-6).sum())]
            F.append(np.column_stack([np.full(nc, i), np.full(nc, cid), np.full(nc, D), np.full(nc, src), cw[:, 0], cw[:, 1], cw[:, 2], cw[:, 3], cw[:, 4], X[:, 0], X[:, 1], X[:, 2], X[:, 3], X[:, 4], X[:, 5], X[:, 6], X[:, 7],
                                      cw[:, 5], cw[:, 6], cw[:, 8], cw[:, 10], cw[:, 12], cw[:, 13], cw[:, 16], R[:, c_["nsame"]], cw[:, 7], cw[:, 11]]))
    Fa = np.concatenate(F) if F else np.zeros((0, len(FCOLS)))
    Ga = np.concatenate(Gr) if Gr else np.zeros((0, len(GCOLS)))
    M = []
    for i in range(ncell):
        real = np.cumsum(ser_s[i])
        dm = pk.drawdown(real + ser_u[i])[0]
        dr = pk.drawdown(real)[0]
        M.append([i, cid, dm, dr, float(ser_u[i].min()), nmarks[i], nfill[i]])
    return sym, Fa, Ga, np.array(M, dtype=np.float64).reshape(-1, len(MCOLS)), tape.fallback, rec


def stage_run(path, outd, nproc=1):
    assert LAT == 4.0, f"latency {LAT}"
    load_stored(path)
    ids = [int(x) for x in np.unique(G["F"][G["F"][:, G["fc"]["cfg"]] == 0][:, G["fc"]["coin"]])]
    nfills = {i: int(((G["F"][:, G["fc"]["cfg"]] == 0) & (G["F"][:, G["fc"]["coin"]] == i)).sum()) for i in ids}
    ids.sort(key=lambda i: -nfills[i])
    only = set(os.environ.get("P5_ONLY", "").split(",")) - {""}
    if only:
        ids = [i for i in ids if G["syms"][i] in only]
    print(f"P5d: engine {ENGINE}, stored base {G['base']}, phase +{PHASE} ms, coins {len(ids)}, fills {sum(nfills[i] for i in ids)}, cells {[c['name'] for c in CELLS]}, ladder max multiple {MAXM:g}", flush=True)
    t0 = time.time()
    Fs, Gs, Ms, fb = [], [], [], 0
    rec = np.zeros((len(CELLS), 4))
    with mp.get_context("fork").Pool(nproc) as pool:
        for k, (sym, Fa, Ga, Mr, f, r) in enumerate(pool.imap_unordered(coin_job, ids, chunksize=1)):
            Fs.append(Fa)
            Gs.append(Ga)
            Ms.append(Mr)
            fb += f
            rec += r
            print(f"{k + 1} / {len(ids)} {sym}: fill rows {len(Fa)}, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs)
    Gm = np.concatenate(Gs)
    Mm = np.concatenate(Ms)
    os.makedirs(outd, exist_ok=True)
    tag = os.environ.get("P5_TAG", f"ph{PHASE}")
    np.savez_compressed(f"{outd}/run-{ENGINE}-{tag}.npz", F=F, W=G["W"], M=Mm, G=Gm, gcols=np.array(GCOLS), fcols=np.array(FCOLS), wcols=np.array(p5.WCOLS), mcols=np.array(MCOLS), cfgs=np.array([c["name"] for c in CELLS]), syms=np.array(G["syms"]),
                        base=np.array([G["base"]]), phase=np.array([PHASE]), reconcile=rec)
    for i, cl in enumerate(CELLS):
        if rec[i, 0] > 0:
            print(f"RECONCILE {cl['name']}: fills {int(rec[i, 0])}, exit index equal {int(rec[i, 1])}, exit time equal {int(rec[i, 2])}, net equal {int(rec[i, 3])}", flush=True)
    print(f"run {tag}: base {G['base']}, cells {len(CELLS)}, coins {len(ids)}, fill rows {len(F)}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "run":
        stage_run(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 1)
    else:
        raise SystemExit(f"unknown command {sys.argv[1]}")
