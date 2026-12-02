#!/usr/bin/env python3
"""TK-832 second pass (PS-1135): compact markdown tables for the card from tk832.sqlite (ps1135_*). Runs on srv. python3 card_md2.py > card2_tables.md"""
import sqlite3

import pandas as pd

c = sqlite3.connect("/data/p42-tk832/tk832.sqlite")
cells = pd.read_sql("select * from ps1135_cells", c)
RG = [("x2", "Э200"), ("x0", "Э0"), ("b", "lat=4")]
NAME = {"r0": "R0", "w1": "W1", "w2": "W2", "w3": "W3", "w4": "W4"}


def f(x, d=2):
    return "—" if pd.isna(x) else f"{x:.{d}f}".replace(".", ",")


print("| режим | p | вариант | пер. | Σ $ | % маржи | Δ к R0, $ | 95 % ДИ Δ | p (1 стор.) | сделок | плюсов n × ср. | минусов n × ср. | стопов n / Σ $ | просадка $ (%) | перехай макс. / ср., сут | Шарп | сложный % |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for pp in (3, 1):
    for rg, rn in RG:
        for v in ["r0", "w1", "w2", "w3", "w4"]:
            for per in ("A", "B"):
                i = f"{rg}_{v}" + ("p" if pp == 1 else "")
                r = cells[(cells.id == i) & (cells.period == per)].iloc[0]
                ci = "—" if pd.isna(r.d_lo) else f"[{f(r.d_lo)}; {f(r.d_hi)}]"
                print(f"| {rn} | {pp} | {NAME[v]} | {'А' if per == 'A' else 'Б'} | {f(r.sum_usd)} | {f(r.pct_margin, 1)} | {f(r.delta_usd)} | {ci} | {f(r.p_one, 3)} | {int(r.n_trades)} | {int(r.win_n)} × {f(r.win_avg)} | {int(r.loss_n)} × {f(r.loss_avg)} | {int(r.stops_n)} / {f(r.stops_usd)} | {f(r.mdd_usd)} ({f(r.mdd_pct, 1)}) | {int(r.rehigh_longest)} / {f(r.rehigh_mean, 1)} | {f(r.sharpe_day)} | {f(r.compound_pct, 1)} |")
