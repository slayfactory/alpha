#!/usr/bin/env python3
"""TK-823: печатает таблицы фазы А из sqlite в Markdown (для карточки kb/task/TK-823.md).  python3 render_a.py [<sqlite>]"""
import sqlite3
import sys

c = sqlite3.connect(sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk823/tk823.sqlite")


def g(variant, scope, metric):
    r = c.execute("SELECT value FROM phase_a WHERE variant=? AND scope=? AND metric=?", (variant, scope, metric)).fetchone()
    return r[0] if r else float("nan")


def f(x, nd=1):
    return f"{x:+.{nd}f}".replace(".", ",").replace("-", "−") if nd else f"{x:.0f}"


def u(x, nd=1):
    return f"{x:.{nd}f}".replace(".", ",")


scopes = [r[0] for r in c.execute("SELECT DISTINCT scope FROM phase_a WHERE variant='r2' ORDER BY rowid")]
print("| срез | сделок | Σ $ | % маржи | 95 % ДИ Σ $ (блочный бутстреп по суткам) | P(Σ ≤ 0) | стопов | стопы $ | плюсов | ср. плюс $ | минусов | ср. минус $ |"
      " просадка $ | % маржи | перехай: длинный / средний / p90 / хвост, сут | Шарп год. (SE) | компаундинг % | топ-5 суток, доля Σ | топ-3 монет, доля Σ |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for s in scopes:
    v = lambda m: g("r2", s, m)  # noqa: E731
    print(f"| {s} | {u(v('trades'), 0)} | {f(v('sum_usd'))} | {f(v('sum_pct_margin'))} | [{f(v('boot_lo95_usd'))}; {f(v('boot_hi95_usd'))}] | {u(v('boot_p_le0'), 3)} |"
          f" {u(v('n_stop'), 0)} | {f(v('usd_stop'))} | {u(v('n_win'), 0)} | {f(v('avg_win_usd'), 2)} | {u(v('n_loss'), 0)} | {f(v('avg_loss_usd'), 2)} |"
          f" {u(v('maxdd_usd'), 1)} | {u(v('maxdd_pct_margin'), 1)} | {u(v('ph_longest_d'), 0)} / {u(v('ph_mean_d'), 1)} / {u(v('ph_p90_d'), 1)} / {u(v('ph_tail_d'), 0)} |"
          f" {f(v('sharpe_ann365'), 2)} ({u(v('sharpe_se'), 2)}) | {f(v('compound_pct'))} | {u(v('top5_days_share'), 2)} | {u(v('top3_coins_share'), 2)} |")
print()
print("| срез | Σ $ до издержек | комиссии $ | фандинг $ | возврат к уровню: n / $ | трейл: n / $ | стоп: n / $ | сделок без тейков: n / $ | тейков | вторых пачек |"
      " 1-я пачка $ | 2-я пачка $ | Σ $ без топ-5 суток | Σ $ без топ-3 монет | худшие 5 суток $ | запас до нуля, бп на сторону | медиана удержания, мин |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for s in scopes[:8]:
    v = lambda m: g("r2", s, m)  # noqa: E731
    print(f"| {s} | {f(v('gross_usd'))} | {u(v('fees_usd'), 1)} | {f(v('funding_usd'), 2)} | {u(v('n_rt'), 0)} / {f(v('usd_rt'))} | {u(v('n_trail'), 0)} / {f(v('usd_trail'))} |"
          f" {u(v('n_stop'), 0)} / {f(v('usd_stop'))} | {u(v('n_takes0'), 0)} / {f(v('usd_takes0'))} | {u(v('takes_total'), 0)} | {u(v('n_lot2'), 0)} | {f(v('usd_lot1_leg'))} |"
          f" {f(v('usd_lot2_leg'))} | {f(v('sum_wo_top5_days_usd'))} | {f(v('sum_wo_top3_coins_usd'))} | {f(v('worst5_days_usd'))} | {u(v('breakeven_bp_per_side'), 2)} | {u(v('hold_min_median'), 2)} |")
print()
print("| срез | Σ $ R2 − база графа 0221 (пара по суткам) | 95 % ДИ | P(Δ ≤ 0) | база: сделок | база: Σ $ |")
print("|---|---|---|---|---|---|")
for s in scopes:
    v = lambda m: g("r2-base", s, m)  # noqa: E731
    print(f"| {s} | {f(v('delta_sum_usd'))} | [{f(v('delta_lo95_usd'))}; {f(v('delta_hi95_usd'))}] | {u(v('delta_p_le0'), 3)} | {u(g('base', s, 'trades'), 0)} | {f(g('base', s, 'sum_usd'))} |")
print()
print("| шов окон | сутки | сделок в окне А / Б / совпало по монете и минуте входа | Σ $ А | Σ $ Б |")
print("|---|---|---|---|---|")
for r in c.execute("SELECT win_a, win_b, lo, hi, days, trades_a, trades_b, same_entry, usd_a, usd_b FROM phase_a_seams WHERE variant='r2'"):
    print(f"| {r[0]} / {r[1]} | {r[2]}…{r[3]} ({r[4]}) | {r[5]} / {r[6]} / {r[7]} | {f(r[8])} | {f(r[9])} |")
