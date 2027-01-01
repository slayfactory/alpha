"""Glue: TK-1125 new-day chain, the page's tables out of `rows.sh`'s files (`year.tsv`, `day.tsv`, `v<b>-year.tsv`): it
prints what those hold, in markdown; nothing is computed. usage: python3 page.py <rows/out> <last new day, D.12>"""

import csv
import sys

out, last = sys.argv[1], sys.argv[2]


def lines(name):
    with open(f"{out}/{name}", encoding="utf-8") as f:
        return [x.rstrip("\n").split("\t") for x in f]


def money(x):
    return f"{float(x):,.0f}".replace(",", " ")


# alpha-rows: kind range row side month fall_usd fall_pct bad_pct risk_reward usd usd_pct lots won_pct
year, day = lines("year.tsv"), lines("day.tsv")
names = [x[2].removesuffix(" [send]") for x in year if x[0] == "row" and x[3] == "all"]


def cell(x):
    return f"{x[6]} % / {x[8]} / {money(x[9])} / {float(x[11]):.0f}"


def find(rows, kind, name, month="-"):
    got = [x for x in rows if x[0] == kind and x[2] == f"{name} [send]" and x[3] == "all" and x[4] == month]
    return cell(got[0]) if got else "-"


print("### Sent orders hold room (`alpha-rows`, one deposit; fall % of 500 $ / risk-reward / $ / lots a grid)\n")
# `alpha-rows` has December as a month: after it the middle column is December alone
dec = f"1.12 - {last}" if last.endswith(".12") else "December"
print(f"| row | 1.02 - {last} | {dec} | {last} alone |\n|---|---|---|---|")
for n in names:
    print(f"| {n} | {find(year, 'row', n)} | {find(year, 'month', n, '202612')} | {find(day, 'row', n)} |")

# dec28 year: book period brake side grid usd fall_usd fall_pct risk_reward trades won_pct worst_usd
print("\n### Versions 1 - 4 (the page's counter, launch brake, four grids / 4; fall % / risk-reward / $ / lots)\n")
print(f"| version | 1.02 - {last} | 1.12 - {last} | {last} alone |\n|---|---|---|---|")
for b in (1, 2, 3, 4):
    got = {x[1]: x for x in lines(f"v{b}-year.tsv") if x[2:5] == ["brake", "all", "4g"]}
    cells = [f"{x[7]} % / {x[8]} / {money(x[5])} / {float(x[9]):.0f}" for x in (got[p] for p in (f"1.02-{last}", f"1.12-{last}", last))]
    print(f"| {b} | " + " | ".join(cells) + " |")

print("\n### By month (fall % / risk-reward / $; the last month to the last day)\n")
shown = [n for n in ("version 4", "C", "B") if n in names]
print("| month | " + " | ".join(shown) + " |\n|---|" + "---|" * len(shown))
months = sorted({x[4] for x in year if x[0] == "month" and x[3] == "all"})
for m in months:
    print(f"| {m[4:] if m < '2027' else m[4:] + '.' + m[2:4]} | " + " | ".join(find(year, "month", n, m).rsplit(" / ", 1)[0] for n in shown) + " |")
