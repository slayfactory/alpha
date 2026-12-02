#!/usr/bin/env python3
"""TK-832 third pass (PS-1136): compact markdown tables for the card from tk832.sqlite (ps1136_*). Runs on srv. python3 card_md3.py > /data/p42-tk832/card3_tables.md"""
import sqlite3

import pandas as pd

c = sqlite3.connect("/data/p42-tk832/tk832.sqlite")
q = lambda s: pd.read_sql(s, c)  # noqa: E731
cells = q("select * from ps1136_cells")
out = q("select * from ps1136_outcome")
rob = q("select * from ps1136_robust")
RG = [("e200", "Э200"), ("e0", "Э0")]
NAME = {"r0": "R0", "x1": "X1", "x2": "X2", "x3": "X3 (спр.)", "x1s": "X1s (спр.)", "x2s": "X2s (спр.)"}
VS = ["r0", "x1", "x2", "x3", "x1s", "x2s"]


def f(x, d=2):
    return "—" if pd.isna(x) else f"{x:.{d}f}".replace(".", ",")


print("### T1. Деньги, п. 35 / 39 (p=3 и p=1; Σ $ на 1 500 $ позиции, маржа 500 $)\n")
print("| режим | p | вариант | пер. | Σ $ | % маржи | Δ к R0, $ | 95 % ДИ Δ | p (1 стор.) | Холм на 10 | сделок | плюсов n × ср. | минусов n × ср. | стопов n / Σ $ | просадка $ (%) | перехай макс. / ср., сут | Шарп | сложный % |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for pp in (3, 1):
    for rg, rn in RG:
        for v in VS:
            for per in ("A", "B"):
                i = f"{rg}_{v}" + ("p" if pp == 1 else "")
                r = cells[(cells.id == i) & (cells.period == per)].iloc[0]
                ci = "—" if pd.isna(r.d_lo) else f"[{f(r.d_lo)}; {f(r.d_hi)}]"
                print(f"| {rn} | {pp} | {NAME[v]} | {'А' if per == 'A' else 'Б'} | {f(r.sum_usd)} | {f(r.pct_margin, 1)} | {f(r.delta_usd)} | {ci} | {f(r.p_one, 3)} | {f(r.p_holm10, 3)} | {int(r.n_trades)} | {int(r.win_n)} × {f(r.win_avg)} | {int(r.loss_n)} × {f(r.loss_avg)} | {int(r.stops_n)} / {f(r.stops_usd)} | {f(r.mdd_usd)} ({f(r.mdd_pct, 1)}) | {int(r.rehigh_longest)} / {f(r.rehigh_mean, 1)} | {f(r.sharpe_day)} | {f(r.compound_pct, 1)} |")

print("\n### T2. Исход по PS-1136 (X1, X2)\n")
print("```")
print(out.T.to_string(header=False))
print("```")

print("\n### T3. Устойчивость знака ΣΔ (p=3): без 3 крупнейших новых сделок, без монеты и без суток с наибольшим вкладом\n")
print("| режим | вариант | пер. | ΣΔ | без 3 крупнейших новых | монета с наибольшим вкладом → ΣΔ без неё | монета с наименьшим вкладом → ΣΔ без неё | сутки с наибольшим вкладом → без них | сутки с наименьшим вкладом → без них |")
print("|---|---|---|---|---|---|---|---|---|")
for _, r in rob.iterrows():
    if r["id"].split("_")[1] in ("x1", "x2"):
        print(f"| {r.regime} | {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {f(r.delta)} | {f(r.delta_wo_top3)} | {r.best_coin} ({f(r.best_coin_delta)}) → {f(r.delta_wo_best_coin)} | {r.worst_coin} ({f(r.worst_coin_delta)}) → {f(r.delta_wo_worst_coin)} | {r.best_day} ({f(r.best_day_delta)}) → {f(r.delta_wo_best_day)} | {r.worst_day} ({f(r.worst_day_delta)}) → {f(r.delta_wo_worst_day)} |")

print("\n### T4. Причины: группы сделок (p=3), новые = вход по пробою `E` рождённого уровня\n")
g = q("select * from ps1136_groups where p=3 and id in ('e200_x1','e200_x2','e0_x1','e0_x2') order by regime desc, id, period, \"group\"")
print("| режим | вариант | пер. | группа | n | Σ $ | плюсов n × ср. | минусов n × ср. | ср. плюс / ср. минус | стопов n / Σ $ / ср. |")
print("|---|---|---|---|---|---|---|---|---|---|")
for _, r in g.iterrows():
    print(f"| {r.regime} | {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {r['group']} | {int(r.n)} | {f(r.sum_usd)} | {int(r.win_n)} × {f(r.win_avg)} | {int(r.loss_n)} × {f(r.loss_avg)} | {f(r.wl_ratio)} | {int(r.stops_n)} / {f(r.stops_usd)} / {f(r.stop_avg)} |")

print("\n### T5. Причины: новые сделки — вход, стоп, ложный перепробой (p=3)\n")
n = q("select * from ps1136_new where p=3 and id in ('e200_x1','e200_x2','e0_x1','e0_x2') order by regime desc, id, period")
print("| режим | вар. | пер. | новых | мин. от возврата до входа q10 / мед. / q90 | вход против `E`, бп (+ = ниже `E`): мед. / q90 / доля > 10 | стоп от входа, бп: мед. / q90 | ложный перепробой 1 мин: n (доля), Σ $ | 5 мин: n (доля), Σ $ |")
print("|---|---|---|---|---|---|---|---|---|")
for _, r in n.iterrows():
    print(f"| {r.regime} | {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {int(r.new_n)} | {f(r.delay_q10, 0)} / {f(r.delay_med, 0)} / {f(r.delay_q90, 0)} | {f(r.slipE_med, 1)} / {f(r.slipE_q90, 1)} / {f(r.slipE_worse10, 2)} | {f(r.stopbp_med, 0)} / {f(r.stopbp_q90, 0)} | {int(r.fr1_n)} ({f(r.fr1_share, 2)}), {f(r.fr1_usd)} | {int(r.fr5_n)} ({f(r.fr5_share, 2)}), {f(r.fr5_usd)} |")

print("\n### T6. Причины: выходы новых сделок по видам (p=3)\n")
k = q("select * from ps1136_newkinds where id in ('e200_x1','e200_x2','e0_x1','e0_x2') order by regime desc, id, period, kind")
print("| режим | вар. | пер. | вид выхода | n | Σ $ | ср. $ | держали, мин: мед. / q90 | ложный перепробой 1 мин | вход против `E`, бп (мед.) |")
print("|---|---|---|---|---|---|---|---|---|---|")
for _, r in k.iterrows():
    print(f"| {r.regime} | {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {r.kind} | {int(r.n)} | {f(r.usd)} | {f(r.usd_mean)} | {f(r.hold_med_min, 1)} / {f(r.hold_q90_min, 1)} | {f(r.fr1_share, 2)} | {f(r.slipE_med, 1)} |")

print("\n### T6b. Причины: `rt` новых сделок (лот 0) — вход ниже `E`, выход выше `E`, бп от `E` (p=3)\n")
rd = q("select * from ps1136_rtdecomp where id in ('e200_x1','e200_x2','e0_x1','e0_x2') order by regime desc, id, period")
print("| режим | вар. | пер. | rt n | Σ $ | ср. $ | вход ниже `E`, бп: ср. / мед. | выход `rt` выше `E`, бп: ср. / мед. / q90 | цена вход → выход, бп: ср. / мед. | доля выходов выше `E` |")
print("|---|---|---|---|---|---|---|---|---|---|")
for _, r in rd.iterrows():
    print(f"| {r.regime} | {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {int(r.rt_n)} | {f(r.rt_usd)} | {f(r.rt_usd_mean)} | {f(r.entry_below_E_bp_mean, 1)} / {f(r.entry_below_E_bp_med, 1)} | {f(r.exit_above_E_bp_mean, 1)} / {f(r.exit_above_E_bp_med, 1)} / {f(r.exit_above_E_bp_q90, 1)} | {f(r.price_move_bp_mean, 1)} / {f(r.price_move_bp_med, 1)} | {f(r.rt_fill_share_above_E, 2)} |")

print("\n### T7. Причины: случаи (б) / (в) и глубина закола, бины `swd` в NATR (p=3, Э200)\n")
bc = q("select * from ps1136_case where p=3 and regime='E200' and id in ('e200_x1','e200_x2') order by id, period, \"case\"")
print("| вар. | пер. | случай | n | Σ $ | плюсов n × ср. | минусов n × ср. | стопов n / Σ $ |")
print("|---|---|---|---|---|---|---|---|")
for _, r in bc.iterrows():
    print(f"| {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {r['case']} | {int(r.n)} | {f(r.sum_usd)} | {int(r.win_n)} × {f(r.win_avg)} | {int(r.loss_n)} × {f(r.loss_avg)} | {int(r.stops_n)} / {f(r.stops_usd)} |")
bd = q("select * from ps1136_depth where p=3 and regime='E200' and id in ('e200_x1','e200_x2') order by id, period, depth_natr")
print("\n| вар. | пер. | глубина, NATR | n | Σ $ | плюсов n × ср. | минусов n × ср. | стопов n / Σ $ |")
print("|---|---|---|---|---|---|---|---|")
for _, r in bd.iterrows():
    print(f"| {r['id'].split('_')[1].upper()} | {'А' if r.period == 'A' else 'Б'} | {r.depth_natr} | {int(r.n)} | {f(r.sum_usd)} | {int(r.win_n)} × {f(r.win_avg)} | {int(r.loss_n)} × {f(r.loss_avg)} | {int(r.stops_n)} / {f(r.stops_usd)} |")

print("\n### T8. Воронка и проверки строк (p=3)\n")
print("```")
print(q("select * from ps1136_funnel where id in ('e200_x1','e200_x2','e200_x3')").to_string(index=False))
print(q("select * from ps1136_checks where id in ('e200_x1','e200_x2')").to_string(index=False))
print("```")
