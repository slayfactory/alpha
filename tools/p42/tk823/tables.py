#!/usr/bin/env python3
"""TK-823: реестр, счётчик испытаний и карта сожжённости из TSV (в git) → sqlite; печать таблиц карточки в Markdown.
  python3 tables.py load [<sqlite>]     — ledger.tsv, trials.tsv, burn_map.tsv → таблицы `ledger`, `trials`, `burn_map`
  python3 tables.py md <что> [<sqlite>] — что: ledger | trials | burn | power | plateau | tests
"""
import csv
import os
import sqlite3
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DB = "/data/p42-tk823/tk823.sqlite"


def rows(name):
    p = os.path.join(HERE, name)
    if not os.path.exists(p):
        return [], []
    with open(p, encoding="utf-8", newline="") as f:
        r = list(csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE))
    return r[0], [x for x in r[1:] if x]


def load(db):
    con = sqlite3.connect(db)
    for tab, fn in (("ledger", "ledger.tsv"), ("trials", "trials.tsv"), ("burn_map", "burn_map.tsv")):
        head, body = rows(fn)
        if not head:
            continue
        con.execute(f"DROP TABLE IF EXISTS {tab}")
        con.execute(f"CREATE TABLE {tab} ({', '.join(chr(34) + h + chr(34) + ' TEXT' for h in head)})")
        con.executemany(f"INSERT INTO {tab} VALUES ({', '.join('?' * len(head))})", [b + [""] * (len(head) - len(b)) for b in body])
        print(tab, len(body))
    con.commit()


def tsv_md(fn):
    head, body = rows(fn)
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for b in body:
        print("| " + " | ".join(x.replace("|", "/") for x in b) + " |")


def u(x, nd=1):
    return "—" if x is None else f"{x:.{nd}f}".replace(".", ",").replace("-", "−")


def md(what, db):
    con = sqlite3.connect(db)
    if what in ("ledger", "trials", "burn"):
        tsv_md({"ledger": "ledger.tsv", "trials": "trials.tsv", "burn": "burn_map.tsv"}[what])
    elif what == "power":
        print("| раунд | период решения | вариантов | опровергнуто | не увидели | Σ $ R2 | полезный эффект U, $ | МРЭ 80 %, $: мин – макс | МРЭ / Σ R2, % |")
        print("|---|---|---|---|---|---|---|---|---|")
        for r in con.execute("SELECT round, period, count(*), sum(status='опровергнуто'), sum(status='не увидели'), avg(r2_usd), avg(useful_usd),"
                             " min(CASE WHEN se_usd > 1 THEN mde80_usd END), max(mde80_usd) FROM power WHERE status != 'описательно'"
                             " GROUP BY 1, 2 ORDER BY 1, 2"):
            print(f"| {r[0]} | {r[1]} | {r[2]} | {r[3]} | {r[4]} | {u(r[5])} | {u(r[6])} | {u(r[7], 0)} – {u(r[8], 0)} | {u(100 * r[7] / r[5], 0)} – {u(100 * r[8] / r[5], 0)} |")
        print()
        print("| раунд | вариант | период | сделок | Σ $ | Δ к R2, $ | ДИ Холма | МРЭ 80 %, $ | просадка вар. / R2, $ | статус |")
        print("|---|---|---|---|---|---|---|---|---|---|")
        for r in con.execute("SELECT round, variant, period, trades, var_usd, delta_usd, lo_usd, hi_usd, mde80_usd, dd_var, dd_r2, status FROM power"
                             " ORDER BY round, period, variant"):
            print(f"| {r[0]} | {r[1]} | {r[2]} | {r[3]} | {u(r[4])} | {u(r[5])} | [{u(r[6], 0)}; {u(r[7], 0)}] | {u(r[8], 0)} | {u(r[9])} / {u(r[10])} | {r[11]} |")
    elif what == "plateau":
        print("| ось | сосед | значение | сделок М1 | Σ $ М1 | сделок М2 | Σ $ М2 | доля центра | по правилу Т5 |")
        print("|---|---|---|---|---|---|---|---|---|")
        for r in con.execute("SELECT axis, side, val, m1_n, m1_sum, m2_n, m2_sum, share_of_centre, verdict FROM plateau"):
            print(f"| {r[0]} | {r[1]} | {u(r[2], 2) if r[2] is not None else 'нет в сетке'} | {r[3] if r[3] is not None else '—'} | {u(r[4])} | {r[5] if r[5] is not None else '—'} |"
                  f" {u(r[6])} | {u(r[7], 2)} | {r[8]} |")
    elif what == "tests":
        print("| тест | срез | метрика | значение | пометка |")
        print("|---|---|---|---|---|")
        for r in con.execute("SELECT test, scope, metric, value, note FROM tests"):
            print(f"| {r[0]} | {r[1]} | {r[2]} | {u(r[3], 3)} | {r[4]} |")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "load"
    if cmd == "load":
        load(sys.argv[2] if len(sys.argv) > 2 else DB)
    else:
        md(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else DB)
