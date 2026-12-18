#!/usr/bin/env python3
"""TK-1125 gap rows 7-8, run stage 1 (turbo-critic record spec v3 §6 / the gap list rows 7 and 8): the choices that were read at grid phase +0 only, re-run at +250 / +500 / +750 ms on the P7 engine (`wick_p7_kernel.gen_p7`, 4 ms, maker 0.014 % / taker 0.035 %, one order per price across the coin's windows,
the 1-s grid clock shifted by R3_PHASE, P3's 1-s marks). Tables: `wick_g78_agg.py`.
Owner: «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!» · «повторный вход - не знаю» (re-entry is a measured column only, never a recommended cell).
Thesis (brief): several choices were read at grid phase +0 only (R3, R4, R6, E1 / E2); a choice made at one phase can be a phase fluke, as R2's 17.6 % was (32.4 / 39.9 / 24.9 % at the other phases).

What runs (the same 1 835 armed windows, the E1 ladder W10 s with the coin's own p15 floor, the live centre exit unless a rule is named):
  L0 / L1     the controls: the E1 base (ungated) and R0's gate cell (share >= 0.33 on 10 / 60 s); both equal P1's stored cells fill by fill (`wick_g78_agg.py` checks).
  E1 rules    the exit rules E1 reported at +0 (`wick_e1.build_rules`, parameters as E1; `wick_e2_kernel.walk_rule2` through `gen_p7`'s `rp` row, entries and ledger of the cell's OWN exit times): stop4d (the best by count), stop1d, tstop_a0_b0.25 (trailing stop), ttakeI4V (trailing take (i)) —
              the three that cut UAI 08.11 / SIREN 16.10 / Q 27.10. NOT E1's walk over the centre-exit candidates: a stop frees the one-price ledger earlier, so a stop cell may enter fills the base did not.
  R3 caps     the ungated base with the cap (the refused rung re-armed at the next decision second, as R3's engine) at 6 / 4 / 2, with re-entry (a) off and on, and re-entry alone: R3's cells, which were run on the gate cell at four phases (P7b) but not ungated.
  R4 split    L0's fills with the fills whose reln_30 (prints / s over the last 30 s against the last hour, before t_in - 4 ms: `wick_r4_feats.one_fill`) is above R4's +0 cut (hi 20 %) refused: a post-hoc subset of L0's fills as in R4, with the marks of the kept fills. Every cell's rows carry reln30.
Cells: G78_CELLS = "share:cap:mode:re:rule:r4,..." (rule '-' = the live centre, r4 = the reln_30 cut, > 0 = the derived cell of L0); default = `default_cells()`. Coins: R3_ONLY. Phase: R3_PHASE.
Usage: R3_PHASE=250 R3_TAG=g78-ph250 python wick_g78.py run <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir> [nproc]"""
import os
import sys

os.environ["P3_ENGINE"] = "r3"                               # wick_p3 reads it at import: the R3 driver's windows and the gen_r3 row layout (NETCOL 14)
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r3 as wr
import wick_p7_kernel as pk7
import wick_p3 as p3
import wick_e1 as e1

cf, lv, wo, wb, ek = wr.cf, wr.lv, wr.wo, wr.wb, wr.ek
GATE = 0.33
ARM0 = (1440, 1)                                             # the main selector: armed 24 h after >= 1 known wick (P7's control arm)
R4_CUT = 7.158                                               # R4's +0 cut: reln_30 above its pooled 80th percentile on the E1 base's 1 998 fills (`r4-return-features/filter-cells.csv`, `reln_30 hi 20%`: 400 fills refused)
E1_RULES = ("stop4d", "stop1d", "tstop_a0_b0.25", "ttakeI4V")
FCOLS_G = wr.FCOLS + ("reln30",)
RULEROW = {n: r for n, r in zip(e1.RULE_NAMES, e1.RULES)}
LAT = 4.0


def default_cells():
    """(share, cap, mode, re, rule, r4): L0 and L1 = controls (live centre); E1's four rules; R3's caps on the ungated base; R4's reln_30 cut on L0's fills (derived)."""
    c = [(0.0, 0, 1, 0, "", 0.0), (GATE, 0, 1, 0, "", 0.0)]
    for r in E1_RULES:
        c.append((0.0, 0, 1, 0, r, 0.0))
    for cap in (6, 4, 2):
        c.append((0.0, cap, 1, 0, "", 0.0))
    c.append((0.0, 0, 1, 1, "", 0.0))
    for cap in (6, 4, 2):
        c.append((0.0, cap, 1, 1, "", 0.0))
    c.append((0.0, 0, 1, 0, "", R4_CUT))
    return c


def parse_cells(s):
    if not s:
        return default_cells()
    out = []
    for x in s.split(","):
        a = x.split(":")
        out.append((float(a[0]), int(a[1]), int(a[2]), int(a[3]), "" if a[4] in ("", "-") else a[4], float(a[5])))
    return out


def cell_name(c):
    g, cap, mode, re_, rule, r4 = c
    ex = "live" if not rule else f"e1-{rule}"
    s = f"{ex}-" + ("nogate" if g <= 0 else f"gate{g:g}") + "-" + ("capnone" if cap <= 0 else f"cap{cap}") + f"-re{'on' if re_ else 'off'}"
    if cap > 0 and mode == 0:
        s += "-capdrop"
    if r4 > 0:
        s = f"r4-reln30gt{r4:g}-" + s
    return s


def rp_of(rule):
    rp = np.zeros(16)
    if rule:
        row = RULEROW[rule]
        rp[:len(row)] = row
    return rp


CELLS = parse_cells(os.environ.get("G78_CELLS", ""))
BASE_OF = {}                                                 # derived cell index -> the index of its base cell (same share / cap / re / rule, r4 = 0)
for _k, _c in enumerate(CELLS):
    if _c[5] > 0:
        _b = [j for j, d in enumerate(CELLS) if d[:5] == _c[:5] and d[5] == 0.0]
        assert len(_b) == 1, f"the derived cell {cell_name(_c)} needs exactly one base cell in the list"
        BASE_OF[_k] = _b[0]


def reln30(t, te_fill):
    """R4's reln_30 at te = t_in - 4 ms from the prints of the slice: (prints / s over the last 30 s) / (prints / s over the last hour); NaN with no print in the hour. The slice starts 2 h before the window (WARM), so every fill's hour is in it."""
    te = te_fill - LAT
    i1 = np.searchsorted(t, te, side="left")
    a30 = np.searchsorted(t, te - 30_000.0, side="left")
    a3600 = np.searchsorted(t, te - 3_600_000.0, side="left")
    n30 = (i1 - a30).astype(np.float64)
    n3600 = (i1 - a3600).astype(np.float64)
    with np.errstate(invalid="ignore", divide="ignore"):
        return np.where(n3600 > 0, (n30 / 30.0) / (n3600 / 3600.0), np.nan)


def coin_job(job):
    """`wick_p7.coin_job` with the exit rule per cell, no arms (the main selector's window), and the reln_30 column; a derived cell (R4) is a subset of its base cell's rows."""
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, wr.AI["t_last"]], A[:, wr.AI["depth_sig"]], A[:, wr.AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    nC = len(CELLS)
    led = [(np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(ek.LEDGER), np.zeros(1, np.int64)) for _ in range(nC)]
    rps = [rp_of(c[4]) for c in CELLS]
    out = np.zeros((16384, pk7.NOUT))
    F, Wr = [], []
    twait = 600_000.0
    for D, wend, vf, src in wins:
        D, wend, vf, src = float(D), float(wend), int(vf), int(src)
        kn = wr.known_mask(t_last, D)
        nk = int(kn.sum())
        wrow = [-1, coin, D, wend, src, 0, 0, np.nan, 0, 0, 0, 0, 0]
        ladder = wr.ladder_of(depth[kn]) if nk >= 2 else None
        if ladder is None or nk < wr.MINKNOWN:
            wrow[5] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - wr.WARM)) // wr.STEP) * wr.STEP + wr.PHASE
        t, pe8, nv, ok = tape.slice2(D - wr.WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        ns = (int(t[-1]) - w0) // wr.STEP + 1
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = wr.tick_of(pe8[i0:])
        y, c, sg = wr.grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * wr.STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        sel = np.zeros(ns + 1, np.int8)
        sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, dict(lv.SELECTORS[wo.MAIN_SEL], w=ARM0[0], k=ARM0[1]), predA)
        act = wo.gate_mask(sel, r1, sg, 1.5)
        dfl = float(wb.coin_floor(depth[kn]))
        if not act.any():
            wrow[6], wrow[7], wrow[5] = 0, dfl, 5
            Wr.append(wrow)
            continue
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        lb, lu = wb.rung_arrays(wr.S13, feats, y, c, sg)
        lb, lu = np.ascontiguousarray(lb), np.ascontiguousarray(lu)
        send, smin, smax = lv.second_arrays(t, p, float(w0), wr.LATV, len(c))
        r10a = np.ascontiguousarray(feats[10][2], dtype=np.float64)
        r60a = np.ascontiguousarray(feats[60][2], dtype=np.float64)
        saved = {}
        for k, cl in enumerate(CELLS):
            if cl[5] > 0:
                continue                                     # derived later
            lt, lp, ls, ln = led[k]
            nrej = np.zeros(4, np.int64)
            nc = pk7.gen_p7(t, p, i0, i1, w0, y, c, sg, lb, lu, dfl, act, send, smin, smax, wr.LAD, tick, wr.LATV, 0.25, twait, lt, lp, ls, ln, r10a, r60a, float(cl[0]), int(cl[1]), int(cl[2]), int(cl[3]), rps[k], out, nrej)
            if nc > out.shape[0]:
                raise RuntimeError(f"fill buffer overflow {nc}")
            Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, int(nc), int(nrej[0]), int(nrej[1]), int(nrej[2]), int(nrej[3])])
            if nc:
                rows = out[:nc].copy()
                rl = reln30(t, rows[:, 3])
                saved[k] = (rows, rl)
                if wr.MTM_HOOK is not None:
                    wr.MTM_HOOK(k, t, p, rows)
                F.append(np.column_stack([np.full(nc, k), np.full(nc, coin), np.full(nc, D), np.full(nc, src), rows, rl]))
        for k, kb in BASE_OF.items():
            if kb not in saved:
                Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, 0, 0, 0, 0, 0])
                continue
            rows, rl = saved[kb]
            keep = ~(rl > CELLS[k][5])                       # NaN is kept (no print in the hour: nothing to refuse on)
            nkp = int(keep.sum())
            Wr.append([k, coin, D, wend, src, 0, int(act.sum()), dfl, nkp, 0, 0, 0, 0])
            if nkp:
                rk_ = rows[keep]
                if wr.MTM_HOOK is not None:
                    wr.MTM_HOOK(k, t, p, rk_)
                F.append(np.column_stack([np.full(nkp, k), np.full(nkp, coin), np.full(nkp, D), np.full(nkp, src), rk_, rl[keep]]))
    return sym, F, np.array(Wr, dtype=np.float64).reshape(-1, len(wr.WCOLS)), tape.fallback


wr.CELLS = CELLS                                             # wick_p3.stage_run reads the cells, their names, the columns and the coin job from `wick_r3`
wr.cell_name = cell_name
wr.coin_job = coin_job
wr.FCOLS = FCOLS_G

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        p3.stage_run(*sys.argv[2:7], nproc=int(sys.argv[7]) if len(sys.argv) > 7 else 2)
    else:
        raise SystemExit(f"unknown command {cmd}")
