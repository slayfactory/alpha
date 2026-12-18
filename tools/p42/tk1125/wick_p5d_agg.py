#!/usr/bin/env python3
"""TK-1125 round-2 P5d tables: the stops FROM THE RUNG (`wick_p5d.py`) on the stored fills of R0's gate cell and of W10s10 at the four grid phases, read as in P5b.
Owner: «4% зачем стоп тестировал» · «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»
Usage: python wick_p5d_agg.py <run dir: run-r2-ph<P>.npz (W10s10), run-r3-ph<P>.npz (R0's gate cell)> <wick-only dir (e1-exit-grid/, p1-phases-r2/)> <out dir> <capitals.csv> [nproc]        (numpy + pandas on srv)

Definitions: every one of `wick_p5b_agg.py` verbatim (`one()` is called as it is: the §1.2 tail rule against the episode-level random refusal of the same phase's ungated reference at the base's own fill share, the money-matched null at 1 000 draws seed 7, the largest drawdown realised and at the 1-s marks as % of the coin's one capital,
the ten worst episodes and the episodes below -2 % ex-UAI, the ex-UAI money in % of the same base and phase with no exit and of the same-phase reference). Added here and fixed before the numbers were read:
  share stopped   fills closed by a stop (how 8 / 9 / 17 / 19) in % of the base's fills of that base-phase (the stop cells; `ctrl-live` has none);
  dominance       a cell DOMINATES a reference cell at a base-phase when its largest MTM drawdown <= the reference's AND its money % of the same base without an exit >= the reference's (weak); references: the stack stop at 2 % of the capital (`stk-stopcap2`, P5's cell) and the stop 4 % beyond the stack's average price (`stk-stoppx4`, the owner's «4% зачем стоп тестировал»);
  geometry        per fill, from the stored rung data: the stop's distance beyond the entry in % of the entry price (rung cells), the deepest rung's depth beyond the entry in % and its distance from the centre in % of the centre (the quantities the rung stop is sized from)."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p5b_agg as b
import wick_p4_agg as p4
import wick_p1r2_agg as p1
from wick_e1_metrics import POS

b.STOPS = (8, 9, 17, 19)
b.TAKER_CLOSE = (8, 9, 12, 13, 17, 19)
_family = b.family


def family(name):
    if name.startswith("stk-rg"):
        return "stop from the rung"
    return _family(name)


b.family = family
f1, f2 = p4.f1, p4.f2
PH = b.PH
BASES = b.BASES
REF_STOP = ("stk-stopcap2", "stk-stoppx4")
NAMES = {"ctrl-live": "no exit (the base)", "stk-stopcap2": "stack stop 2 % of the capital (P5)", "stk-stoppx4": "stop 4 % beyond the stack's average price",
         "stk-rgk0.25": "stop 0.25 x D beyond the deepest rung", "stk-rgk0.5": "stop 0.5 x D beyond the deepest rung", "stk-rgk1": "stop 1 x D beyond the deepest rung",
         "stk-rgx0.5": "stop 0.5 % beyond the deepest rung", "stk-rgx1": "stop 1 % beyond the deepest rung"}


def ph_str(g, col, fmt=f1):
    g = g.sort_values("phase_ms")
    return " / ".join(fmt(v) for v in g[col])


def geometry(rund):
    """Per base: the pooled fills of the four phases -> quantiles of the stop distances and of the rung depths, all in % of the entry price (or of the centre)."""
    rows = []
    for tag, (eng, _) in BASES.items():
        gs = []
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(pth):
                continue
            z = np.load(pth, allow_pickle=True)
            gs.append(z["G"])
        if not gs:
            continue
        Gm = np.concatenate(gs)
        sd, pin, cen, deep, Dd = Gm[:, 4], Gm[:, 5], Gm[:, 7], Gm[:, 8], Gm[:, 9]
        qs = lambda v: (float(np.median(v)), float(np.percentile(v, 90)), float(v.max()))
        depth = sd * (pin - deep) / pin * 100.0
        dcen = Dd / cen * 100.0
        rows.append(dict(base=tag, what="the deepest rung beyond the fill's entry, % of the entry price", n=len(Gm), med=qs(depth)[0], p90=qs(depth)[1], mx=qs(depth)[2]))
        rows.append(dict(base=tag, what="D = the deepest rung's distance from the centre, % of the centre", n=len(Gm), med=qs(dcen)[0], p90=qs(dcen)[1], mx=qs(dcen)[2]))
        for nm, k, x in (("stk-rgk0.25", 0.25, 0.0), ("stk-rgk0.5", 0.5, 0.0), ("stk-rgk1", 1.0, 0.0), ("stk-rgx0.5", 0.0, 0.5), ("stk-rgx1", 0.0, 1.0)):
            mg = k * Dd + x / 100.0 * deep
            stop = deep - sd * mg
            dist = sd * (pin - stop) / pin * 100.0
            rows.append(dict(base=tag, what=f"{nm}: the stop beyond the fill's entry, % of the entry price", n=len(Gm), med=qs(dist)[0], p90=qs(dist)[1], mx=qs(dist)[2]))
    return pd.DataFrame(rows)


def ladder_check(rund):
    """Blind check of the ladder model behind the deepest rung: the fills of ONE burst (same coin, window, decision second, side) rest on the same base, so base = level + sd x j x unit must agree between them up to the tick rounding of the level.
    Also: at the deepest rung itself the deepest rung IS the fill's level (no estimate)."""
    import wick_burst as wb
    lad = np.array(wb.MULT["V"], dtype=np.float64)
    rows = []
    for tag, (eng, _) in BASES.items():
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(pth):
                continue
            z = np.load(pth, allow_pickle=True)
            fc = {str(c): i for i, c in enumerate(z["fcols"])}
            F = z["F"][z["F"][:, 0] == 0]
            d = pd.DataFrame({"coin": F[:, fc["coin"]], "D": F[:, fc["D"]], "sec": F[:, fc["sec"]], "sd": F[:, fc["sd"]], "rung": F[:, fc["rung"]], "level": F[:, fc["level"]], "unit": F[:, fc["unit"]]})
            d["base"] = d.level + d.sd * lad[d.rung.astype(int)] * d.unit
            g = d.groupby(["coin", "D", "sec", "sd"]).base.agg(["count", "min", "max", "mean"])
            g = g[g["count"] >= 2]
            sp = ((g["max"] - g["min"]) / g["mean"] * 1e4).to_numpy()
            top = d[d.rung == len(lad) - 1]
            rows.append(dict(base=tag, phase_ms=ph, groups=len(g), spread_bps_median=float(np.median(sp)) if len(sp) else np.nan, spread_bps_p90=float(np.percentile(sp, 90)) if len(sp) else np.nan, spread_bps_max=float(sp.max()) if len(sp) else np.nan, fills_at_the_deepest_rung=len(top)))
    return pd.DataFrame(rows)


RGPAR = {"stk-rgk0.25": (0.25, 0.0), "stk-rgk0.5": (0.5, 0.0), "stk-rgk1": (1.0, 0.0), "stk-rgx0.5": (0.0, 0.5), "stk-rgx1": (0.0, 1.0)}


def stop_check(rund):
    """Blind check of the trigger from the walker's own outputs (not the walker's logic): for a rung cell the stop level of fill j is deep_j - sd x (k x D_j + x / 100 x deep_j), its distance from the entry dist_j (bps of the entry price).
    (a) every STOPPED stack (how 19 of one coin, window, exit time and side) must contain a fill whose mae (the worst excursion between the arrival of its exit order and its exit, bps before fees) reached -dist_j: the print that triggered was beyond that fill's stop;
    (b) a fill that was NOT stopped must never have gone beyond its own stop level while open (mae > -dist_j); a violation = a missed trigger."""
    rows = []
    for tag, (eng, _) in BASES.items():
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(pth):
                continue
            z = np.load(pth, allow_pickle=True)
            fc = {str(c): i for i, c in enumerate(z["fcols"])}
            cfg = [str(x) for x in z["cfgs"]]
            Gm = z["G"]
            for nm, (k, x) in RGPAR.items():
                i = cfg.index(nm)
                F = z["F"][z["F"][:, 0] == i]
                assert len(F) == len(Gm) and np.array_equal(F[:, fc["sd"]], Gm[:, 4]) and np.array_equal(F[:, fc["p_in"]], Gm[:, 5]), "fill rows and geometry rows differ in order"
                sd, pin, deep, Dd = Gm[:, 4], Gm[:, 5], Gm[:, 8], Gm[:, 9]
                dist = sd * (pin - (deep - sd * (k * Dd + x / 100.0 * deep))) / pin * 1e4
                mae, how = F[:, fc["mae"]], F[:, fc["how"]]
                st = how == 19
                d = pd.DataFrame({"coin": F[:, fc["coin"]], "D": F[:, fc["D"]], "tout": F[:, fc["t_out"]], "sd": sd, "sup": (mae + dist) <= 1e-6, "st": st})
                gs = d[d.st].groupby(["coin", "D", "tout", "sd"]).sup.any()
                viol = int(((~st) & ((mae + dist) <= -1e-6) & (how != 3)).sum())
                rows.append(dict(base=tag, phase_ms=ph, cell=nm, stopped_fills=int(st.sum()), stopped_stacks=len(gs), stacks_with_a_supporting_fill=int(gs.sum()), unstopped_fills_beyond_their_own_stop=viol))
    return pd.DataFrame(rows)


def main(rund, root, out, capcsv, nproc=8):
    import multiprocessing as mp
    os.makedirs(out, exist_ok=True)
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    capdf = pd.read_csv(capcsv).set_index("coin")
    cap, cap_src = capdf.capital.to_dict(), capdf.cap_src.to_dict()
    p4f = pd.read_csv(f"{root}/p1-phases-r2/fills-by-phase-cell.csv.gz")
    refs = {ph: p4f[(p4f.phase_ms == ph) & (p4f.cell == "ref")][["sym", "t_in", "t_out", "net", "mfe", "mae", "sd"]].reset_index(drop=True) for ph in PH}
    ref0_money = float(refs[0].net[refs[0].sym != b.UAI].sum() * POS / 1e4)
    jobs = [(ph, tag, rund, refs[ph], cap, cap_src, big, ref0_money) for ph in PH for tag in BASES if os.path.exists(f"{rund}/run-{BASES[tag][0]}-ph{ph}.npz")]
    if nproc <= 1:
        res = [b.one(j) for j in jobs]
    else:
        with mp.get_context("fork").Pool(min(nproc, len(jobs))) as pool:
            res = pool.map(b.one, jobs, chunksize=1)
    REC = pd.DataFrame([r[0] for r in res])
    SUM = pd.concat([r[1] for r in res], ignore_index=True)
    PC = pd.concat([r[2] for r in res], ignore_index=True)
    ctrl = SUM[SUM.stack_cell == "ctrl-live"].set_index(["phase_ms", "base"])
    refc = {n: SUM[SUM.stack_cell == n].set_index(["phase_ms", "base"]) for n in REF_STOP}
    for i, r in SUM.iterrows():
        k = (int(r.phase_ms), r.base)
        c = ctrl.loc[k]
        SUM.loc[i, "money_vs_ctrl_pct"] = r.money_exUAI_usd / c.money_exUAI_usd * 100 if c.money_exUAI_usd else np.nan
        SUM.loc[i, "cuts_mtm"] = bool(r.mtm_max < c.mtm_max - 1e-9)
        SUM.loc[i, "share_stopped_pct"] = r.n_stop / r.fills * 100 if r.fills else np.nan
        for n, y in refc.items():
            y = y.loc[k]
            ym = y.money_exUAI_usd / c.money_exUAI_usd * 100
            SUM.loc[i, f"dom_weak_{n}"] = bool(r.mtm_max <= y.mtm_max + 1e-9 and r.money_exUAI_usd / c.money_exUAI_usd * 100 >= ym - 1e-9)
            SUM.loc[i, f"dom_strict_{n}"] = bool(SUM.loc[i, f"dom_weak_{n}"] and r.worst10_loss_pp_exUAI <= y.worst10_loss_pp_exUAI + 1e-9)
    SUM.to_csv(f"{out}/summary-phase-base-cell.csv", index=False, float_format="%.4f")
    PC.to_csv(f"{out}/per-coin-phase-base-cell.csv.gz", index=False, float_format="%.4f", compression="gzip")
    REC.to_csv(f"{out}/reconcile-ctrl-live.csv", index=False)
    GEO = geometry(rund)
    GEO.to_csv(f"{out}/geometry.csv", index=False, float_format="%.4f")
    LC = ladder_check(rund)
    LC.to_csv(f"{out}/ladder-check.csv", index=False, float_format="%.4f")
    SC = stop_check(rund)
    SC.to_csv(f"{out}/stop-check.csv", index=False)
    # the walker reconciles of the run (stored rows of the same name): from the run files
    RR = []
    for tag, (eng, _) in BASES.items():
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if os.path.exists(pth):
                z = np.load(pth, allow_pickle=True)
                cf = [str(x) for x in z["cfgs"]]
                for i, nm in enumerate(cf):
                    n, a, bb, cc = z["reconcile"][i]
                    if n > 0:
                        RR.append(dict(base=tag, phase_ms=ph, cell=nm, fills=int(n), exit_index_equal=int(a), exit_time_equal=int(bb), net_equal=int(cc)))
    RR = pd.DataFrame(RR)
    RR.to_csv(f"{out}/reconcile-stored-rows.csv", index=False)
    # one row per base and cell: the four phases side by side
    CP = []
    for (bs, nm), g in SUM.groupby(["base", "stack_cell"], sort=False):
        g = g.sort_values("phase_ms")
        CP.append(dict(base=bs, cell=nm, mtm=ph_str(g, "mtm_max"), dd=ph_str(g, "dd_max"), w10=ph_str(g, "worst10_loss_pp_exUAI"), eps=ph_str(g, "eps_lt2_exUAI", lambda v: f"{int(v)}"), vs_ctrl=ph_str(g, "money_vs_ctrl_pct"), money_ref=ph_str(g, "money_pct_ref_same_phase"),
                       stopped=ph_str(g, "share_stopped_pct"), lower=int(g.lower.sum()), selective=int(g.selective.sum()), cuts=int(g.cuts_mtm.sum()),
                       dom2=int(g["dom_weak_stk-stopcap2"].sum()), dom2s=int(g["dom_strict_stk-stopcap2"].sum()), dom4=int(g["dom_weak_stk-stoppx4"].sum()), dom4s=int(g["dom_strict_stk-stoppx4"].sum()),
                       mtm_mean=float(g.mtm_max.mean()), mtm_worst=float(g.mtm_max.max()), dd_mean=float(g.dd_max.mean()), w10_mean=float(g.worst10_loss_pp_exUAI.mean()), eps_mean=float(g.eps_lt2_exUAI.mean()),
                       money_mean=float(g.money_vs_ctrl_pct.mean()), money_min=float(g.money_vs_ctrl_pct.min()), money_max=float(g.money_vs_ctrl_pct.max()), stopped_mean=float(g.share_stopped_pct.mean()), stops=int(g.n_stop.sum()), after=int(g.fills_after_a_stop.sum())))
    CP = pd.DataFrame(CP)
    CP.to_csv(f"{out}/compact-base-cell.csv", index=False)
    # the means over the 8 base-phases (both bases, four phases)
    AL = []
    for nm, g in SUM.groupby("stack_cell", sort=False):
        AL.append(dict(cell=nm, n=len(g), mtm=g.mtm_max.mean(), mtm_w=g.mtm_max.max(), dd=g.dd_max.mean(), dd_w=g.dd_max.max(), w10=g.worst10_loss_pp_exUAI.mean(), eps=g.eps_lt2_exUAI.mean(), money=g.money_vs_ctrl_pct.mean(), money_lo=g.money_vs_ctrl_pct.min(), money_hi=g.money_vs_ctrl_pct.max(),
                       stopped=g.share_stopped_pct.mean(), cuts=int(g.cuts_mtm.sum()), dom2=int(g["dom_weak_stk-stopcap2"].sum()), dom2s=int(g["dom_strict_stk-stopcap2"].sum()), dom4=int(g["dom_weak_stk-stoppx4"].sum()), dom4s=int(g["dom_strict_stk-stoppx4"].sum()), lower=int(g.lower.sum()), selective=int(g.selective.sum())))
    AL = pd.DataFrame(AL)
    AL.to_csv(f"{out}/means-8-base-phases.csv", index=False, float_format="%.4f")
    H = {"cell": "cell", "mtm": "largest MTM dd % (1-s marks) at +0 / +250 / +500 / +750 ms", "dd": "largest realised dd % at the four", "w10": "ten worst episodes ex-UAI, loss pp of capital", "eps": "episodes < -2 % ex-UAI (count)", "vs_ctrl": "ex-UAI money % of the same base with no exit",
         "money_ref": "ex-UAI money % of the same-phase reference", "stopped": "fills stopped, % of the base's fills", "lower": "«lower» §1.2 (of 4)", "selective": "below the money-matched null (of 4)", "cuts": "MTM dd below the base's (of 4)",
         "dom2": "dominates stop 2 % of capital: weak (of 4)", "dom2s": "strict", "dom4": "dominates stop 4 % beyond the average: weak (of 4)", "dom4s": "strict"}
    cols = ["cell", "mtm", "dd", "w10", "eps", "vs_ctrl", "money_ref", "stopped", "lower", "selective", "cuts", "dom2", "dom2s", "dom4", "dom4s"]
    order = ["ctrl-live", "stk-stopcap2", "stk-stoppx4", "stk-rgk0.25", "stk-rgk0.5", "stk-rgk1", "stk-rgx0.5", "stk-rgx1"]
    with open(f"{out}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 P5d tables (generated by `wick_p5d_agg.py`): the stops from the deepest rung on the stored fills of two bases at four grid phases. Every % is of the coin's ONE capital (the E1 base's) unless its column names another denominator; $ never alone. One month 14.10-13.11.2026 by UTC entry date, seen data, nothing registered.\n\n")
        f.write("## 1. Means and worst over the 8 base-phases (2 bases x 4 phases), by cell\n\n")
        A = AL.copy()
        A["o"] = A.cell.map({n: i for i, n in enumerate(order)})
        A["cell"] = A.cell.map(lambda n: f"`{n}` {NAMES.get(n, '')}")
        f.write(p4.md(A.sort_values("o"), ["cell", "mtm", "mtm_w", "dd", "w10", "eps", "money", "money_lo", "stopped", "cuts", "dom2", "dom2s", "dom4", "dom4s", "lower", "selective"],
                      {"mtm": f1, "mtm_w": f1, "dd": f1, "w10": f1, "eps": f1, "money": f1, "money_lo": f1, "stopped": f1}, {"mtm": "largest MTM dd %, mean", "mtm_w": "worst of 8", "dd": "largest realised dd %, mean", "w10": "ten worst ex-UAI, loss pp, mean", "eps": "episodes < -2 % ex-UAI, mean", "money": "ex-UAI money % of the same base with no exit, mean",
                                                                                                                  "money_lo": "min of 8", "stopped": "fills stopped, % of fills, mean", "cuts": "MTM dd below the base's (of 8)", "dom2": "dominates stop 2 % of capital, weak (of 8)", "dom2s": "strict (of 8)", "dom4": "dominates stop 4 % beyond avg, weak (of 8)", "dom4s": "strict (of 8)", "lower": "«lower» §1.2 (of 8)", "selective": "below the money-matched null (of 8)"}) + "\n\n")
        for bs in BASES:
            f.write(f"## 2. {BASES[bs][1]}: every cell, the four phases side by side\n\n")
            h = CP[CP.base == bs].copy()
            h["o"] = h.cell.map({n: i for i, n in enumerate(order)})
            h["cell"] = h.cell.map(lambda n: f"`{n}`")
            f.write(p4.md(h.sort_values("o"), cols, {}, H) + "\n\n")
        f.write("## 3. The geometry the rung stop is sized from (per fill, the four phases pooled, % of the entry price or of the centre, as named)\n\n" + p4.md(GEO, ["base", "what", "n", "med", "p90", "mx"], {"med": f2, "p90": f2, "mx": f2}, {"what": "quantity", "n": "fills", "med": "median", "p90": "90th percentile", "mx": "max"}) + "\n\n")
        f.write("## 3b. Blind check of the ladder model: fills of one burst (same coin, window, decision second, side) must give the same base = level + sd x j x unit up to the tick rounding of the level\n\n" + p4.md(LC, ["base", "phase_ms", "groups", "spread_bps_median", "spread_bps_p90", "spread_bps_max", "fills_at_the_deepest_rung"], {"spread_bps_median": f2, "spread_bps_p90": f2, "spread_bps_max": f2},
                                                                                                                                                                                                                       {"groups": "bursts with >= 2 fills", "spread_bps_median": "spread of the base, bps of the price, median", "spread_bps_p90": "90th percentile", "spread_bps_max": "max", "fills_at_the_deepest_rung": "fills at the deepest rung (deepest = level, exact)"}) + "\n\n")
        f.write("## 3c. Blind check of the trigger from the walker's own outputs\n\nEvery stopped stack must hold a fill whose worst excursion reached its own stop distance; no unstopped fill may have gone beyond its own stop level while open.\n\n" + p4.md(SC, ["base", "phase_ms", "cell", "stopped_fills", "stopped_stacks", "stacks_with_a_supporting_fill", "unstopped_fills_beyond_their_own_stop"]) + "\n\n")
        f.write("## 4. Reconcile\n\nThe rebuilt `ctrl-live` against the engine's own exits (every parameter 0):\n\n" + p4.md(REC, ["phase_ms", "base", "fills", "t_out_equal", "net_equal"]) + "\n\nThe walker on the rebuilt fills against the STORED rows of the same cell (P5 / P5b runs), by base-phase:\n\n"
                + p4.md(RR, ["base", "phase_ms", "cell", "fills", "exit_index_equal", "exit_time_equal", "net_equal"]) + "\n")
    show = list(order)
    keep = PC[PC.cell.isin(show)].copy()
    keep["cell2"] = keep.base + " | " + keep.cell
    p4.per_coin_md(keep.drop(columns=["cell"]).rename(columns={"cell2": "cell"}), {}, f"{out}/per-coin-tables.md", "TK-1125 P5d: per-coin tables of every cell, % of the coin's one capital (the E1 base's), $ last")
    print(AL.to_string())
    print(RR.to_string())
    print("wrote", out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 8)
