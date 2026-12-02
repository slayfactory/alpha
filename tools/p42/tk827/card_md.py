#!/usr/bin/env python3
"""TK-827: card-ready markdown (Russian headers) from /data/p42-tk827/tk827.sqlite after eval.py and mech_rnt.py. Run on srv; prints to stdout.
Per mode (engine / ELAT / EPESS) one table of cells + one table of exit kinds; the reference column "one position" (p=1, PS-1125); mechanism tables; outcome."""
import sqlite3

import pandas as pd

DB = "/data/p42-tk827/tk827.sqlite"
c = sqlite3.connect(DB)
cells = pd.read_sql("select * from ps1124_cells", c)
kinds = pd.read_sql("select * from ps1124_kinds", c)
mlots = pd.read_sql("select * from ps1124_mech_lots", c)
mrnt = pd.read_sql("select * from ps1124_mech_rnt", c)
out = pd.read_sql("select * from ps1124_outcome", c)
MODE_RU = {"engine": "движок", "ELAT": "ELAT (lat=200 ew=200)", "EPESS": "EPESS (lat=200 ew=200 ex=10000)", "one position": "одна позиция (p=1, движок)"}


def f(x, d=2):
    return "" if pd.isna(x) else f"{x:,.{d}f}".replace(",", " ").replace(".", ",")


def table_cells(mode):
    x = cells[cells["mode"] == mode]
    rows = ["| Вариант | Пер. | Σ $ | % маржи | Δ к В0, $ [95 % ДИ] | сделок | плюс: n × ср. $ | минус: n × ср. $ | стопы: n / Σ $ | просадка $ / % | перехай: длин. / ср. / хвост, сут | Шарп | компаунд, % | Δ>0 / Δ<0, сут |",
            "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for _, r in x.sort_values(["variant", "period"]).iterrows():
        d = "—" if pd.isna(r.get("delta_usd")) else f"{f(r.delta_usd)} [{f(r.d_lo)}; {f(r.d_hi)}]"
        dd = "—" if pd.isna(r.get("days_pos")) else f"{int(r.days_pos)} / {int(r.days_neg)}"
        rows.append(f"| {r.variant} | {r.period} | {f(r.sum_usd)} | {f(r.pct_margin, 1)} | {d} | {int(r.n_trades)} | {int(r.win_n)} × {f(r.win_avg)} | {int(r.loss_n)} × {f(r.loss_avg)} | "
                    f"{int(r.stops_n)} / {f(r.stops_usd)} | {f(r.mdd_usd)} / {f(r.mdd_pct, 1)} | {int(r.rehigh_longest)} / {f(r.rehigh_mean, 1)} / {int(r.rehigh_tail)} | {f(r.sharpe_day)} | {f(r.compound_pct, 1)} | {dd} |")
    return "\n".join(rows)


def table_kinds(mode):
    x = kinds[kinds["mode"] == mode]
    ks = sorted(x.kind.unique())
    rows = ["| Вариант | Пер. | " + " | ".join(f"`{k}` n / $" for k in ks) + " |", "|---|---|" + "---|" * len(ks)]
    for (v, p), g in x.sort_values(["variant", "period"]).groupby(["variant", "period"], sort=False):
        d = {r.kind: (int(r.n), r.usd) for _, r in g.iterrows()}
        rows.append(f"| {v} | {p} | " + " | ".join(f"{d[k][0]} / {f(d[k][1])}" if k in d else "0 / 0,00" for k in ks) + " |")
    return "\n".join(rows)


def table_one():
    """Reference column PS-1125: one position vs the engine at p=3 in the same period; sign check."""
    o = cells[cells["mode"] == "one position"].set_index(["variant", "period"])
    b = cells[cells["mode"] == "engine"].set_index(["variant", "period"])
    rows = ["| Вариант | Пер. | Σ $ (p=1) | Δ к В0 при p=1, $ [95 % ДИ] | сделок | стопы: n / Σ $ | просадка $ / % | Δ при p=3, $ | знак Δ при p=3 и p=1 |", "|---|---|---|---|---|---|---|---|---|"]
    for (v, p), r in o.sort_index().iterrows():
        rb = b.loc[(v, p)]
        d = "—" if pd.isna(r.get("delta_usd")) else f"{f(r.delta_usd)} [{f(r.d_lo)}; {f(r.d_hi)}]"
        d3 = "—" if pd.isna(rb.get("delta_usd")) else f(rb.delta_usd)
        if pd.isna(r.get("delta_usd")):
            sg = "—"
        else:
            s1 = int(r.delta_usd > 0.005) - int(r.delta_usd < -0.005)
            s3 = int(rb.delta_usd > 0.005) - int(rb.delta_usd < -0.005)
            sg = "совпадает" if s1 == s3 else "**при одной позиции знак другой**"
        rows.append(f"| {v} | {p} | {f(r.sum_usd)} | {d} | {int(r.n_trades)} | {int(r.stops_n)} / {f(r.stops_usd)} | {f(r.mdd_usd)} / {f(r.mdd_pct, 1)} | {d3} | {sg} |")
    return "\n".join(rows)


print("#### Движок\n\n" + table_cells("engine") + "\n\nВиды выхода (сделок / $):\n\n" + table_kinds("engine"))
print("\n#### ELAT\n\n" + table_cells("ELAT") + "\n\nВиды выхода:\n\n" + table_kinds("ELAT"))
print("\n#### EPESS\n\n" + table_cells("EPESS") + "\n\nВиды выхода:\n\n" + table_kinds("EPESS"))
print("\n#### Столбец «одна позиция» (PS-1125, справочный)\n\n" + table_one() + "\n\nВиды выхода при p=1:\n\n" + table_kinds("one position"))
print("\n#### Механизм\n\nВ1 (`rnt`): лоты, у которых хотя бы один тейк сдвинут к круглому (движок), $ лота в В1 против того же лота в В0:\n")
rows = ["| Пер. | тейков сдвинуто | из них сработало | лотов | $ в В1 | $ тех же лотов в В0 | разница |", "|---|---|---|---|---|---|---|"]
for _, r in mrnt.iterrows():
    rows.append(f"| {r.period} | {int(r.takes_moved)} | {int(r.takes_filled_v1)} | {int(r.lots)} | {f(r.usd_v1)} | {f(r.usd_v0)} | {f(r.diff_usd)} |")
print("\n".join(rows))
print("\nВ2, В3, В4 (`rns`, `lvs`): лоты, закрытые якорем, $ против тех же лотов в В0 (движок):\n")
rows = ["| Режим | Вариант | Вид | Пер. | лотов | $ в варианте | $ тех же лотов в В0 | разница | из них в В0 закрыты трейлом |", "|---|---|---|---|---|---|---|---|---|"]
for _, r in mlots.iterrows():
    rows.append(f"| {r['mode']} | {r.variant} | `{r.kind}` | {r.period} | {int(r.lots)} | {f(r.usd_variant)} | {f(r.usd_same_lots_v0)} | {f(r['diff'])} | {int(r.v0_closed_by_trail)} |")
print("\n".join(rows))
print("\n#### Исход по правилу PS-1124 (механически)\n")
rows = ["| Вариант | Δ А движок [ДИ] | Δ Б движок | Δ А ELAT | Δ А EPESS | механизм | знак механизма совпал | п. 1 вредит | п. 2 кандидат | исход | p Холма (А, движок) |", "|---|---|---|---|---|---|---|---|---|---|---|"]
RU = {"harms on history": "вредит на истории", "forward candidate": "кандидат вперёд", "not seen": "не увидели"}
for _, r in out.iterrows():
    rows.append(f"| {r.variant} | {f(r.delta_A_engine)} {r.ci_A} | {f(r.delta_B_engine)} | {f(r.delta_A_ELAT)} | {f(r.delta_A_EPESS)} | {r.mechanism} | {'да' if r.mechanism_sign_matched else 'нет'} | "
                f"{'да' if r.harms_item1 else 'нет'} | {'да' if r.candidate_item2 else 'нет'} | **{RU[r.outcome]}** | {f(r.p_holm_A_engine, 3)} |")
print("\n".join(rows))
