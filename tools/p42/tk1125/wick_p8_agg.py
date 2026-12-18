#!/usr/bin/env python3
"""TK-1125 round-2 P8 tables (critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md` §6 P8, §1.2 tail rule). Tables stage; the run is `wick_p3.py` with `run_wick_p8.sh` (the R2 engine, grid clock, mark-to-market column).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Usage:  python wick_p8_agg.py <P4 run dir: run-grid-ph<P>a|b.npz, run-grid-r3ph<P>.npz> <P8 run dir: run-grid-p8ph<P>.npz> <wick-only dir> <P4 out dir (capitals.csv, summary-phase-cell.csv)> <out dir>        (numpy + pandas on srv; minutes)

Definitions are `wick_p4_agg.py`'s, verbatim (fixed before the numbers were read; every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered):
  capital       one per coin: P4's `capitals.csv` (the E1 base's, a coin outside it keeps its own, marked `*`); a coin that only a P8 cell trades gets its own, the most positions open at one instant over the P8 cells x 500 $.
  cells         ref = the ungated E1 base; r0 = R0's gate cell (W10 / own p15 floor / share >= 0.33 on 10 / 60 s, the gate on the fill, R3 engine); r2 = the R2 base (W60 / floor 2 % / share >= 0.33 on 5 / 30 s);
                W<w>s5 / W<w>s10 = the R2 engine, own p15 floor, leg window W<w> s, share >= 0.33 on 5 / 30 s or 10 / 60 s as a per-second mask. W10 / W60 are P4's stored cells (the W axis for context); W90 / W120 are P8's;
                W60s5chk = the W60 / 5 / 30 cell RE-RUN in the P8 run: the blind check that adding 90 to the engine's window list left the other cells unchanged (its fills must equal P4's W60s5).
  money         the cost column: ex-UAI money in % of R0's gate cell at the SAME phase (the brief), and in % of the ungated reference at the same phase (the null's reference). $ only as the last column.
  tail rule     per cell and phase against the ungated reference of the same phase AND the episode-level random refusal at the cell's own fill share, 1 000 draws, seed 7 (the §1.2 rule): (i) episodes worse than -2 % of the coin's capital without UAI,
                (ii) the ten worst episodes' loss without UAI, (iii) the book's drawdown in % of the book's own capital. «Lower» = below the null's p5 on (i) or (ii) without UAI.
  new bad episode  as in P4: an episode of a P8 cell below -2 % of the coin's capital that no R0 episode below -2 % (same coin, same phase) overlaps in time.
"""
import os
import sys
import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p4_agg as a4
import wick_p1r2_agg as p1
from wick_e1_metrics import POS

UAI = a4.UAI
PH = a4.PH
NEW8 = ("W90s5", "W120s5", "W90s10", "W120s10")
CELLS8 = ("ref", "r0", "r2", "W10s5", "W60s5", "W90s5", "W120s5", "W10s10", "W60s10", "W90s10", "W120s10")
R2_CELL8 = {"W90s5": "W90-p15-a0.33@5/30", "W120s5": "W120-p15-a0.33@5/30", "W90s10": "W90-p15-a0.33@10/60", "W120s10": "W120-p15-a0.33@10/60", "W60s5chk": "W60-p15-a0.33@5/30"}
LABEL8 = dict(a4.LABEL)
LABEL8.update({"W90s5": "P8: W90 / p15 / share 5 / 30 s", "W120s5": "P8: W120 / p15 / share 5 / 30 s", "W90s10": "P8: W90 / p15 / share 10 / 60 s", "W120s10": "P8: W120 / p15 / share 10 / 60 s", "W60s5chk": "P8 re-run of W60 / p15 / share 5 / 30 s"})
f1, f2, md = a4.f1, a4.f2, a4.md


def load_p8(p8d, runs, mtm):
    """The P8 run files -> runs / mtm of the P8 cells at every phase (the same frames as `wick_p4_agg.load_p4`)."""
    for ph in PH:
        z = np.load(f"{p8d}/run-grid-p8ph{ph}.npz", allow_pickle=True)
        cf = [str(x) for x in z["cfgs"]]
        cols = [str(c) for c in z["fcols"]]
        for cell, key in R2_CELL8.items():
            k = cf.index(key)
            runs[(ph, cell)] = a4.mkframe(z["F"][z["F"][:, 0] == k], cols, z["syms"])
            mtm[(ph, cell)] = a4.mtm_of(z, k)
    return runs, mtm


def compact8(S, RU):
    """One row per cell: «lower» phases and, by phase, the largest drawdown % (realised), the largest MTM drawdown %, the ten worst episodes ex-UAI (loss pp), ex-UAI money in % of R0's gate cell and of the reference at the same phase."""
    rows = []
    for c, g in S.groupby("cell", sort=False):
        g = g.sort_values("phase_ms")
        r = RU[RU.cell == c].sort_values("phase_ms")
        rows.append({"cell": c, "lower": f"{int(r.lower.sum())} of {len(r)}" if len(r) else "", "dd": " / ".join(f1(v) for v in g.dd_max), "dd_ex": " / ".join(f1(v) for v in g.dd_max_exUAI), "mtm": " / ".join(f1(v) for v in g.mtm_max), "w10": " / ".join(f1(v) for v in g.worst10_loss_pp_exUAI),
                     "money_r0": " / ".join(f1(v) for v in g.money_pct_r0_same_phase), "money_ref": " / ".join(f1(v) for v in g.money_pct_ref_same_phase)})
    return pd.DataFrame(rows)


HEAD8 = {"lower": "«lower» phases (§1.2 rule)", "dd": "largest dd % realised at +0 / +250 / +500 / +750", "dd_ex": "same, ex-UAI", "mtm": "largest dd % at 1-s marks", "w10": "ten worst episodes ex-UAI, loss pp of the coins' capital",
         "money_r0": "ex-UAI money, % of R0's gate cell at the same phase", "money_ref": "ex-UAI money, % of the ungated reference at the same phase"}
SUMCOLS8 = ["phase_ms", "cell", "fills", "coins", "dd_max", "dd_coin", "dd_max_exUAI", "mtm_max", "mtm_coin", "mtm_max_exUAI", "book_dd_pct", "eps_lt2", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "money_pct_r0_same_phase", "money_pct_ref_same_phase", "money_ex6_pct_ref_ex6", "money_exUAI_usd"]
SUMHEAD8 = dict(a4.SUMHEAD, money_pct_r0_same_phase="ex-UAI money, % of R0's gate cell (same phase)", money_pct_ref_same_phase="% of the reference (same phase)", money_exUAI_usd="ex-UAI money $ (cost column)")


def stage_p8(p4d, p8d, root, p4out, out):
    os.makedirs(out, exist_ok=True)
    runs, mtm = a4.load_p4(p4d)
    load_p8(p8d, runs, mtm)
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    # ---- capitals: P4's where it has the coin (the denominators of P4's tables), the own one of the P8 cells otherwise
    cap4 = pd.read_csv(f"{p4out}/capitals.csv").set_index("coin")
    cap_all, src_all = a4.capitals(runs, base)
    cap, cap_src, diff = {}, {}, []
    for s in cap_all:
        if s in cap4.index:
            cap[s], cap_src[s] = float(cap4.capital[s]), str(cap4.cap_src[s])
            if abs(cap_all[s] - cap[s]) > 1e-9:
                diff.append(dict(coin=s, p4_capital=cap[s], all_runs_own_capital=cap_all[s]))
        else:
            cap[s], cap_src[s] = cap_all[s], src_all[s]
    pd.DataFrame({"coin": list(cap), "capital": [cap[k] for k in cap], "cap_src": [cap_src[k] for k in cap]}).to_csv(f"{out}/capitals.csv", index=False)
    pd.DataFrame(diff, columns=["coin", "p4_capital", "all_runs_own_capital"]).to_csv(f"{out}/capitals-vs-p4.csv", index=False)
    # ---- blind checks before any cell is read
    p4s = pd.read_csv(f"{p4out}/summary-phase-cell.csv")
    chk = []
    for ph in PH:
        a, b = runs[(ph, "W60s5chk")], runs[(ph, "W60s5")]
        chk.append(dict(phase_ms=ph, check="W60 / 5 / 30 re-run in the P8 run equals P4's W60s5 fill by fill", mine=len(a), stored=len(b), equal=a4.same_fills(a, b, 1e-9)))
        ma, mb = mtm[(ph, "W60s5chk")], mtm[(ph, "W60s5")]
        eq = set(ma) == set(mb) and all(np.allclose(ma[s], mb[s], rtol=1e-9, atol=1e-6, equal_nan=True) for s in ma)
        chk.append(dict(phase_ms=ph, check="its per-coin MTM drawdowns equal P4's", mine=len(ma), stored=len(mb), equal=bool(eq)))
    CK = pd.DataFrame(chk)
    # ---- summaries
    ref0_money = float(runs[(0, "ref")].net[runs[(0, "ref")].sym != UAI].sum() * POS / 1e4) if 0 in PH else np.nan
    SUM, PC, EPS = [], [], {}
    for ph in PH:
        refd = runs[(ph, "ref")]
        for cell in CELLS8 + ("W60s5chk",):
            row, t, ep = a4.summarize(runs[(ph, cell)], cap, cap_src, refd, ref0_money, big, mtm[(ph, cell)], ph, cell, cell)
            if cell == "ref":
                a4.RefPC[ph] = t.set_index("coin").max_dd_pct
            SUM.append(row)
            PC.append(t)
            ep.insert(0, "cell", cell)
            ep.insert(0, "phase_ms", ph)
            EPS[(ph, cell)] = ep
    SUM = pd.DataFrame(SUM)
    r0m = SUM[SUM.cell == "r0"].set_index("phase_ms").money_exUAI_usd
    SUM["money_pct_r0_same_phase"] = [m / r0m[ph] * 100 for m, ph in zip(SUM.money_exUAI_usd, SUM.phase_ms)]
    PCd = pd.concat(PC, ignore_index=True)
    # ---- the check against P4's own summary: the cells P4 stored must give P4's numbers again (same code, same data)
    for cell in ("ref", "r0", "r2", "W10s5", "W10s10", "W60s5", "W60s10"):
        for ph in PH:
            m = SUM[(SUM.phase_ms == ph) & (SUM.cell == cell)].iloc[0]
            s = p4s[(p4s.phase_ms == ph) & (p4s.cell == cell)].iloc[0]
            ok = bool(m.fills == s.fills and abs(m.dd_max - s.dd_max) < 1e-3 and abs(m.mtm_max - s.mtm_max) < 1e-3 and abs(m.money_exUAI_usd - s.money_exUAI_usd) < 1e-2)
            chk.append(dict(phase_ms=ph, check=f"{cell} summary equals P4's stored row (fills, largest dd %, MTM dd %, ex-UAI money $)", mine=f"{m.fills:.0f} / {m.dd_max:.3f} / {m.mtm_max:.3f}", stored=f"{s.fills:.0f} / {s.dd_max:.3f} / {s.mtm_max:.3f}", equal=ok))
    CK = pd.DataFrame(chk)
    CK.to_csv(f"{out}/reproduction-checks.csv", index=False)
    print(CK.to_string())
    # ---- the null and the rule
    NL = []
    for ph in PH:
        ref = p1.Ref(runs[(ph, "ref")], cap)
        nref = len(runs[(ph, "ref")])
        for cell in CELLS8:
            if cell == "ref":
                continue
            d = runs[(ph, cell)]
            NL += a4.null_rows(ref, d, cap, 1.0 - len(d) / nref, ph, cell)
    NL = pd.DataFrame(NL)
    RU = a4.rule_rows(NL)
    SUM.to_csv(f"{out}/summary-phase-cell.csv", index=False, float_format="%.4f")
    PCd.to_csv(f"{out}/per-coin-phase-cell.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{out}/null-phase-cell.csv", index=False, float_format="%.4f")
    RU.to_csv(f"{out}/tail-rule.csv", index=False, float_format="%.4f")
    PCshow = PCd[PCd.cell.isin(("ref", "r0") + NEW8)]
    a4.per_coin_md(PCshow, LABEL8, f"{out}/per-coin-tables.md", "TK-1125 round-2 P8: per-coin tables, % of the coin's one capital (P4's), $ last")
    # ---- the P8 cells against R0's gate cell, phase by phase, in pp and in % of the same phase's R0 money
    r0 = SUM[SUM.cell == "r0"].set_index("phase_ms")
    VS = []
    for _, m in SUM[SUM.cell.isin(NEW8 + ("W60s5", "W60s10", "W10s5", "W10s10"))].iterrows():
        o = r0.loc[m.phase_ms]
        VS.append(dict(phase_ms=m.phase_ms, cell=m.cell, dd=m.dd_max, dd_r0=o.dd_max, dd_diff_pp=m.dd_max - o.dd_max, dd_coin=m.dd_coin, mtm=m.mtm_max, mtm_r0=o.mtm_max, mtm_diff_pp=m.mtm_max - o.mtm_max, mtm_coin=m.mtm_coin,
                       money_pct_r0=m.money_pct_r0_same_phase, fills=m.fills, fills_r0=o.fills))
    VS = pd.DataFrame(VS)
    VS.to_csv(f"{out}/vs-r0-phase-cell.csv", index=False, float_format="%.3f")
    # ---- the autopsy of the new bad episodes
    AUT = a4.new_bad_episodes(EPS, runs, cap, NEW8)
    AUT.to_csv(f"{out}/autopsy-new-bad-episodes.csv", index=False, float_format="%.3f")
    EVT = a4.merge_events(AUT)
    EVT.to_csv(f"{out}/autopsy-events.csv", index=False, float_format="%.3f")
    # ---- the markdown tables
    with open(f"{out}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P8 tables (generated by `wick_p8_agg.py`)\n\nAll % are of the coin's ONE capital (P4's `capitals.csv`); a largest drawdown is the largest over coins; money in $ is the cost column, last.\n\n")
        CP = compact8(SUM[SUM.cell != "W60s5chk"], RU)
        CP["cell"] = CP.cell.map(lambda c: LABEL8.get(c, c))
        f.write("## 0. By cell, over the four phases\n\n" + md(CP, ["cell", "lower", "dd", "dd_ex", "mtm", "w10", "money_r0", "money_ref"], {}, HEAD8) + "\n\n")
        f.write("## A. The P8 cells against R0's gate cell, per phase (pp of the coin's capital; money in % of R0's same-phase ex-UAI money)\n\n")
        V = VS.copy()
        V["cell"] = V.cell.map(lambda c: LABEL8.get(c, c))
        f.write(md(V, ["phase_ms", "cell", "dd", "dd_r0", "dd_diff_pp", "dd_coin", "mtm", "mtm_r0", "mtm_diff_pp", "mtm_coin", "money_pct_r0", "fills", "fills_r0"],
                   {"dd": f1, "dd_r0": f1, "dd_diff_pp": f1, "mtm": f1, "mtm_r0": f1, "mtm_diff_pp": f1, "money_pct_r0": f1, "fills": lambda v: str(int(v)), "fills_r0": lambda v: str(int(v))},
                   {"phase_ms": "phase ms", "dd": "largest dd % realised", "dd_r0": "R0's", "dd_diff_pp": "diff pp", "dd_coin": "coin", "mtm": "largest dd % at 1-s marks", "mtm_r0": "R0's ", "mtm_diff_pp": "diff pp ", "mtm_coin": "coin ", "money_pct_r0": "ex-UAI money, % of R0's", "fills": "fills", "fills_r0": "R0's fills"}) + "\n\n")
        f.write("## B. Per phase and cell\n\n" + md(SUM.assign(cell=SUM.cell.map(lambda c: LABEL8.get(c, c))), SUMCOLS8, {"dd_max": f1, "dd_max_exUAI": f1, "mtm_max": f1, "mtm_max_exUAI": f1, "book_dd_pct": f1, "money_exUAI_usd": lambda v: f"{v:.0f}", "money_pct_r0_same_phase": f1, "money_pct_ref_same_phase": f1, "money_ex6_pct_ref_ex6": f1}, SUMHEAD8) + "\n\n")
        f.write("## C. The §1.2 tail rule against its null (episode-level random refusal of the same phase's reference at the cell's own fill share, 1 000 draws, seed 7)\n\n")
        RUt = RU.copy()
        RUt["cell"] = RUt.cell.map(lambda c: LABEL8.get(c, c))
        RUt["eps_lt2_exUAI"] = RUt.eps_lt2_exUAI.map(lambda v: f"{v:.0f}")
        RUt["i"] = RUt.eps_lt2_exUAI + " vs p5 " + RUt.eps_p5.map(f1) + " / p95 " + RUt.eps_p95.map(f1)
        RUt["ii"] = RUt.worst10_exUAI.map(f1) + " vs p5 " + RUt.worst10_p5.map(f1) + " / p95 " + RUt.worst10_p95.map(f1)
        RUt["iii"] = RUt.book_dd.map(f1) + " vs p5 " + RUt.book_p5.map(f1) + " / p95 " + RUt.book_p95.map(f1)
        RUt["mon"] = RUt.money_usd.map(lambda v: f"{v:.0f}") + " vs p95 " + RUt.money_p95.map(lambda v: f"{v:.0f}") + " (fill null " + RUt.money_fill_p95.map(lambda v: f"{v:.0f}") + ")"
        RUt["q"] = RUt.q.map(lambda v: f"{v:.3f}")
        f.write(md(RUt, ["phase_ms", "cell", "q", "i", "ii", "iii", "lower", "book_below_p5", "mon", "money_above_p95"], {}, {"phase_ms": "phase ms", "q": "refused share q", "i": "(i) episodes < -2 % ex-UAI", "ii": "(ii) ten worst ex-UAI, loss pp", "iii": "(iii) book dd % of book capital", "lower": "«lower» (i) or (ii)", "book_below_p5": "(iii) below p5", "mon": "ex-UAI money $", "money_above_p95": "money above p95"}) + "\n\n")
        f.write("## D. Reproduction checks (blind, before the cells were read)\n\n" + md(CK, ["phase_ms", "check", "mine", "stored", "equal"]) + "\n")
    with open(f"{out}/autopsy.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P8: the new bad episodes (generated)\n\nA new bad episode = an episode of a P8 cell below -2 % of the coin's capital that no R0 episode below -2 % (same coin, same phase) overlaps in time. % of the coin's one capital.\n\n")
        if len(AUT):
            A = AUT.sort_values(["cell", "net_pct"])
            f.write(md(A, ["cell", "phase_ms", "coin", "start_utc", "end_utc", "hold_min", "net_pct", "fills", "side", "rung", "depth_pct", "share_5_30", "share_10_60", "mae_worst_pct", "hows", "r0_fills_same_span", "r0_net_pct_same_span", "ref_fills_same_span", "ref_net_pct_same_span"],
                       {"hold_min": f1, "net_pct": f2, "depth_pct": f2, "share_5_30": f2, "share_10_60": f2, "mae_worst_pct": f1, "r0_net_pct_same_span": f2, "ref_net_pct_same_span": f2, "fills": lambda v: str(int(v)), "r0_fills_same_span": lambda v: str(int(v)), "ref_fills_same_span": lambda v: str(int(v))},
                       {"phase_ms": "phase ms", "hold_min": "hold min", "net_pct": "net %", "depth_pct": "depth %", "share_5_30": "share 5/30", "share_10_60": "share 10/60", "mae_worst_pct": "worst MAE %", "hows": "exits how:count", "r0_fills_same_span": "R0 fills same span", "r0_net_pct_same_span": "R0 net % same span",
                        "ref_fills_same_span": "reference fills same span", "ref_net_pct_same_span": "reference net % same span"}) + "\n")
        else:
            f.write("None.\n")
        if len(EVT):
            f.write("\n## The same events, merged over phases and cells (rows of one coin starting within 15 min)\n\n")
            f.write(md(EVT, ["coin", "start_utc", "rows", "phases", "cells", "side", "fills_median", "net_pct_median", "net_pct_worst", "depth_pct_median", "hold_min_median", "r0_fills_median", "r0_net_pct_median", "ref_net_pct_median"],
                       {"fills_median": f1, "net_pct_median": f2, "net_pct_worst": f2, "depth_pct_median": f2, "hold_min_median": f1, "r0_fills_median": f1, "r0_net_pct_median": f2, "ref_net_pct_median": f2},
                       {"rows": "episode rows (cell x phase)", "phases": "phases", "fills_median": "fills (median)", "net_pct_median": "net % (median)", "net_pct_worst": "worst", "depth_pct_median": "depth %", "hold_min_median": "hold min", "r0_fills_median": "R0 fills same span", "r0_net_pct_median": "R0 net % same span", "ref_net_pct_median": "reference net % same span"}) + "\n")
    print("wrote", out)


if __name__ == "__main__":
    if len(sys.argv) != 6:
        raise SystemExit(__doc__)
    stage_p8(*sys.argv[1:6])
