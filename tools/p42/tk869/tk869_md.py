#!/usr/bin/env python3
"""TK-869: markdown tables from the CSVs of tk869_an.py / tk869_an2.py.  python tk869_md.py <resdir> <outdir>"""
import sys

import numpy as np
import pandas as pd

R, O = sys.argv[1:3]


def fmt(v, c=""):
    if v is None or (isinstance(v, float) and not np.isfinite(v)):
        return ""
    if isinstance(v, (int, np.integer)):
        return str(v)
    if isinstance(v, (float, np.floating)):
        if abs(v) >= 1000:
            return f"{v:,.0f}"
        return f"{v:.2f}" if abs(v) < 10 else f"{v:.1f}"
    return str(v)


def md(df, cols=None, names=None):
    cols = cols or list(df.columns)
    head = "| " + " | ".join(names or cols) + " |"
    sep = "|" + "|".join("---" for _ in cols) + "|"
    rows = ["| " + " | ".join(fmt(r[c]) for c in cols) + " |" for _, r in df.iterrows()]
    return "\n".join([head, sep] + rows)


def bucket_md(f):
    d = pd.read_csv(f"{R}/{f}.csv")
    d["wins"] = d.apply(lambda r: f"{int(r.win_n)}·{r.win_avg:+.1f}" if r.win_n > 0 else "0", axis=1)
    d["losses"] = d.apply(lambda r: f"{int(r.loss_n)}·{r.loss_avg:+.1f}" if r.loss_n > 0 else "0", axis=1)
    d["stops"] = d.apply(lambda r: f"{int(r.stop_n)}·{r.stop_sum:+.1f}", axis=1)
    for p in ("A1", "A2", "F"):
        d[p] = d.apply(lambda r, p=p: f"{int(r[p+'_n'])}·{r[p+'_sum']:+.1f}", axis=1)
    return md(d, ["bucket", "n", "sum", "mean", "wins", "losses", "stops", "A1", "A2", "F", "wo_best"], ["bucket", "n", "Σ $", "mean $", "wins n·avg", "losses n·avg", "stops n·Σ", "A1 n·Σ", "A2 n·Σ", "F n·Σ", "Σ w/o best"])


# per-trade table
t = pd.read_csv(f"{R}/trades_table.csv").sort_values("i")
t["coin"] = t.sym.str.replace("USDT", "")
for c in ("h_empty_24", "h_flat_24", "h_small_24", "h5_any_24", "h5_any_60"):
    t[c] = t[c] * 100
t["nc24k"] = t.nc24 / 1000
t["brk"] = np.where(t.t_tk <= 60, "yes", np.where(t.t_tk.notna(), "late", "no"))
t.loc[t.src == "rest", "brk"] = "n/a"
with open(f"{O}/trades_table.md", "w", encoding="utf-8") as f:
    f.write("# TK-869 (a) per-trade table — 436 trades of «База 2,5 % · плечо 5» (lev 5, $ = page money)\n\n")
    f.write("kind: win usd>0 / loss non-stop usd≤0 / stop. step = price step (GCD of the last 24 h prints) in bps of the price at the signal (level×1.003); zone/stop ticks = 0.3 % / 2.5 % in steps; "
            "nc24k = prints in 24 h before the signal, thousands; holes (24 h): empty = 1m bars without a print %, flat = traded 1m bars high=low %, small = traded 1m bars with range ≤ 1 step %, "
            "h5 = 5 s bars empty or range ≤ 1 step % (24 h and 60 min); gap = mean gap between consecutive distinct prints in steps; brk = first take proxy (level −0.3 %) reached within 60 min after the signal "
            "(late = after 60 min / within 4 h, no = not within 4 h, n/a = F trades from REST klines).\n\n")
    f.write(md(t, ["i", "coin", "time", "period", "usd", "kind3", "exit_kind", "step_bps", "step_natr", "ticks_zone", "ticks_stop", "natr30", "nc24k", "n60", "h_empty_24", "h_flat_24", "h_small_24", "h5_any_24", "h_gapp_24", "h5_any_60", "brk"],
              ["#", "coin", "time GMT+4", "per", "$", "kind", "exit", "step bps", "step/NATR30", "zone ticks", "stop ticks", "NATR30 %", "nc24 k", "n60", "empty 24h %", "flat 24h %", "small 24h %", "h5 24h %", "gap 24h", "h5 60m %", "brk 60m"]))
    f.write("\n")
# per-coin
c = pd.read_csv(f"{R}/coins_table.csv")
c["coin"] = c.sym.str.replace("USDT", "")
c["wins"] = c.apply(lambda r: f"{int(r.win_n)}·{r.win_avg:+.1f}" if r.win_n > 0 else "0", axis=1)
c["losses"] = c.apply(lambda r: f"{int(r.loss_n)}·{r.loss_avg:+.1f}" if r.loss_n > 0 else "0", axis=1)
c["stops"] = c.apply(lambda r: f"{int(r.stop_n)}·{r.stop_sum:+.1f}", axis=1)
for p in ("A1", "A2", "F"):
    c[p] = c.apply(lambda r, p=p: f"{int(r[p+'_n'])}·{r[p+'_sum']:+.1f}", axis=1)
c["step_bps"] = c.apply(lambda r: f"{r.step_pct_med*100:.2f} ({r.step_pct_min*100:.2f}–{r.step_pct_max*100:.2f})", axis=1)
c["nc24k"] = c.nc24_med / 1000
c["h5"] = c.h5_any_24_med * 100
with open(f"{O}/coins_table.md", "w", encoding="utf-8") as f:
    f.write("# TK-869 (b) per-coin table — sorted by Σ $ (worst first), all coins of the 436 trades\n\n")
    f.write(md(c, ["coin", "n", "sum", "wins", "losses", "stops", "A1", "A2", "F", "step_bps", "nc24k", "h5", "natr30_med"],
               ["coin", "n", "Σ $", "wins n·avg", "losses n·avg", "stops n·Σ", "A1 n·Σ", "A2 n·Σ", "F n·Σ", "step bps med (min–max)", "nc24 k med", "h5 24h % med", "NATR30 med"]))
    f.write("\n")
# buckets and hypotheses
with open(f"{O}/tables.md", "w", encoding="utf-8") as f:
    f.write("# TK-869 (c) bucket tables — all money $ (lev 5); A1 = 01.01–30.06, A2 = 01.07–24.11, F = 25.11+ (observation)\n\n")
    for title, fn in (("Step tertiles (cuts 0.70 / 1.81 bps) — all", "bk_step_T"), ("Step tertiles — NATR30 ≤ 3 %", "bk_step_T_natle3"), ("Step tertiles — NATR30 > 3 %", "bk_step_T_natgt3"),
                      ("Step quintiles (cuts 0.42 / 0.85 / 1.54 / 2.89 bps) — all", "bk_step_Q"), ("Step quintiles — NATR30 ≤ 3 %", "bk_step_Q_natle3"), ("Step quintiles — NATR30 > 3 %", "bk_step_Q_natgt3"),
                      ("Step in fixed bps edges — all", "bk_step_bps"), ("Step in fixed bps — NATR30 ≤ 3 %", "bk_step_bps_natle3"), ("Step in fixed bps — NATR30 > 3 %", "bk_step_bps_natgt3"),
                      ("Step / NATR30 tertiles", "bk_stepnatr_T"),
                      ("Activity (nc24) tertiles", "bk_act_T"), ("Holeyness (h5_any_24) tertiles", "bk_hole_T"), ("NATR30 strata", "bk_nat"),
                      ("Step × activity (3×3)", "bk_step_x_act"), ("Step × activity — NATR30 ≤ 3 %", "bk_step_x_act_natle3"), ("Step × activity — NATR30 > 3 %", "bk_step_x_act_natgt3"),
                      ("Step × holeyness (3×3)", "bk_step_x_hole"), ("Step × holeyness — NATR30 ≤ 3 %", "bk_step_x_hole_natle3"), ("Step × holeyness — NATR30 > 3 %", "bk_step_x_hole_natgt3"),
                      ("Step tertiles by exchange-file step (sensitivity)", "bk_step_T_file"), ("Step tertiles by engine step (sensitivity)", "bk_step_T_eng")):
        f.write(f"## {title}\n\n{bucket_md(fn)}\n\n")
    ci = pd.read_csv(f"{R}/ci_step_T3_vs_T1.csv")
    f.write("## Step T3 minus T1, Δ mean $ per trade (day-block bootstrap 95 %)\n\n" + md(ci, None, ["scope", "Δ mean $", "lo", "hi", "n T3", "n T1"]) + "\n\n")
    f.write("## Mechanism by step tertile (traded; slippage in steps, engine model)\n\n" + md(pd.read_csv(f"{R}/mechanism_by_step.csv")) + "\n\n")
    f.write("## Finest-step plateau (skip step < c bps)\n\n" + md(pd.read_csv(f"{R}/finest_plateau.csv")) + "\n\n")
    f.write("## Finest-step quintile vs rest\n\n" + md(pd.read_csv(f"{R}/q1_vs_rest.csv", header=None, skiprows=1, names=["k", "v"]).T.reset_index(drop=True).rename(columns=lambda x: x)) + "\n\n") if False else None
    f.write("## Model: entry cost not in the engine (assumption: a real market sell pays ≥ 1 step, engine fills at 1 bp)\n\n" + md(pd.read_csv(f"{R}/model_entry_cost.csv")) + "\n\n")
    f.write("## BREAKOUT CHANCE (all setups, shares in %) by step quintile — outcomes within 60 min (240 min) of the signal\n\n"
            "b_thr60 = a print ≤ level − 1 step; b_tk60 = print ≤ level×(1−0.3 %) (first-take proxy); b_nat60 = print ≤ level×(1−NATR30); upfirst60 = price ≥ +2.5 % above the signal price within 60 min and not after the first take.\n\n")
    H = pd.read_csv(f"{R}/hyp_breakout_by_step.csv")
    for oc in ("b_tk60", "b_thr60", "b_nat60", "b_tk240", "b_nat240", "upfirst60"):
        f.write(f"### {oc}\n\n{md(H[H.outcome == oc].drop(columns='outcome'))}\n\n")
    f.write("## Breakout chance by fixed bps edges\n\n" + md(pd.read_csv(f"{R}/hyp_breakout_by_bps.csv")) + "\n\n")
    f.write("## Breakout chance in 2D (step tertile × activity / holeyness)\n\n" + md(pd.read_csv(f"{R}/hyp_breakout_2d.csv")) + "\n\n")
    f.write("## Big-step setups (T3 step) holey vs not — breakout chance (day-block bootstrap)\n\n" + md(pd.read_csv(f"{R}/bigstep_holey.csv")) + "\n\n")
    f.write("## Big-step (≥ 2.8 bps) breakers vs non-breakers — medians\n\n" + md(pd.read_csv(f"{R}/bigstep_break_vs_no.csv")) + "\n\n")
    f.write("## Big-step × holey P&L (traded)\n\n" + md(pd.read_csv(f"{R}/bigstep_holey_pnl.csv")) + "\n\n")
    f.write("## Big-step coins (≥ 2.8 bps): breakout rate per coin, worst first\n\n" + md(pd.read_csv(f"{R}/big_step_coins_breakout.csv")) + "\n\n")
    f.write("## All stops with step\n\n" + md(pd.read_csv(f"{R}/stops_named.csv")) + "\n")
print("md ok")
