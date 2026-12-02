#!/usr/bin/env python3
"""TK-832: markdown of the batch tables for the card from /data/p42-tk832/tk832.sqlite -> /data/p42-tk832/card_tables.md (srv)."""
import sqlite3

import pandas as pd

c = sqlite3.connect("/data/p42-tk832/tk832.sqlite")
cells = pd.read_sql("select * from ps1129_cells", c)
out = pd.read_sql("select * from ps1129_outcome", c)
grp = pd.read_sql("select * from ps1129_groups", c)
bc = pd.read_sql("select * from ps1129_new_case", c)
bd = pd.read_sql("select * from ps1129_new_depth", c)
fu = pd.read_sql("select * from ps1129_funnel", c)
f2 = lambda x: "—" if pd.isna(x) else f"{x:.2f}"
f1 = lambda x: "—" if pd.isna(x) else f"{x:.1f}"


def md(rows, head):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "---|" * len(head)] + ["| " + " | ".join(r) + " |" for r in rows])


def main_rows(rg, p):
    rows = []
    for _, r in cells[(cells.regime == rg) & (cells.p == p)].sort_values(["period", "id"]).iterrows():
        d = "—" if pd.isna(r.delta_usd) else f"{r.delta_usd:+.2f} [{r.d_lo:+.2f}; {r.d_hi:+.2f}] p={r.p_one:.2f}" + (f" H={r.p_holm:.2f}" if not pd.isna(r.p_holm) else "")
        rows.append([r.id, r.period, f2(r.sum_usd), f1(r.pct_margin), d, str(int(r.n_trades)), f"{int(r.win_n)} × {r.win_avg:.2f}", f"{int(r.loss_n)} × {r.loss_avg:.2f}",
                     f"{int(r.stops_n)} / {r.stops_usd:.0f}", f"{r.mdd_usd:.0f} / {r.mdd_pct:.0f} %", f"{r.rehigh_longest:.0f} / {r.rehigh_mean:.1f} / {r.rehigh_tail:.0f}", f2(r.sharpe_day), f1(r.compound_pct)])
    return rows


H = ["id", "период", "Σ $", "% маржи", "Δ к R0 [95 % ДИ], p, Холм", "сделок", "плюс n × ср. $", "минус n × ср. $", "стопы n / Σ $", "просадка $ / %", "перехай дл. / ср. / хвост, сут", "Шарп", "компаунд %"]
res = []
for rg, nm in (("E0", "Э0 (`lat=200 ew=200 latx=0`), p=3"), ("E200", "Э200 (`lat=200 ew=200 latx=200`), p=3")):
    res.append(f"**{nm}**\n\n" + md(main_rows(rg, 3), H))
ref = []
for p in (3, 1):
    for rg in ("lat4", "ELAT", "E0", "E200"):
        if p == 3 and rg in ("E0", "E200"):
            continue
        for _, r in cells[(cells.regime == rg) & (cells.p == p)].sort_values(["period", "id"]).iterrows():
            d = "—" if pd.isna(r.delta_usd) else f"{r.delta_usd:+.2f} [{r.d_lo:+.2f}; {r.d_hi:+.2f}]"
            ref.append([r.id, r.period, f2(r.sum_usd), d, str(int(r.n_trades)), f"{int(r.stops_n)} / {r.stops_usd:.0f}"])
res.append("**Справочно: `latx=4` (с кредитом задержки выхода) при p=3 и все режимы при p=1**\n\n" + md(ref, ["id", "период", "Σ $", "Δ к R0 [95 % ДИ]", "сделок", "стопы n / Σ $"]))
oc = [[r.variant, f"{r.dA_E0:+.2f} {r.ciA_E0}", f"{r.p_E0:.2f} / {r.holm_E0:.2f}", f"{r.dB_E0:+.2f}", f"{r.dA_E200:+.2f} {r.ciA_E200}", f"{r.dB_E200:+.2f}",
       f"{r.thr_E0:.2f} / {r.thr_E200:.2f}", f"{r.mde80_E0:.1f} / {r.mde80_E200:.1f}", f"{'слепа' if r.blind_E0 else 'нет'} / {'слепа' if r.blind_E200 else 'нет'}", r.outcome,
       f"{r.dA_lat4:+.2f} / {r.dB_lat4:+.2f}", f"{r.dA_ELAT:+.2f} / {r.dB_ELAT:+.2f}", f"{r.credit_gap_A_lat4_minus_E0:+.2f} / {r.credit_gap_A_ELAT_minus_E0:+.2f}"] for r in out.itertuples()]
res.append("**Исход по PS-1131 (механически)**\n\n" + md(oc, ["вариант", "ΣΔ А, Э0 [ДИ]", "p / Холм (А, Э0)", "ΣΔ Б, Э0", "ΣΔ А, Э200 [ДИ]", "ΣΔ Б, Э200", "порог 10 % R0 (Э0 / Э200)", "наименьшая видимая ΣΔ (80 %) Э0 / Э200",
                                                                       "проверка слепа Э0 / Э200", "исход", "ΣΔ lat4 А / Б", "ΣΔ ELAT А / Б", "lat4 − Э0, ELAT − Э0 (А)"]))
gr = []
for r in grp[(grp.p == 3) & grp.regime.isin(["E0", "E200"]) & grp.group.isin(["new", "other_new", "lost_R0"])].sort_values(["regime", "id", "period", "group"]).itertuples():
    gr.append([r.id, r.period, r.group, str(r.n), f2(r.sum_usd), f"{r.win_n} × {r.win_avg:.2f}", f"{r.loss_n} × {r.loss_avg:.2f}", f"{r.stops_n} / {r.stops_usd:.0f}"])
res.append("**Новые и вытесненные сделки (p=3); общие сделки с R0 совпадают побайтно по суммам**\n\n" + md(gr, ["id", "период", "группа", "n", "Σ $", "плюс n × ср.", "минус n × ср.", "стопы n / Σ $"]))
cs = [[r.id, r.period, r.case, str(r.n), f2(r.sum_usd), f"{r.win_n} / {r.loss_n}", f"{r.stops_n} / {r.stops_usd:.0f}"] for r in bc[(bc.p == 3) & bc.regime.isin(["E0", "E200"])].sort_values(["regime", "id", "period"]).itertuples()]
res.append("**Новые сделки по случаю (b = (б), v = (в), a = (а)), p=3**\n\n" + md(cs, ["id", "период", "случай", "n", "Σ $", "плюс / минус", "стопы n / Σ $"]))
ds = [[r.id, r.period, r.depth_natr, str(r.n), f2(r.sum_usd), f"{r.win_n} / {r.loss_n}", f"{r.stops_n} / {r.stops_usd:.0f}"] for r in bd[(bd.p == 3) & bd.regime.isin(["E0", "E200"])].sort_values(["regime", "id", "period"]).itertuples()]
res.append("**Новые сделки по глубине за весь сетап (NATR), p=3**\n\n" + md(ds, ["id", "период", "глубина", "n", "Σ $", "плюс / минус", "стопы n / Σ $"]))
fn = [[r.id, str(r.pierced), str(r.no_return), str(r.returned), str(r.case_b), str(r.case_v), str(r.case_a), str(r.not_in_mask), str(r.too_deep), str(r.late), str(r.cand_minutes), str(r.signals),
       str(r.sig_level_spent), str(r.sig_coin_busy), str(r.sig_no_slots), str(r.sig_no_outcome), str(r.sig_traded)] for r in fu[(fu.p == 3) & fu.regime.isin(["E0", "lat4"])].itertuples()]
res.append("**Воронка закола, сумма по 10 окнам (всё окно, не только А / Б), p=3**\n\n" + md(fn, ["id", "проколов", "без возврата", "с возвратом", "(б)", "(в)", "(а)", "мимо маски", "глубже swd", "(а) поздно", "кандидат-минут", "сигналов",
                                                                                          "уровень исчерпан", "монета занята", "нет слотов", "нет исхода", "сделка"]))
open("/data/p42-tk832/card_tables.md", "w", encoding="utf-8").write("\n\n".join(res) + "\n")
