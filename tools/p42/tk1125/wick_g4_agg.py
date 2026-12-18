#!/usr/bin/env python3
"""TK-1125 round-2 G4 tables: P2's fill models (`wick_g4_fillq.py`) on the stored fills of R0's gate cell and of W10s10 at the four grid phases (and the R2 base at phase +0 as the blind check against P2's stored numbers), read as in P5b / P5d.
Owner: «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»
Usage: python wick_g4_agg.py <run dir: run-r2-ph<P>.npz (W10s10), run-r3-ph<P>.npz (R0's gate cell), run-r2base-ph0.npz (R2 base, check)> <wick-only dir (e1-exit-grid/, p1-phases-r2/)> <out dir> <capitals.csv> [nproc]        (numpy + pandas on srv)

Definitions: every one of `wick_p5b_agg.py` verbatim (`one()` is called as it is: the §1.2 tail rule against the episode-level random refusal of the same phase's ungated reference at the BASE's own fill share (q of `ctrl-live`, the same for every fill model; a model that loses fills lowers
the cell's own share a little: the money-matched null below takes that into account through the money), the money-matched null at 1 000 draws seed 7, the largest drawdown realised and at the 1-s marks as % of the coin's ONE capital (the E1 base's, the same for every model: a smaller fill on the same capital lowers a coin's % by construction),
the ten worst episodes and the episodes below -2 % ex-UAI, the ex-UAI money in % of the same-phase reference). Added here and fixed before the numbers were read:
  money          the ex-UAI money of a model in % of the SAME base and phase under the current fill model (`ctrl-live`, 500 $ whole): the cost column;
  lost           fills of the month (UTC entry date) with size 0 (a share model's fill under 50 $), in % of the base's fills; cut = fills held under 500 $ (size > 0) in % of the base's fills; notional = the sum of the sizes in % of 500 $ x the base's fills;
  tail kept      a model's largest MTM drawdown and ten worst episodes ex-UAI in % of the same base-phase's under the current model, next to the money kept: a pure size scaling would keep the same share of both;
  reading        «lower» (§1.2) and «selective» (below the money-matched null) per base-phase as `one()` returns them; «the reading changes» = the number of phases (of 4) where the flag differs from `ctrl-live`'s."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p5d_agg as d5                                       # sets the stop codes of `wick_p5b_agg`; its BASES / PH / formats are used as they are
import wick_p5b_agg as b
import wick_p4_agg as p4
import wick_p1r2_agg as p1
from wick_e1_metrics import POS, MS0, MS1

b.BASES["R2base"] = ("r2base", "R2 base (W60 / 2 % / share 5 / 30 s), the blind check against P2")
BASES = b.BASES
PH = b.PH
f1, f2 = p4.f1, p4.f2
SCEN = ("ctrl-live", "fq-thr4ms", "fq-thr100ms", "fq-thr1s", "fq-thrat1s", "fq-q10", "fq-q25", "fq-q50", "fq-q10p", "fq-q25p", "fq-q50p")
NAMES = {"ctrl-live": "current model: 500 $ whole at the first print through the level",
         "fq-thr4ms": "min(500, printed THROUGH in 4 ms)", "fq-thr100ms": "min(500, through in 100 ms)", "fq-thr1s": "min(500, through in 1 s) — P2 (b)", "fq-thrat1s": "min(500, through + at/2 in 1 s) — P2 (c)",
         "fq-q10": "queue share 10 % of (through + at), under 50 $ lost — P2 (d)", "fq-q25": "queue share 25 %, under 50 $ lost — P2 (e)", "fq-q50": "queue share 50 %, under 50 $ lost",
         "fq-q10p": "share 10 %, partial fills kept", "fq-q25p": "share 25 %, partial fills kept", "fq-q50p": "share 50 %, partial fills kept"}
KEY = ("ctrl-live", "fq-thr1s", "fq-q10", "fq-q25", "fq-q50")   # the cells of the per-coin tables


def size_stats(rund):
    """Per base-phase and model: the fills of the month, lost / cut shares, notional, plus the monotonicity checks of the sizes."""
    rows, inv = [], []
    for tag, (eng, _) in BASES.items():
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(pth):
                continue
            z = np.load(pth, allow_pickle=True)
            pc = [str(c) for c in z["pcols"]]
            P, S = z["P"], z["S"]
            cn = [str(c) for c in z["cfgs"]]
            m = (P[:, pc.index("t_in")] >= MS0) & (P[:, pc.index("t_in")] < MS1)
            n = int(m.sum())
            for i, nm in enumerate(cn):
                s = S[m, i]
                rows.append(dict(base=tag, phase_ms=ph, stack_cell=nm, fills_month=n, lost=int((s <= 0).sum()), lost_pct=(s <= 0).mean() * 100, cut_pct=((s > 0) & (s < POS - 1e-9)).mean() * 100,
                                 notional_pct=s.sum() / (POS * n) * 100, median_size_kept=float(np.median(s[s > 0])) if (s > 0).any() else np.nan))
            col = {nm: S[m, i] for i, nm in enumerate(cn)}
            T = {w: P[m, pc.index(f"T{w}")] for w in (4, 100, 1000)}
            ok = dict(win_monotone=bool(((T[4] <= T[100] + 1e-9) & (T[100] <= T[1000] + 1e-9)).all()),
                      share_monotone=bool(((col["fq-q10p"] <= col["fq-q25p"] + 1e-9) & (col["fq-q25p"] <= col["fq-q50p"] + 1e-9)).all()),
                      lost_nested=bool(((col["fq-q10"] > 0) <= (col["fq-q25"] > 0)).all() and ((col["fq-q25"] > 0) <= (col["fq-q50"] > 0)).all()),
                      thr_le_thrat=bool((col["fq-thr1s"] <= col["fq-thrat1s"] + 1e-9).all()), size_le_pos=bool(max(c.max() for c in col.values()) <= POS + 1e-9),
                      thr_pos=bool((col["fq-thr1s"] > 0).all()))
            fp = P[m, pc.index("first_print")]
            inv.append(dict(base=tag, phase_ms=ph, fills=n, ie_is_first_print_pct=fp.mean() * 100, **ok, all_ok=all(ok.values())))
    return pd.DataFrame(rows), pd.DataFrame(inv)


def check_rows(rund):
    rows = []
    for tag, (eng, _) in BASES.items():
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if os.path.exists(pth):
                z = np.load(pth, allow_pickle=True)
                chk, rec = z["reconcile"]
                rows.append(dict(base=tag, phase_ms=ph, fills=int(chk[0]), entry_print_equal=int(chk[1]), coins=int(rec[0]), ctrl_mtm_dd_equal_to_stored=int(rec[1]), ctrl_real_dd_equal_to_stored=int(rec[2])))
    return pd.DataFrame(rows)


def coin_loss(rund):
    """Per base and coin, the four phases pooled (fills of the month): fills, the share lost under the three queue shares with the 50 $ minimum, the share of the notional kept under the 10 % share."""
    rows = []
    for tag in ("r0", "W10s10"):
        eng = BASES[tag][0]
        A = {}
        for ph in PH:
            pth = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(pth):
                continue
            z = np.load(pth, allow_pickle=True)
            pc = [str(c) for c in z["pcols"]]
            cn = [str(c) for c in z["cfgs"]]
            syms = [str(s) for s in z["syms"]]
            P, S = z["P"], z["S"]
            m = (P[:, pc.index("t_in")] >= MS0) & (P[:, pc.index("t_in")] < MS1)
            for cid in np.unique(P[m, pc.index("coin")]):
                k = m & (P[:, pc.index("coin")] == cid)
                a = A.setdefault(syms[int(cid)], np.zeros(5))
                a += [k.sum(), (S[k, cn.index("fq-q10")] <= 0).sum(), (S[k, cn.index("fq-q25")] <= 0).sum(), (S[k, cn.index("fq-q50")] <= 0).sum(), S[k, cn.index("fq-q10p")].sum()]
        for c, a in A.items():
            rows.append(dict(base=tag, coin=c, fills=int(a[0]), lost10_pct=a[1] / a[0] * 100, lost25_pct=a[2] / a[0] * 100, lost50_pct=a[3] / a[0] * 100, notional10_pct=a[4] / (POS * a[0]) * 100))
    return pd.DataFrame(rows)


def tail_md(SUM, PC, path):
    """The coins that carry the largest drawdown of the current model at any of the 8 base-phases: per coin and model, the mean over the 8 base-phases of the coin's own numbers (all % of the coin's one capital, $ last)."""
    S = SUM[(SUM.stack_cell == "ctrl-live") & SUM.base.isin(["W10s10", "r0"])]
    tail = sorted(set(S.mtm_coin) | set(S.dd_coin))
    P = PC[PC.base.isin(["W10s10", "r0"])]
    out = [f"# TK-1125 G4: the coins that carry the largest drawdown of the current model (generated by `wick_g4_agg.py`)\n",
           f"Coins: {', '.join(tail)} (the coin with the largest MTM or realised drawdown of `ctrl-live` at any of the 8 base-phases). Per coin and fill model, the mean over the 8 base-phases (2 bases x 4 grid phases) of the coin's own numbers; the range of the MTM drawdown in brackets. All % of the coin's ONE capital (the E1 base's); the net in $ is the last column. "
           f"Best / worst trade % are of one 500 $ position (a partial fill's loss is diluted).\n"]
    for c in tail:
        out.append(f"\n## {c}\n")
        out.append("| fill model | base-phases | trades, mean | net % | max dd % (realised) | MTM dd % (min - max of 8) | worst trade % | win % | max losses in a row | capital $ | net $ |")
        out.append("|---|---|---|---|---|---|---|---|---|---|---|")
        for cell in KEY:
            R = P[(P.coin == c) & (P.cell == cell)]
            if not len(R):
                continue
            out.append(f"| `{cell}` | {len(R)} | {R.trades.mean():.0f} | {R.net_pct.mean():.1f} | {R.max_dd_pct.mean():.1f} | {R.mtm_dd_pct.mean():.1f} ({R.mtm_dd_pct.min():.1f} - {R.mtm_dd_pct.max():.1f}) | {R.worst_pct.min():.1f} (worst of {len(R)}) | {R.win_pct.mean():.0f} | {int(R.max_losses_row.max())} (max of {len(R)}) | {R.capital.mean():.0f} | {R.net_usd.mean():.0f} |")
    open(path, "w", encoding="utf-8").write("\n".join(out) + "\n")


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
    print("jobs", [(j[0], j[1]) for j in jobs], flush=True)
    if nproc <= 1:
        res = [b.one(j) for j in jobs]
    else:
        with mp.get_context("fork").Pool(min(nproc, len(jobs))) as pool:
            res = pool.map(b.one, jobs, chunksize=1)
    REC = pd.DataFrame([r[0] for r in res])
    SUM = pd.concat([r[1] for r in res], ignore_index=True)
    PC = pd.concat([r[2] for r in res], ignore_index=True)
    SS, INV = size_stats(rund)
    SUM = SUM.merge(SS, on=["base", "phase_ms", "stack_cell"], how="left")
    ctrl = SUM[SUM.stack_cell == "ctrl-live"].set_index(["phase_ms", "base"])
    for i, r in SUM.iterrows():
        c = ctrl.loc[(int(r.phase_ms), r.base)]
        SUM.loc[i, "money_vs_ctrl_pct"] = r.money_exUAI_usd / c.money_exUAI_usd * 100 if c.money_exUAI_usd else np.nan
        SUM.loc[i, "money_all_vs_ctrl_pct"] = r.money_usd / c.money_usd * 100 if c.money_usd else np.nan
        SUM.loc[i, "mtm_vs_ctrl_pct"] = r.mtm_max / c.mtm_max * 100 if c.mtm_max else np.nan
        SUM.loc[i, "dd_vs_ctrl_pct"] = r.dd_max / c.dd_max * 100 if c.dd_max else np.nan
        SUM.loc[i, "w10_vs_ctrl_pct"] = r.worst10_loss_pp_exUAI / c.worst10_loss_pp_exUAI * 100 if c.worst10_loss_pp_exUAI else np.nan
        SUM.loc[i, "lower_flip"] = bool(r.lower != c.lower)
        SUM.loc[i, "selective_flip"] = bool(r.selective != c.selective)
    SUM.to_csv(f"{out}/summary-phase-base-cell.csv", index=False, float_format="%.4f")
    PC.to_csv(f"{out}/per-coin-phase-base-cell.csv.gz", index=False, float_format="%.4f", compression="gzip")
    REC.to_csv(f"{out}/reconcile-ctrl-live.csv", index=False)
    INV.to_csv(f"{out}/size-invariants.csv", index=False, float_format="%.3f")
    CK = check_rows(rund)
    CK.to_csv(f"{out}/stored-reconcile.csv", index=False)
    CP = []
    for (bs, nm), g in SUM.groupby(["base", "stack_cell"], sort=False):
        g = g.sort_values("phase_ms")
        CP.append(dict(base=bs, cell=nm, mtm=d5.ph_str(g, "mtm_max"), dd=d5.ph_str(g, "dd_max"), w10=d5.ph_str(g, "worst10_loss_pp_exUAI"), eps=d5.ph_str(g, "eps_lt2_exUAI", lambda v: f"{int(v)}"), vs_ctrl=d5.ph_str(g, "money_vs_ctrl_pct"),
                       money_ref=d5.ph_str(g, "money_pct_ref_same_phase"), lost=d5.ph_str(g, "lost_pct"), cut=d5.ph_str(g, "cut_pct"), notional=d5.ph_str(g, "notional_pct"),
                       lower=int(g.lower.sum()), lflip=int(g.lower_flip.sum()), selective=int(g.selective.sum()), sflip=int(g.selective_flip.sum()), n=len(g),
                       mtm_mean=float(g.mtm_max.mean()), mtm_worst=float(g.mtm_max.max()), dd_mean=float(g.dd_max.mean()), dd_worst=float(g.dd_max.max()), w10_mean=float(g.worst10_loss_pp_exUAI.mean()), eps_mean=float(g.eps_lt2_exUAI.mean()),
                       money_mean=float(g.money_vs_ctrl_pct.mean()), money_min=float(g.money_vs_ctrl_pct.min()), money_max=float(g.money_vs_ctrl_pct.max()), lost_mean=float(g.lost_pct.mean()), cut_mean=float(g.cut_pct.mean()), notional_mean=float(g.notional_pct.mean()),
                       mtm_kept=float(g.mtm_vs_ctrl_pct.mean()), dd_kept=float(g.dd_vs_ctrl_pct.mean()), w10_kept=float(g.w10_vs_ctrl_pct.mean())))
    CP = pd.DataFrame(CP)
    CP.to_csv(f"{out}/compact-base-cell.csv", index=False)
    main8 = SUM[SUM.base.isin(["W10s10", "r0"])]
    if not len(main8):                                          # a smoke run with the check base only
        main8 = SUM
    AL = []
    for nm, g in main8.groupby("stack_cell", sort=False):
        AL.append(dict(cell=nm, n=len(g), mtm=g.mtm_max.mean(), mtm_w=g.mtm_max.max(), dd=g.dd_max.mean(), dd_w=g.dd_max.max(), w10=g.worst10_loss_pp_exUAI.mean(), eps=g.eps_lt2_exUAI.mean(), money=g.money_vs_ctrl_pct.mean(), money_lo=g.money_vs_ctrl_pct.min(), money_hi=g.money_vs_ctrl_pct.max(),
                       lost=g.lost_pct.mean(), cut=g.cut_pct.mean(), notional=g.notional_pct.mean(), lower=int(g.lower.sum()), lflip=int(g.lower_flip.sum()), selective=int(g.selective.sum()), sflip=int(g.selective_flip.sum())))
    AL = pd.DataFrame(AL)
    AL.to_csv(f"{out}/means-8-base-phases.csv", index=False, float_format="%.4f")
    H = {"cell": "fill model", "mtm": "largest MTM dd % (1-s marks), +0 / +250 / +500 / +750 ms", "dd": "largest realised dd %, the four", "w10": "ten worst episodes ex-UAI, loss pp of capital", "eps": "episodes < -2 % ex-UAI (count)",
         "vs_ctrl": "ex-UAI money, % of the same base and phase under the current model", "money_ref": "ex-UAI money, % of the same-phase reference", "lost": "fills lost, % of the base's fills", "cut": "fills held under 500 $, % of the base's fills",
         "notional": "notional filled, % of 500 $ x fills", "lower": "«lower» §1.2 (of 4)", "lflip": "«lower» differs from the current model (of 4)", "selective": "below the money-matched null (of 4)", "sflip": "selective differs (of 4)"}
    cols = ["cell", "mtm", "dd", "w10", "eps", "vs_ctrl", "money_ref", "lost", "cut", "notional", "lower", "lflip", "selective", "sflip"]
    with open(f"{out}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 G4 tables (generated by `wick_g4_agg.py`): P2's fill models on the stored fills of R0's gate cell and W10s10 at four grid phases. Every % is of the coin's ONE capital (the E1 base's) unless its column names another denominator; $ never alone. "
                "One month 14.10-13.11.2026 by UTC entry date, seen data, nothing registered, no critic record. A model changes the SIZE of each fill and, for the share models, which fills exist; the engine's exits, entry prices and net in bps of the price are the stored ones.\n\n")
        for bs in ("r0", "W10s10", "R2base"):
            if bs not in set(CP.base):
                continue
            f.write(f"## 1. {BASES[bs][1]}: every fill model, the four phases side by side\n\n")
            h = CP[CP.base == bs].copy()
            h["o"] = h.cell.map({n: i for i, n in enumerate(SCEN)})
            h["cell"] = h.cell.map(lambda n: f"`{n}`")
            f.write(p4.md(h.sort_values("o"), cols, {}, H) + "\n\n")
        f.write("## 2. The 8 base-phases (R0's gate cell and W10s10 x four phases): means, with the range of the money; secondary to table 1\n\n")
        A = AL.copy()
        A["o"] = A.cell.map({n: i for i, n in enumerate(SCEN)})
        A["cell"] = A.cell.map(lambda n: f"`{n}`")
        f.write(p4.md(A.sort_values("o"), ["cell", "mtm", "mtm_w", "dd", "w10", "eps", "money", "money_lo", "money_hi", "lost", "cut", "notional", "lower", "lflip", "selective", "sflip"],
                      {"mtm": f1, "mtm_w": f1, "dd": f1, "w10": f1, "eps": f1, "money": f1, "money_lo": f1, "money_hi": f1, "lost": f1, "cut": f1, "notional": f1},
                      {"mtm": "largest MTM dd %, mean", "mtm_w": "worst of 8", "dd": "largest realised dd %, mean", "w10": "ten worst ex-UAI, loss pp, mean", "eps": "episodes < -2 % ex-UAI, mean", "money": "ex-UAI money % of the same base-phase under the current model, mean",
                       "money_lo": "min of 8", "money_hi": "max of 8", "lost": "fills lost %, mean", "cut": "fills under 500 $ %, mean", "notional": "notional filled %, mean", "lower": "«lower» §1.2 (of 8)", "lflip": "differs from the current model (of 8)",
                       "selective": "below the money-matched null (of 8)", "sflip": "differs (of 8)"}) + "\n\n")
        f.write("## 3. Does the tail shrink more than the money? Per base, mean over the four phases: a model's tail in % of the same base-phase under the current model, next to the money kept (a pure size scaling would keep the same share of the tail and of the money)\n\n")
        T3 = CP[CP.base.isin(["r0", "W10s10"])].copy()
        T3["o"] = T3.cell.map({n: i for i, n in enumerate(SCEN)})
        T3["cell"] = T3.base + " | `" + T3.cell + "`"
        T3 = T3.sort_values(["base", "o"], ascending=[False, True])
        f.write(p4.md(T3, ["cell", "money_mean", "mtm_kept", "dd_kept", "w10_kept"], {"money_mean": f1, "mtm_kept": f1, "dd_kept": f1, "w10_kept": f1},
                      {"cell": "base | model", "money_mean": "ex-UAI money kept %", "mtm_kept": "largest MTM dd, % of the current model's", "dd_kept": "largest realised dd, % of the current model's", "w10_kept": "ten worst episodes ex-UAI, % of the current model's"}) + "\n\n")
        f.write("## 3b. The margin of the §1.2 reading: the model's tail against the null's p5 (the reading is «lower» when either observed number is below its p5), R0's gate cell and W10s10, the four phases side by side\n\n")
        M5 = SUM[SUM.base.isin(["r0", "W10s10"]) & SUM.stack_cell.isin(KEY)].sort_values(["base", "phase_ms"], ascending=[False, True])
        rows5 = []
        for (bs, nm), g in M5.groupby(["base", "stack_cell"], sort=False):
            rows5.append(dict(cell=f"{bs} | `{nm}`", eps=" / ".join(f"{int(v)}" for v in g.null_eps_obs), eps_p5=" / ".join(f"{v:.1f}" for v in g.null_eps_p5), w10=d5.ph_str(g, "null_w10_obs"), w10_p5=d5.ph_str(g, "null_w10_p5"),
                              m_w10_p5=d5.ph_str(g, "m_w10_p5"), lower=" / ".join("1" if v else "0" for v in g.lower), sel=" / ".join("1" if v else "0" for v in g.selective)))
        f.write(p4.md(pd.DataFrame(rows5), ["cell", "eps", "eps_p5", "w10", "w10_p5", "m_w10_p5", "lower", "sel"], {}, {"cell": "base | fill model", "eps": "episodes < -2 % ex-UAI, observed", "eps_p5": "null p5 (the base's own fill share)", "w10": "ten worst episodes ex-UAI, loss pp, observed",
                                                                                                                  "w10_p5": "null p5", "m_w10_p5": "money-matched null p5", "lower": "«lower» (1 / 0)", "sel": "below the money-matched null (1 / 0)"}) + "\n\n")
        CL = coin_loss(rund)
        CL.to_csv(f"{out}/coin-loss.csv", index=False, float_format="%.2f")
        f.write("## 3c. Which coins lose fills under the queue shares (the four phases pooled per base; the ten coins with the most fills lost at 10 %)\n\n")
        for bs in ("r0", "W10s10"):
            C = CL[CL.base == bs].copy()
            C["lost10_n"] = (C.lost10_pct * C.fills / 100).round().astype(int)
            f.write(f"**{BASES[bs][1]}**\n\n" + p4.md(C.sort_values("lost10_n", ascending=False).head(10), ["coin", "fills", "lost10_n", "lost10_pct", "lost25_pct", "lost50_pct", "notional10_pct"], {"lost10_pct": f1, "lost25_pct": f1, "lost50_pct": f1, "notional10_pct": f1},
                                                    {"fills": "fills, 4 phases", "lost10_n": "fills lost at 10 %", "lost10_pct": "lost % at 10 %", "lost25_pct": "lost % at 25 %", "lost50_pct": "lost % at 50 %", "notional10_pct": "notional filled % at 10 % (partial kept)"}) + "\n\n")
        f.write("## 4. Blind checks\n\n**4a. The stored base is reproduced** (the rebuilt ctrl-live against the engine's own exits; the sized MTM series at 500 $ against the stored P5d series, per coin):\n\n")
        f.write(p4.md(REC, ["phase_ms", "base", "fills", "t_out_equal", "net_equal"]) + "\n\n" + p4.md(CK, ["base", "phase_ms", "fills", "entry_print_equal", "coins", "ctrl_mtm_dd_equal_to_stored", "ctrl_real_dd_equal_to_stored"],
                                                                                              {}, {"entry_print_equal": "t[ie] == t_in", "ctrl_mtm_dd_equal_to_stored": "coins with the MTM dd equal to P5d's", "ctrl_real_dd_equal_to_stored": "realised dd equal"}) + "\n\n")
        f.write("**4b. The size rules hold on every fill** (windows nested T4 <= T100 <= T1000; shares 10 <= 25 <= 50 %; the kept sets of the share models nested (10 % within 25 % within 50 %); the cap <= the cap with half of the level; every size <= 500 $; every fill has T > 0; `ie_is_first_print_pct` = the engine's entry print is the first print of its millisecond; the windows start at that first print as P2's do, so a fill whose millisecond holds earlier prints counts those that sit AT the level in A):\n\n")
        f.write(p4.md(INV, ["base", "phase_ms", "fills", "ie_is_first_print_pct", "win_monotone", "share_monotone", "lost_nested", "thr_le_thrat", "size_le_pos", "thr_pos", "all_ok"], {"ie_is_first_print_pct": f1}) + "\n")
    tail_md(SUM, PC, f"{out}/tail-coins.md")
    show = list(KEY)
    keep = PC[PC.cell.isin(show)].copy()
    keep["cell2"] = keep.base + " | " + keep.cell
    p4.per_coin_md(keep.drop(columns=["cell"]).rename(columns={"cell2": "cell"}), {}, f"{out}/per-coin-tables.md", "TK-1125 G4: per-coin tables of the current model and the printed-through cap and the queue shares 10 / 25 / 50 %, % of the coin's one capital (the E1 base's), $ last")
    print(AL.to_string())
    print(CK.to_string())
    print(INV.to_string())
    print("wrote", out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 8)
