#!/usr/bin/env python3
"""TK-1125 P5c tables: the 13 cells that were inert in P5b (NATR stop / take / risk-reward, centre memory), read as P5b read its cells.
Owner: «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» · «Тейк от рискоревард?» · «все нужно в ПРОЦЕНТАХ!»
Input: the output dir of `wick_p5b_agg.py` run on the P5c runs (`summary-phase-base-cell.csv`, `per-coin-phase-base-cell.csv.gz`), P5b's `summary-phase-base-cell.csv` (the % twins: `stk-stoppx*`, `stk-takepx*`, `stk-rr-px*`), the P5c run dir (the NATR of the fills).
Output: `cells-13-tables.md` (A: the 13 cells + the yardstick, means over the 8 base-phases; B: by phase; C: the % twins side by side), `per-coin-tables.md` (the «Result tables» columns per coin and phase, $ last),
        `unchanged-summary-rows.csv` (the summary rows of the 26 check cells of P5c against P5b's: every numeric column, the null draws included, equal?), `merged/summary-phase-base-cell.csv` (P5b's 76 + P5c's 13 rows per base-phase = 89 cells; feed it to `wick_p5b_frontier.py`).
Usage: python wick_p5c_tables.py <P5c agg dir> <P5b data dir> <P5c run dir> <out dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p4_agg as p4

INERT = ["stk-stopnat2", "stk-stopnat4", "stk-stopnat8", "stk-takenat0.5", "stk-takenat1", "stk-takenat2", "stk-rr-nat2-1", "stk-rr-nat2-2", "stk-rr-nat4-1", "stk-rr-nat4-2", "stk-mem5", "stk-mem20", "stk-mem80"]
YARD = "stk-stopcap2"
CTRL = "ctrl-live"
READ = {"stk-stopnat": "stop: the stack's average price x NATR against", "stk-takenat": "take: x NATR in profit", "stk-rr-nat": "risk-reward: stop s NATR, take rr x s NATR",
        "stk-mem": "centre memory tau s (the exit target = the centre filtered with the gain 1 / tau; 20 s = the base's own, the control)"}
TWIN = [("stk-stoppx1", "stk-stopnat2"), ("stk-stoppx2", "stk-stopnat4"), ("stk-stoppx4", "stk-stopnat8"), ("stk-takepx0.5", "stk-takenat0.5"), ("stk-takepx1", "stk-takenat1"), ("stk-takepx2", "stk-takenat2"),
        ("stk-rr-px2-1", "stk-rr-nat2-1"), ("stk-rr-px2-2", "stk-rr-nat2-2"), ("stk-rr-px4-1", "stk-rr-nat4-1"), ("stk-rr-px4-2", "stk-rr-nat4-2")]
RRPX = ["stk-rr-px1-1", "stk-rr-px1-2", "stk-rr-px2-1", "stk-rr-px2-2", "stk-rr-px4-1", "stk-rr-px4-2"]
PH = (0, 250, 500, 750)
BASE_LABEL = {"W10s10": "W10s10", "r0": "R0 gate cell"}
f1, f2 = p4.f1, p4.f2


def reading(nm):
    for k, v in READ.items():
        if nm.startswith(k):
            return v
    return {CTRL: "no exit (the base)", YARD: "stop: the stack's loss 2 % of the coin's capital (the yardstick, P5's cell)"}.get(nm, "")


def natr_pct(rund):
    """Median / p10 / p90 NATR in % of the price at the decision second of the fills of ctrl-live, per base (engine r2 = W10s10, r3 = R0)."""
    out = {}
    for tag, eng in (("W10s10", "r2"), ("r0", "r3")):
        v = []
        for ph in PH:
            p = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(p):
                continue
            z = np.load(p, allow_pickle=True)
            cols = [str(c) for c in z["fcols"]]
            names = [str(x) for x in z["cfgs"]]
            if "natf" not in cols:
                continue
            F = z["F"][z["F"][:, 0] == names.index(CTRL)]
            v.append(F[:, cols.index("natf")])
        if v:
            a = np.concatenate(v)
            fin = a[np.isfinite(a)] * 100.0
            out[tag] = (float(np.median(fin)), float(np.percentile(fin, 10)), float(np.percentile(fin, 90)), float(np.isfinite(a).mean()), len(a))
    return out


def cell_rows(S, cells, label=None):
    rows = []
    for nm in cells:
        g = S[S.stack_cell == nm]
        if not len(g):
            continue
        n = g.phase_ms.size
        rows.append(dict(cell=nm, reading=reading(nm), mtm=f"{f1(g.mtm_max.mean())} ({f1(g.mtm_max.max())})", dd=f1(g.dd_max.mean()), w10=f1(g.worst10_loss_pp_exUAI.mean()), eps=f1(g.eps_lt2_exUAI.mean()),
                         money=f"{f1(g.money_vs_ctrl_pct.mean())} ({f1(g.money_vs_ctrl_pct.min())} - {f1(g.money_vs_ctrl_pct.max())})", money_ref=f1(g.money_pct_ref_same_phase.mean()),
                         dom=f"{int(g.dom_weak.sum())} / {int(g.dom_strict.sum())}", sel=f"{int(g.selective.sum())} of {n}", low=f"{int(g.lower.sum())} of {n}", cuts=f"{int(g.cuts_mtm.sum())} of {n}",
                         stops=int(g.n_stop.sum()), takes=int(g.n_take.sum()), fills=int(g.fills.sum())))
    return pd.DataFrame(rows)


def main(aggd, p5bd, rund, out):
    os.makedirs(out, exist_ok=True)
    S = pd.read_csv(f"{aggd}/summary-phase-base-cell.csv")
    S0 = pd.read_csv(f"{p5bd}/summary-phase-base-cell.csv")
    nat = natr_pct(rund)
    heads = {"cell": "cell", "reading": "reading", "mtm": "largest MTM dd % (1-s marks), mean (worst) of the 8 base-phases", "dd": "largest dd % realised, mean", "w10": "ten worst episodes ex-UAI, loss pp, mean", "eps": "episodes < -2 % ex-UAI, mean",
             "money": "ex-UAI money % of the same base and phase with no exit, mean (min - max)", "money_ref": "money % of the same-phase reference, mean", "dom": "dominates the stack stop, weak / strict (of 8)", "sel": "selective: below the money-matched null's p5",
             "low": "«lower» §1.2 (tail rule)", "cuts": "MTM dd below the no-exit base's", "stops": "stack stops (8 / 9 / 17)", "takes": "takes", "fills": "fills (8 base-phases)"}
    with open(f"{out}/cells-13-tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 P5c tables (generated by `wick_p5c_tables.py`): the 13 cells that were inert in P5b, with the NATR and the centre memory given to the walker; % of the coin's one capital (the E1 base's); the money column is a cost, never a result\n\n")
        f.write("NATR at the fills (the mean true range of the 180 minute candles before the decision minute, % of the price; fills of `ctrl-live`, 4 phases pooled per base): " +
                "; ".join(f"{BASE_LABEL[t]} median {v[0]:.3f} % (p10 {v[1]:.3f}, p90 {v[2]:.3f}), known at {v[3] * 100:.1f} % of {v[4]} fills" for t, v in nat.items()) + "\n\n")
        f.write("## A. The 13 cells and the yardstick, means over the 8 base-phases (2 bases x 4 grid phases)\n\n")
        A = cell_rows(S, [CTRL, YARD] + INERT)
        f.write(p4.md(A, ["cell", "reading", "mtm", "dd", "w10", "eps", "money", "money_ref", "dom", "sel", "low", "cuts", "stops", "takes"], {}, heads) + "\n\n")
        f.write("## B. By phase: largest MTM drawdown % at 1-s marks, largest realised drawdown %, money % of the same base and phase with no exit (+0 / +250 / +500 / +750 ms)\n\n")
        B = []
        for nm in [CTRL, YARD] + INERT:
            for b in ("W10s10", "r0"):
                g = S[(S.stack_cell == nm) & (S.base == b)].sort_values("phase_ms")
                if len(g):
                    B.append(dict(cell=nm, base=BASE_LABEL[b], mtm=" / ".join(f1(v) for v in g.mtm_max), dd=" / ".join(f1(v) for v in g.dd_max), money=" / ".join(f1(v) for v in g.money_vs_ctrl_pct),
                                  eps=" / ".join(f"{v:.0f}" for v in g.eps_lt2_exUAI), w10=" / ".join(f1(v) for v in g.worst10_loss_pp_exUAI)))
        f.write(p4.md(pd.DataFrame(B), ["cell", "base", "mtm", "dd", "w10", "eps", "money"], {}, {"cell": "cell", "base": "base", "mtm": "largest MTM dd % at +0 / +250 / +500 / +750 ms", "dd": "largest dd % realised", "w10": "ten worst episodes ex-UAI, loss pp",
                                                                                                    "eps": "episodes < -2 % ex-UAI", "money": "money % of the same base and phase with no exit"}) + "\n\n")
        f.write("## C. The same exit in % of the price (P5b) and in NATR (P5c), means over the 8 base-phases; the % cells are P5b's rows (their walk reads neither NATR nor memory; `unchanged-76-cells.csv` re-checks 26 of them)\n\n")
        rows = []
        for a, bn in TWIN:
            for nm, src in ((a, S0), (bn, S)):
                g = src[src.stack_cell == nm]
                if len(g):
                    rows.append(dict(cell=nm, unit="% of the price" if nm in (a,) else "NATR", mtm=f"{f1(g.mtm_max.mean())} ({f1(g.mtm_max.max())})", dd=f1(g.dd_max.mean()), money=f"{f1(g.money_vs_ctrl_pct.mean())} ({f1(g.money_vs_ctrl_pct.min())} - {f1(g.money_vs_ctrl_pct.max())})",
                                     w10=f1(g.worst10_loss_pp_exUAI.mean()), eps=f1(g.eps_lt2_exUAI.mean()), sel=f"{int(g.selective.sum())} of {len(g)}", low=f"{int(g.lower.sum())} of {len(g)}", dom=f"{int(g.dom_weak.sum())} / {int(g.dom_strict.sum())}"))
        f.write(p4.md(pd.DataFrame(rows), ["cell", "unit", "mtm", "dd", "w10", "eps", "money", "sel", "low", "dom"], {}, {**heads, "unit": "distance unit"}) + "\n\n")
        f.write("## D. Risk-reward in % of the price (P5b rows, 6 cells) for the reading of the owner's «Тейк от рискоревард?»\n\n")
        f.write(p4.md(cell_rows(S0, RRPX), ["cell", "mtm", "dd", "w10", "eps", "money", "dom", "sel", "low", "stops", "takes"], {}, heads) + "\n")
    # the summary rows of the check cells against P5b's (every numeric column; the random nulls are seeded, so equal cells have equal draws)
    keyc = ["phase_ms", "base", "stack_cell"]
    chk = S[~S.stack_cell.isin(INERT)].merge(S0, on=keyc, suffixes=("", "_old"))
    num = [c for c in S.columns if c not in keyc and pd.api.types.is_numeric_dtype(S[c]) and c + "_old" in chk.columns]
    rows = []
    for _, r in chk.iterrows():
        d = [abs(r[c] - r[c + "_old"]) for c in num if not (pd.isna(r[c]) and pd.isna(r[c + "_old"]))]
        d = [x for x in d if x == x]
        rows.append(dict(phase_ms=r.phase_ms, base=r.base, stack_cell=r.stack_cell, columns=len(num), max_abs_diff=max(d) if d else 0.0, equal=bool((max(d) if d else 0.0) < 1e-6)))
    R = pd.DataFrame(rows)
    R.to_csv(f"{out}/unchanged-summary-rows.csv", index=False)
    print(f"summary rows of the check cells equal to P5b's: {int(R.equal.sum())} of {len(R)} (cells {R.stack_cell.nunique()}, numeric columns {len(num)}), largest difference {R.max_abs_diff.max():.2e}")
    os.makedirs(f"{out}/merged", exist_ok=True)
    merged = pd.concat([S0[~S0.stack_cell.isin(INERT)], S[S.stack_cell.isin(INERT)]], ignore_index=True)
    merged.to_csv(f"{out}/merged/summary-phase-base-cell.csv", index=False, float_format="%.4f")
    PC = pd.read_csv(f"{aggd}/per-coin-phase-base-cell.csv.gz")
    keep = PC[PC.cell.isin([CTRL, YARD] + INERT)].copy()
    keep["cell2"] = keep.base + " | " + keep.cell
    p4.per_coin_md(keep.drop(columns=["cell"]).rename(columns={"cell2": "cell"}), {}, f"{out}/per-coin-tables.md", "TK-1125 P5c: per-coin tables of the 13 cells, ctrl-live and the stack stop 2 %, % of the coin's one capital (the E1 base's), $ last")
    print("wrote", out)


if __name__ == "__main__":
    main(*sys.argv[1:5])
