#!/usr/bin/env python3
"""TK-1125 round-2 P5b tables: the owner's six exits, each alone and stacked, on the fills of R0's gate cell and of W10s10 at the four grid phases (runs: `wick_p5.py` with P5_STACK = every stack cell of R5, `run_wick_p5b.sh`).
Owner: «стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Usage:  python wick_p5b_agg.py <run dir: run-r2-ph<P>.npz (W10s10), run-r3-ph<P>.npz (R0's gate cell)> <wick-only dir (e1-exit-grid/, p1-phases-r2/)> <out dir> <capitals.csv> [nproc]        (argv[3] = the out dir: `wick_p1r2_agg` reads argv[1:4] at import)        (numpy + pandas on srv; minutes)

Definitions, fixed here BEFORE the numbers were read (every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered; the tail rule, the null, the capital, the episodes and the book are `wick_p1r2_agg.py` / `wick_p4_agg.py` verbatim):
  base           W10s10 = W10 / p15 floor / share >= 0.33 on 10 / 60 s as a per-second mask (R2 engine); r0 = R0's gate cell (the gate on the fill, R3 engine). The stack cells walk the SAME fills (`ctrl-live` = every parameter 0 reproduces the engine's t_out and net).
  exit families  stop = stk-stopcap* (stack loss in % of the coin's capital, R5's reading of the owner's word), stk-stoppx*, stk-stopnat*; take = stk-takepx*, stk-takenat*; trail stop = stk-ts*; trail take = stk-tti*; breakeven = stk-be*; size cut = stk-cut*;
                 together = tog-*; the rest of R5's stack cells (risk-reward rr, average-price exit avg, centre memory / frozen / far) are in the csv, not in the exit tables. R5's parameters, no new grid.
  tail           largest MTM drawdown (1-s marks) and largest realised drawdown, % of the coin's one capital (the E1 base's), the worst coin; ten worst episodes ex-UAI (loss pp); episodes < -2 % ex-UAI; book drawdown in % of the book's capital.
  the §1.2 rule  per base, phase and cell against the episode-level random refusal of the same phase's ungated reference at the BASE's own fill share q = 1 - fills(ctrl-live) / fills(reference) (1 000 draws, seed 7; an exit keeps the fills): «lower» = below the null's p5 on
                 (i) episodes < -2 % ex-UAI or (ii) the ten worst episodes ex-UAI. The money column against the same null's p5 / p95.
  money-matched  ADDED after a dry run on 7 of the 8 runs showed that the lowest-drawdown cells keep 0 - 15 % of the money (any refusal lowers a realised drawdown, the critic's §1.2 first bullet): per cell and phase the SAME base's fills (ctrl-live) are refused at random,
                 episode level, at q_m = 1 - money(cell) / money(ctrl-live) (ex-UAI money, clipped to 0..1; 1 000 draws, seed 7), so the null keeps the cell's money in expectation. «Selective» = the cell's (i) episodes < -2 % ex-UAI or (ii) ten worst episodes ex-UAI below that null's p5
                 (mine, a supplement to the critic's rule, which uses q of the fill share). A cell below the §1.2 null but not below the money-matched one cuts the tail only as much as losing the same money at random would.
  money          ex-UAI money % of the same-phase reference (the E1 base's fills at that phase) and % of the same base without an exit (ctrl-live): the cost column.
  the stack stop `stk-stopcap2` (the stack stop at 2 % of the coin's capital, P5's cell) is the yardstick: a cell DOMINATES it at a base-phase when its largest MTM drawdown <= the stop's AND its money % of the same base without an exit >= the stop's (weak);
                 strict adds: its ten worst episodes ex-UAI <= the stop's. Count over the 8 base-phases (2 bases x 4 phases).
  picks          per exit family, over its R5 cells, three cells (the first two written before the numbers, the third after the dry run, see money-matched): the money-first pick = most weak dominations of the stack stop (of 8), ties: the higher mean money % of the base without an exit, ties: the lower mean largest MTM drawdown;
                 the tail-first pick = the lowest mean largest MTM drawdown over the 8 base-phases, ties: the higher mean money. the selective-first pick = the most base-phases (of 8) where the cell is «selective», ties: the lower mean largest MTM drawdown.
                 A pick is a description of the grid, not a selection of a trading cell (nothing registered).
  exits counted  per cell: stack stops (how 8 / 9 / 17), takes (7), trailing stops (12), trailing takes (10), breakevens (13), cut fills; fills entered after a taker stack close (8 / 9 / 12 / 13 / 17) of the same coin, side and window (the ladder is not switched off).
"""
import multiprocessing as mp
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as p1
import wick_p4_agg as p4
from wick_e1_metrics import POS, MS0, MS1

UAI = p1.UAI
PH = (0, 250, 500, 750)
BASES = {"W10s10": ("r2", "W10s10 (W10 / p15 / share 10 / 60 s)"), "r0": ("r3", "R0 gate cell (the gate on the fill)")}
YARD = "stk-stopcap2"
TOGREF = "tog-stopcap2+takepx2"
STOPS = (8, 9, 17)
TAKER_CLOSE = (8, 9, 12, 13, 17)
f1, f2 = p4.f1, p4.f2


def family(name):
    if name == "ctrl-live":
        return "ctrl"
    if name.startswith("tog-"):
        return "together"
    for pre, fam in (("stk-stopcap", "stop"), ("stk-stoppx", "stop"), ("stk-stopnat", "stop"), ("stk-takepx", "take"), ("stk-takenat", "take"), ("stk-ts", "trail stop"), ("stk-tti", "trail take"), ("stk-be", "breakeven"), ("stk-cut", "size cut")):
        if name.startswith(pre):
            return fam
    return "other"


def load_cells(path, ph):
    """The stack cells of one run file -> {cell name: DataFrame of fills (month by UTC entry date)}, {name: mtm dict}."""
    z = np.load(path, allow_pickle=True)
    cols = [str(c) for c in z["fcols"]]
    c = {x: i for i, x in enumerate(cols)}
    names = [str(x) for x in z["cfgs"]]
    syms = [str(s) for s in z["syms"]]
    cells, mtm = {}, {}
    for k, nm in enumerate(names):
        F = z["F"][z["F"][:, 0] == k]
        d = pd.DataFrame({"sym": [syms[int(x)] for x in F[:, c["coin"]]], "t_in": F[:, c["t_in"]], "t_out": F[:, c["t_out"]], "net": F[:, c["net"]], "mfe": F[:, c["mfe"]], "mae": F[:, c["mae"]], "sd": F[:, c["sd"]], "how": F[:, c["how"]],
                          "D": F[:, c["D"]], "t_out0": F[:, c["t_out0"]], "net0": F[:, c["net0"]], "rung": F[:, c["rung"]], "cut": F[:, c["cut"]]})
        d = d[(d.t_in >= MS0) & (d.t_in < MS1)].reset_index(drop=True)
        d["depth_pct"] = d["sh_5_30"] = d["sh_10_60"] = np.nan
        cells[nm] = d
        mtm[nm] = p4.mtm_of(z, k)
    return cells, mtm


def one(job):
    """One (phase, base): every stack cell summarised, the null of the base's own fill share computed once."""
    ph, tag, rund, refd, cap, cap_src, big, ref0_money = job
    eng = BASES[tag][0]
    cells, mtm = load_cells(f"{rund}/run-{eng}-ph{ph}.npz", ph)
    p4.RefPC[ph] = p1.per_coin_table(refd, cap, cap_src).set_index("coin").max_dd_pct
    ctrl = cells["ctrl-live"]
    rec = dict(phase_ms=ph, base=tag, fills=len(ctrl), t_out_equal=int((np.abs(ctrl.t_out - ctrl.t_out0) < 0.5).sum()), net_equal=int((np.abs(ctrl.net - ctrl.net0) < 1e-6).sum()))
    ref = p1.Ref(refd, cap)
    q = 1.0 - len(ctrl) / len(refd)
    NUL = {}
    for mode in ("episode", "fill"):
        S = p1.null_draws(ref, q, mode)
        NUL[mode] = {nm: np.percentile(S[:, j], [5, 50, 95]) for j, nm in enumerate(p1.STAT)}
    ref_b = p1.Ref(ctrl, cap)
    money_ctrl = float((POS * ctrl.net[ctrl.sym != UAI]).sum() / 1e4)
    SUM, PC = [], []
    for nm, d in cells.items():
        row, t, _ = p4.summarize(d, cap, cap_src, refd, ref0_money, big, mtm[nm], ph, nm, nm)
        obs = p1.Ref(d, cap)
        ov = obs.stat(np.ones(obs.n))
        ob = dict(zip(p1.STAT, ov))
        e = NUL["episode"]
        row.update(base=tag, stack_cell=nm, family=family(nm), q=q,
                   null_eps_obs=ob["episodes < -2 % ex-UAI"], null_eps_p5=e["episodes < -2 % ex-UAI"][0], null_eps_p95=e["episodes < -2 % ex-UAI"][2],
                   null_w10_obs=ob["ten worst episodes, loss pp ex-UAI"], null_w10_p5=e["ten worst episodes, loss pp ex-UAI"][0], null_w10_p95=e["ten worst episodes, loss pp ex-UAI"][2],
                   null_book_obs=ob["book dd % of book capital"], null_book_p5=e["book dd % of book capital"][0],
                   null_money_obs=ob["ex-UAI money $"], null_money_p5=e["ex-UAI money $"][0], null_money_p95=e["ex-UAI money $"][2], null_money_fill_p95=NUL["fill"]["ex-UAI money $"][2])
        mc = float(ob["ex-UAI money $"])
        qm = float(np.clip(1.0 - mc / money_ctrl, 0.0, 1.0)) if money_ctrl > 0 else np.nan
        row["q_matched"] = qm
        if qm == qm:
            Sm = p1.null_draws(ref_b, qm, "episode")
            j_e, j_w, j_d = p1.STAT.index("episodes < -2 % ex-UAI"), p1.STAT.index("ten worst episodes, loss pp ex-UAI"), p1.STAT.index("largest dd % ex-UAI")
            row.update(m_eps_p5=float(np.percentile(Sm[:, j_e], 5)), m_eps_p50=float(np.percentile(Sm[:, j_e], 50)), m_w10_p5=float(np.percentile(Sm[:, j_w], 5)), m_w10_p50=float(np.percentile(Sm[:, j_w], 50)),
                       m_dd_p5=float(np.percentile(Sm[:, j_d], 5)), m_dd_p50=float(np.percentile(Sm[:, j_d], 50)), m_dd_obs=float(ob["largest dd % ex-UAI"]))
            row["sel_i"] = bool(row["null_eps_obs"] < row["m_eps_p5"])
            row["sel_ii"] = bool(row["null_w10_obs"] < row["m_w10_p5"])
            row["selective"] = row["sel_i"] or row["sel_ii"]
            row["sel_dd"] = bool(row["m_dd_obs"] < row["m_dd_p5"])
        else:
            row.update(m_eps_p5=np.nan, m_eps_p50=np.nan, m_w10_p5=np.nan, m_w10_p50=np.nan, m_dd_p5=np.nan, m_dd_p50=np.nan, m_dd_obs=float(ob["largest dd % ex-UAI"]), sel_i=False, sel_ii=False, selective=False, sel_dd=False)
        row["low_i"] = bool(row["null_eps_obs"] < row["null_eps_p5"])
        row["low_ii"] = bool(row["null_w10_obs"] < row["null_w10_p5"])
        row["lower"] = row["low_i"] or row["low_ii"]
        row["eps_above_p95"] = bool(row["null_eps_obs"] > row["null_eps_p95"])
        row["money_below_p5"] = bool(row["null_money_obs"] < row["null_money_p5"])
        row["n_stop"] = int(d.how.isin(STOPS).sum())
        row["n_take"] = int((d.how == 7).sum())
        row["n_ts"] = int((d.how == 12).sum())
        row["n_tt"] = int((d.how == 10).sum())
        row["n_be"] = int((d.how == 13).sum())
        row["n_cut"] = int((d.cut == 1).sum())
        tc = d[d.how.isin(TAKER_CLOSE)]
        if len(tc):
            first = tc.groupby(["sym", "D", "sd"]).t_out.min()
            tf = np.array([first.get(k, np.inf) for k in zip(d.sym, d.D, d.sd)])
            row["fills_after_a_stop"] = int((d.t_in.to_numpy() > tf).sum())
        else:
            row["fills_after_a_stop"] = 0
        SUM.append(row)
        t.insert(0, "base", tag)
        PC.append(t)
    return rec, pd.DataFrame(SUM), pd.concat(PC, ignore_index=True)


def md(df, cols, fmt=None, heads=None):
    return p4.md(df, cols, fmt, heads)


def phases_str(g, col, fmt=f1):
    g = g.sort_values("phase_ms")
    return " / ".join(fmt(v) for v in g[col])


def main(rund, root, capcsv, out, nproc=8):
    os.makedirs(out, exist_ok=True)
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    capdf = pd.read_csv(capcsv).set_index("coin")
    cap, cap_src = capdf.capital.to_dict(), capdf.cap_src.to_dict()
    p4f = pd.read_csv(f"{root}/p1-phases-r2/fills-by-phase-cell.csv.gz")
    refs = {ph: p4f[(p4f.phase_ms == ph) & (p4f.cell == "ref")][["sym", "t_in", "t_out", "net", "mfe", "mae", "sd"]].reset_index(drop=True) for ph in PH}
    ref0_money = float(refs[0].net[refs[0].sym != UAI].sum() * POS / 1e4)
    jobs = [(ph, tag, rund, refs[ph], cap, cap_src, big, ref0_money) for ph in PH for tag in BASES if os.path.exists(f"{rund}/run-{BASES[tag][0]}-ph{ph}.npz")]
    if nproc <= 1:
        res = [one(j) for j in jobs]
    else:
        with mp.get_context("fork").Pool(min(nproc, len(jobs))) as pool:
            res = pool.map(one, jobs, chunksize=1)
    REC = pd.DataFrame([r[0] for r in res])
    SUM = pd.concat([r[1] for r in res], ignore_index=True)
    PC = pd.concat([r[2] for r in res], ignore_index=True)
    REC.to_csv(f"{out}/reconcile-ctrl-live.csv", index=False)
    print(REC.to_string())
    # paired against the same base without an exit (ctrl-live) and against the yardstick (the stack stop at 2 % of the capital)
    ctrl = SUM[SUM.stack_cell == "ctrl-live"].set_index(["phase_ms", "base"])
    yard = SUM[SUM.stack_cell == YARD].set_index(["phase_ms", "base"])
    for i, r in SUM.iterrows():
        k = (int(r.phase_ms), r.base)
        c, y = ctrl.loc[k], yard.loc[k]
        SUM.loc[i, "dd_vs_ctrl_pp"] = r.dd_max - c.dd_max
        SUM.loc[i, "mtm_vs_ctrl_pp"] = r.mtm_max - c.mtm_max
        SUM.loc[i, "money_vs_ctrl_pct"] = r.money_exUAI_usd / c.money_exUAI_usd * 100 if c.money_exUAI_usd else np.nan
        SUM.loc[i, "ctrl_mtm"] = c.mtm_max
        SUM.loc[i, "yard_mtm"] = y.mtm_max
        SUM.loc[i, "yard_money_vs_ctrl"] = y.money_exUAI_usd / c.money_exUAI_usd * 100
        SUM.loc[i, "dom_weak"] = bool(r.mtm_max <= y.mtm_max + 1e-9 and r.money_exUAI_usd / c.money_exUAI_usd >= y.money_exUAI_usd / c.money_exUAI_usd - 1e-9)
        SUM.loc[i, "dom_strict"] = bool(SUM.loc[i, "dom_weak"] and r.worst10_loss_pp_exUAI <= y.worst10_loss_pp_exUAI + 1e-9)
        SUM.loc[i, "cuts_mtm"] = bool(r.mtm_max < c.mtm_max - 1e-9)
    SUM.to_csv(f"{out}/summary-phase-base-cell.csv", index=False, float_format="%.4f")
    PC.to_csv(f"{out}/per-coin-phase-base-cell.csv.gz", index=False, float_format="%.4f", compression="gzip")
    # one row per base and cell: the four phases side by side
    CP = []
    for (b, nm), g in SUM.groupby(["base", "stack_cell"], sort=False):
        g = g.sort_values("phase_ms")
        CP.append(dict(base=b, stack_cell=nm, family=family(nm), dd=phases_str(g, "dd_max"), mtm=phases_str(g, "mtm_max"), w10=phases_str(g, "worst10_loss_pp_exUAI"), eps=phases_str(g, "eps_lt2_exUAI", lambda v: f"{int(v)}"), eps_hi=int(g.eps_above_p95.sum()),
                       money=phases_str(g, "money_pct_ref_same_phase"), money_lo=int(g.money_below_p5.sum()), vs_ctrl=phases_str(g, "money_vs_ctrl_pct"), lower=int(g.lower.sum()), cuts=int(g.cuts_mtm.sum()), dom_weak=int(g.dom_weak.sum()), dom_strict=int(g.dom_strict.sum()),
                       book=phases_str(g, "book_dd_pct"), selective=int(g.selective.sum()), sel_dd=int(g.sel_dd.sum()), w10_null=phases_str(g, "m_w10_p5"), qm=phases_str(g, "q_matched", lambda v: f1(v * 100)), stops=int(g.n_stop.sum()), takes=int(g.n_take.sum()), ts=int(g.n_ts.sum()), tt=int(g.n_tt.sum()), be=int(g.n_be.sum()), cut=int(g.n_cut.sum()), after=int(g.fills_after_a_stop.sum()),
                       mtm_mean=float(g.mtm_max.mean()), mtm_worst=float(g.mtm_max.max()), dd_mean=float(g.dd_max.mean()), money_ctrl_mean=float(g.money_vs_ctrl_pct.mean())))
    CP = pd.DataFrame(CP)
    CP.to_csv(f"{out}/compact-base-cell.csv", index=False)
    # picks per exit family over both bases (8 base-phases)
    PK = []
    for fam in ("stop", "take", "trail stop", "trail take", "breakeven", "size cut", "together", "other"):
        g = SUM[SUM.family == fam]
        if not len(g):
            continue
        a = g.groupby("stack_cell").agg(dom_weak=("dom_weak", "sum"), dom_strict=("dom_strict", "sum"), cuts=("cuts_mtm", "sum"), selective=("selective", "sum"), mtm_mean=("mtm_max", "mean"), money_ctrl=("money_vs_ctrl_pct", "mean"), n=("phase_ms", "size")).reset_index()
        a = a[a.n == a.n.max()]                                # every cell has all the base-phases of the run (8 in the final run)
        mf = a.sort_values(["dom_weak", "money_ctrl", "mtm_mean"], ascending=[False, False, True]).iloc[0]
        tf = a.sort_values(["mtm_mean", "money_ctrl"], ascending=[True, False]).iloc[0]
        sf = a.sort_values(["selective", "mtm_mean"], ascending=[False, True]).iloc[0]
        for kind, x in (("money-first", mf), ("tail-first", tf), ("selective-first", sf)):
            PK.append(dict(family=fam, kind=kind, cell=x.stack_cell, dom_weak=int(x.dom_weak), dom_strict=int(x.dom_strict), cuts=int(x.cuts), selective=int(x.selective), mtm_mean=x.mtm_mean, money_ctrl=x.money_ctrl))
    PK = pd.DataFrame(PK)
    PK.to_csv(f"{out}/picks.csv", index=False, float_format="%.3f")
    print(PK.to_string())
    show = ["ctrl-live", YARD, TOGREF] + sorted(set(PK[PK.family != "other"].cell))
    heads = {"selective": "selective: below the money-matched null's p5 (of 4)", "sel_dd": "realised dd ex-UAI below it (of 4)", "w10_null": "money-matched null p5 of the ten worst, pp", "qm": "money refused at random, %", "stack_cell": "cell", "dd": "largest dd % realised at +0 / +250 / +500 / +750", "mtm": "largest MTM dd % (1-s marks)", "w10": "ten worst episodes ex-UAI, loss pp", "eps": "episodes < -2 % ex-UAI", "eps_hi": "above the null's p95 (of 4)", "money": "ex-UAI money % of the same-phase reference",
             "money_lo": "money below the null's p5 (of 4)", "vs_ctrl": "money % of the same base without an exit", "lower": "«lower» (§1.2) (of 4)", "cuts": "MTM dd below the base's (of 4)", "dom_weak": "dominates the stack stop: weak (of 4)", "dom_strict": "strict (of 4)", "book": "book dd % of book capital",
             "stops": "stack stops", "takes": "takes", "ts": "trailing stops", "tt": "trailing takes", "be": "breakevens", "cut": "cut fills", "after": "fills after a taker close"}
    cols = ["stack_cell", "dd", "mtm", "w10", "w10_null", "eps", "eps_hi", "money", "money_lo", "vs_ctrl", "qm", "lower", "selective", "sel_dd", "cuts", "dom_weak", "dom_strict", "stops", "takes", "ts", "tt", "be", "cut", "after"]
    with open(f"{out}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 P5b tables (generated by `wick_p5b_agg.py`); the six exits alone and together on the fills of two bases at four phases; % of the coin's one capital; money in $ never alone\n\n")
        f.write("## 0. Picks per exit family over the 8 base-phases (rule in the script's docstring, written before the numbers)\n\n" + md(PK, ["family", "kind", "cell", "dom_weak", "dom_strict", "cuts", "selective", "mtm_mean", "money_ctrl"], {"mtm_mean": f1, "money_ctrl": f1},
                                                                                                                                {"cell": "cell", "selective": "selective (of 8)", "dom_weak": "dominates the stack stop, weak (of 8)", "dom_strict": "strict (of 8)", "cuts": "MTM dd below the base's (of 8)", "mtm_mean": "mean largest MTM dd %", "money_ctrl": "mean money % of the base without an exit"}) + "\n\n")
        for b in BASES:
            f.write(f"## 1. {BASES[b][1]}: the key cells (ctrl-live, the stack stop, the picks) and every cell of the six exits and of the stacks\n\n### key cells\n\n")
            h = CP[(CP.base == b) & CP.stack_cell.isin(show)].copy()
            h["o"] = h.stack_cell.map({n: i for i, n in enumerate(show)})
            f.write(md(h.sort_values("o"), cols, {}, heads) + "\n\n")
            for fam in ("stop", "take", "trail stop", "trail take", "breakeven", "size cut", "together", "other"):
                h = CP[(CP.base == b) & (CP.family == fam)]
                if len(h):
                    f.write(f"### {fam}\n\n" + md(h, cols, {}, heads) + "\n\n")
        f.write("## 2. Reconcile: the walker with every parameter 0 against the engine's own exits\n\n" + md(REC, ["phase_ms", "base", "fills", "t_out_equal", "net_equal"]) + "\n")
    # per-coin tables (the «Result tables» rule): the key cells only; every cell is in per-coin-phase-base-cell.csv.gz
    keep = PC[PC.cell.isin(show)].copy()
    keep["cell2"] = keep.base + " | " + keep.cell
    p4.per_coin_md(keep.drop(columns=["cell"]).rename(columns={"cell2": "cell"}), {}, f"{out}/per-coin-tables.md", "TK-1125 P5b: per-coin tables of the key cells, % of the coin's one capital (the E1 base's), $ last")
    print("wrote", out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[4], sys.argv[3], int(sys.argv[5]) if len(sys.argv) > 5 else 8)
