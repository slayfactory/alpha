#!/usr/bin/env python3
"""TK-871: tables.md from the csv outputs of tk871_an.py (outA) and tk871_serial.py (outB).  /data/tk592/venv/bin/python tk871_md.py <outA> <outB> <out md>"""
import math
import sys

import numpy as np
import pandas as pd

A, B, OUT = sys.argv[1:4]
L = []


def P(s=""):
    L.append(s)


def f(v, nd=2):
    return "-" if v is None or (isinstance(v, float) and math.isnan(v)) else f"{v:.{nd}f}"


def sgn(v, nd=1):
    return "-" if v is None or (isinstance(v, float) and math.isnan(v)) else f"{v:+.{nd}f}"


desc = pd.read_csv(f"{A}/desc_mpp_mpu.csv")
auc = pd.read_csv(f"{A}/desc_auc.csv")
cells = pd.read_csv(f"{A}/exit_cells.csv")
j = pd.read_csv(f"{A}/joined.csv")
TS = [5, 10, 20, 30, 60, 120]

P("# TK-871 tables (lev 5, $ = page money; 436 trades; win 246 · loss 155 · stop 35; A1 257 / A2 165 / F 14)")
P()
P("## A1. МПП / МПУ after the entry of lot 1 (max favourable / max adverse move of the print path, % of the lot-1 entry price)")
P()
P("Cell = mean · median [p25; p75] · p90 · share of trades with exactly 0. `closed` = trades whose last lot the engine had already closed by T (their path after the exit is still measured; the exit rule does not act on them).")
P()
for metric, nm in (("mpp", "МПП (favourable, price down)"), ("mpu", "МПУ (adverse, price up)")):
    for un, un_nm in (("pct", "% of price"), ("NATR30", "× NATR30 (TK-863, 30m candles)"), ("natr1m", "× engine NATR (1m, 30 bars; the ladder unit)")):
        P(f"### {nm}, {un_nm}")
        P()
        P("| T s | win n · closed | win mean · med [p25; p75] · p90 · zero | loss n · closed | loss mean · med [p25; p75] · p90 · zero | stop n · closed | stop mean · med [p25; p75] · p90 · zero |")
        P("|---|---|---|---|---|---|---|")
        for T in TS:
            s = desc[(desc["T"] == T) & (desc["metric"] == metric) & (desc["unit"] == un)].set_index("cls")
            cs = []
            for c in ("win", "loss", "stop"):
                r = s.loc[c]
                cs.append(f"{int(r['n'])} · {int(r['closed_by_T'])}")
                cs.append(f"{f(r['mean'])} · {f(r['p50'])} [{f(r['p25'])}; {f(r['p75'])}] · {f(r['p90'])} · {r['zero_share']*100:.0f} %")
            P(f"| {T} | " + " | ".join(cs) + " |")
        P()
P("### Share of trades with МПП ≥ x (% of price) by T (win / loss / stop, %)")
P()
P("| T s | ≥ 0,1 % | ≥ 0,2 % | ≥ 0,4 % | ≥ 1,0 % |")
P("|---|---|---|---|---|")
for T in TS:
    cs = []
    for x in (0.1, 0.2, 0.4, 1.0):
        v = []
        for c in ("win", "loss", "stop"):
            s = j[j["cls"] == c][f"mpp_{T}"]
            v.append(f"{(s >= x).mean()*100:.0f}")
        cs.append(" / ".join(v))
    P(f"| {T} | " + " | ".join(cs) + " |")
P()
P("## A2. Separation by МПП_T: AUC (P(МПП of the first class > the second)), Mann-Whitney p, two-sided; all trades / A1 / A2")
P()
P("| T s | unit | win vs stop: all (p) · A1 · A2 | win vs loss: all (p) · A1 · A2 | loss vs stop: all (p) · A1 · A2 |")
P("|---|---|---|---|---|")
for T in TS:
    for un in ("pct", "NATR30"):
        cs = []
        for (a, b) in (("win", "stop"), ("win", "loss"), ("loss", "stop")):
            v = []
            for per in ("all", "A1", "A2"):
                r = auc[(auc["T"] == T) & (auc["metric"] == "mpp") & (auc["unit"] == un) & (auc["a"] == a) & (auc["b"] == b) & (auc["period"] == per)]
                if len(r):
                    r = r.iloc[0]
                    v.append(f"{r['auc']:.2f}" + (f" (p {r['p']:.0e})" if per == "all" else ""))
                else:
                    v.append("-")
            cs.append(" · ".join(v))
        P(f"| {T} | {un} | " + " | ".join(cs) + " |")
P()
P("МПУ (adverse) the same direction: win vs stop AUC at 10 / 30 / 60 s (pct): " + ", ".join(
    f"{auc[(auc['T']==T)&(auc['metric']=='mpu')&(auc['unit']=='pct')&(auc['a']=='win')&(auc['b']=='stop')&(auc['period']=='all')].iloc[0]['auc']:.2f}" for T in (10, 30, 60)) + " (< 0,5 = winners have less adverse move).")
P()
P("## A3. Static no-progress exit cells: if МПП_T < x at T s after the lot-1 entry, close every open lot at the tape price (taker), a not-yet-open lot 2 never opens")
P()
P("Δ $ = new − base, per class of the BASE outcome of the triggered trades: stops saved (+) / losses saved (+) / winners killed (−). Base: Σ +763,1 $, Sharpe 2,36 (this series; card +763 / 2,39), max dd 111,7 $ (22 % of 500 $), longest re-high 66 d. CI = moving-block bootstrap by entry day (2 000 draws).")
P()
P("| unit | x | y (МПУ ≥) | T s | trig n (stop · loss · win) | Δ stops | Δ losses | Δ wins | **Δ Σ $** | Δ A1 | Δ A2 | Δ F | Δ w/o best trade | CI 95 % | Σ new | Sharpe | dd $ | re-high d |")
P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
UN = {"NATR30": "NATR30", "natr1m": "engine NATR", "pct": "fixed %", "pct_tight": "fixed % (tight, post-hoc)", "pct_mpu": "fixed % + МПУ (post-hoc)"}
for _, r in cells.sort_values(["unit", "T", "x"]).iterrows():
    xs = "0 (no print below entry)" if r["x"] < 1e-6 else (f"{r['x']:g} %" if r["unit"].startswith("pct") else f"{r['x']:g}")
    ys = f"{r['y']:g} %" if not math.isnan(r["y"]) else "-"
    P(f"| {UN[r['unit']]} | {xs} | {ys} | {int(r['T'])} | {int(r['n_trig'])} ({int(r['n_stop'])} · {int(r['n_loss'])} · {int(r['n_win'])}) | {sgn(r['d_stop'])} | {sgn(r['d_loss'])} | {sgn(r['d_win'])} | **{sgn(r['delta'])}** | {sgn(r['d_A1'])} | {sgn(r['d_A2'])} | {sgn(r['d_F'])} | {sgn(r['wo_best'])} | [{r['ci_lo']:.0f}; {r['ci_hi']:.0f}] | {r['sum_new']:.0f} | {r['sharpe']:.2f} | {r['dd']:.0f} | {int(r['rehigh'])} |")
P()
P(f"Cells with Δ > 0: {(cells['delta'] > 0).sum()} of {len(cells)}; Δ > 0 in both A1 and A2: {((cells['d_A1'] > 0) & (cells['d_A2'] > 0)).sum()}. Best Δ: {cells['delta'].max():+.1f} $ ({UN[cells.loc[cells['delta'].idxmax(),'unit']]}, T {int(cells.loc[cells['delta'].idxmax(),'T'])}).")
P()
tr = j.copy()
P("### What the exit does per trade (T = 10 and 60 s, fixed 0,2 %): new money of the triggered trades by base class")
P()
P("| T | class | n | base Σ | base mean | new Σ | new mean | new median |")
P("|---|---|---|---|---|---|---|---|")
for T in (10, 60):
    trig = (tr[f"mpp_{T}"] < 0.2) & (tr[f"acts_{T}"] == 1)
    for c in ("stop", "loss", "win"):
        s = tr[trig & (tr["cls"] == c)]
        nw = s[f"net_{T}"] * 5
        P(f"| {T} | {c} | {len(s)} | {s['usd'].sum():+.1f} | {s['usd'].mean():+.2f} | {nw.sum():+.1f} | {nw.mean():+.2f} | {nw.median():+.2f} |")
P()

# ---------------- part B
st = pd.read_csv(f"{B}/serial_tests.csv")
P("## B1. Is a loss / a stop on a coin serially dependent? (within-coin permutation, 10 000 perms; one-sided p for clustering: E-E count ≥ observed)")
P()
P("Loss = usd ≤ 0 (190 of 436 trades, includes the 35 stops and 155 small non-stop losses); stop = stop exit (35). Pair = two consecutive trades of the same coin (213 coins, 223 pairs). «prev E» = the earlier trade was an event.")
P()
P("| event | test | n | prev E | E after E | P(E) next | P(E ∣ prev E) | P(E ∣ prev not E) | expected E-E (null) | p |")
P("|---|---|---|---|---|---|---|---|---|---|")
for _, r in st.iterrows():
    P(f"| {r['event']} | {r['test']} | {int(r['n_pairs(or coins/positions)'])} | {int(r['n_prev_E'])} | {int(r['n_E_E(obs)'])} | {f(r['P(E) next'], 3)} | {f(r['P(E|prev E)'], 3)} | {f(r['P(E|prev not E)'], 3)} | {f(r['null mean E-E'], 1)} | {r['p (one-sided, >=)']:.3f} |")
P()
cl = pd.read_csv(f"{B}/coin_level.csv")
P("### Coin character (any distance): events on the same coin vs a global shuffle of the labels (5 000 perms, coin trade counts kept)")
P()
P("| event | coins | coins with ≥ 2 events | coins with ≥ 3 | same-coin event pairs | expected | p (≥) | p (≤) |")
P("|---|---|---|---|---|---|---|---|")
for _, r in cl.iterrows():
    P(f"| {r['event']} | {int(r['coins'])} | {int(r['coins_with_ge2_E'])} | {int(r['coins_with_ge3_E'])} | {int(r['pairs_same_coin'])} | {r['null_mean']:.1f} | {r['p_ge']:.3f} | {r['p_le']:.3f} |")
P()
nm = pd.read_csv(f"{B}/next_trade_money.csv")
P("### The next trade on the same coin, by the previous outcome (all consecutive pairs; $ lev 5)")
P()
P("| previous | period | n | next win rate | next Σ $ | next mean $ | next stops |")
P("|---|---|---|---|---|---|---|")
for _, r in nm.iterrows():
    P(f"| {r['prev']} | {r['period']} | {int(r['n'])} | {r['win_rate']*100:.0f} % | {sgn(r['sum_usd'])} | {sgn(r['mean_usd'], 2)} | {int(r['stops'])} |")
P()
cd = pd.read_csv(f"{B}/cooldown_cells.csv")
P("## B2. Static cooldown cells: after N events in a row on a coin (the Nth closes at te) the coin is blocked for the pause; trades entering inside the block are removed")
P()
P("Δ $ = −Σ $ of the removed trades (positive = the cell pays). Freed slots are NOT modelled (other coins taking the capacity are not added). Counter resets when the block starts; a removed trade never counts. Base: +763,1 $, Sharpe 2,36, dd 111,7 $, re-high 66 d.")
P()
P("| event | N | pause | removed (win · loss · stop) | removed Σ $ | **Δ $** | Δ A1 | Δ A2 | Δ F | Δ w/o best | Σ new | Sharpe | dd $ | re-high d |")
P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for _, r in cd.iterrows():
    P(f"| {r['event']} | {int(r['N'])} | {r['pause']} | {int(r['removed'])} ({int(r['rem_wins'])} · {int(r['rem_losses'])} · {int(r['rem_stops'])}) | {sgn(r['rem_sum'])} | **{sgn(r['delta'])}** | {sgn(r['dA1'])} | {sgn(r['dA2'])} | {sgn(r['dF'])} | {sgn(r['delta_wo_best'])} | {r['sum_new']:.0f} | {r['sharpe']:.2f} | {r['dd']:.0f} | {int(r['longest_rehigh'])} |")
P()
rm = pd.read_csv(f"{B}/cooldown_removed.csv")
P("### Removed trades (coin, entry GMT+4, $) of the cells with ≤ 14 removed trades and the highest Δ")
P()
for (ev, N, pz), g in rm.groupby(["event", "N", "pause"]):
    row = cd[(cd["event"] == ev) & (cd["N"] == N) & (cd["pause"] == pz)].iloc[0]
    if 1 <= row["removed"] <= 14 and row["delta"] > -110:
        P(f"- **{ev} N={N} pause {pz}** (Δ {row['delta']:+.1f}): " + "; ".join(f"{r['coin'].replace('USDT','')} {r['entry_gmt4']} {r['usd']:+.1f} ({r['kind']})" for _, r in g.iterrows()))
P()
cs = pd.read_csv(f"{B}/coins_serial.csv")
P("## B3. Per coin (213 coins, sorted by Σ $; longest streak = consecutive trades on the coin in a row)")
P()
P("| coin | n | wins | losses | stops | Σ $ | A1 / A2 | longest loss streak | longest stop streak | first … last (GMT+4) |")
P("|---|---|---|---|---|---|---|---|---|---|")
for _, r in cs.iterrows():
    P(f"| {r['coin'].replace('USDT','')} | {int(r['n'])} | {int(r['wins'])} | {int(r['losses'])} | {int(r['stops'])} | {r['sum_usd']:+.1f} | {int(r['A1'])} / {int(r['A2'])} | {int(r['longest_loss_streak'])} | {int(r['longest_stop_streak'])} | {r['first']} … {r['last']} |")
open(OUT, "w", encoding="utf-8").write("\n".join(L) + "\n")
print("written", OUT, len(L))
