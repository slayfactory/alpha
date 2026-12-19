#!/usr/bin/env python3
"""TK-1125 trend filter, amendment A3 (PS-1427): format the stored outputs of `alpha-wick regimer4pair` and `regimecheck --check episodes` into README tables.
Glue only (reads CSV, writes markdown): usage `python trend_filter_a3_tables.py <run dir>`; writes `<run dir>/a3/readme-fragments.md`."""
import csv, sys
from pathlib import Path

run = Path(sys.argv[1])
a3 = run / "a3"


def rows(p):
    with open(p, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def f2(x):
    return f"{float(x):.2f}"


bars = rows(a3 / "r4-pair-bars.csv")
pair = rows(a3 / "r4-pair.csv")
cells = {r["cell"]: r for r in rows(a3 / "r4-pair-cells.csv")}
picks = [r["cell"] for r in rows(run / "split.csv")]
out = []
out.append("**Bars and the cells above them, per choice and control** (one part per month; `bar` = best-of-94 of the pair z; «above» = observed cells; chance = draw-grids of the same 500 draws read through the same permutations):\n")
out.append("| choice | control | bar | cells above (observed) | chance mean | share of draw-grids with ≥ 1 / ≥ 2 | reading (PS-1424 § 5 (5)) |\n|---|---|---|---|---|---|---|")
for r in bars:
    out.append(f"| {r['choice']} | {r['control']} | {f2(r['bar'])} | {r['observed_above']} | {float(r['chance_mean']):.3f} | {float(r['share_ge1']):.3f} / {float(r['share_ge2']):.3f} | {r['reading']} |")
out.append("")
out.append("**The two C4 cells, per choice** (z of the pair of parts, A and B of one `<base>-<phase>`):\n")
out.append("| cell | choice | z R1 | bar R1 | z R4 | bar R4 | above R1 | above R4 | above both |\n|---|---|---|---|---|---|---|---|---|")
for r in pair:
    if r["cell"].startswith("c4-w240-y"):
        out.append(f"| {r['cell']} | {r['choice']} | {f2(r['z_r1'])} | {f2(r['bar_r1'])} | {f2(r['z_r4'])} | {f2(r['bar_r4'])} | {r['above_r1']} | {r['above_r4']} | {r['above_both']} |")
out.append("")
out.append("**The 11 cells above the 16-part R1 bar, and the ten picks, by `n_both`** (choices of 8 above both bars; «holds» = ≥ 6):\n")
out.append("| cell | z16 R1 | z16 R4 | choices above R1 | above R4 | above both (`n_both`) | holds |\n|---|---|---|---|---|---|---|")
shown = [c for c, r in cells.items() if r["above_r1_16"] == "true"]
for c in shown + [p for p in picks if p not in shown]:
    r = cells.get(c)
    if r and r["usable"] == "true":
        out.append(f"| {c}{' (pick)' if c in picks else ''} | {f2(r['z16_r1'])} | {f2(r['z16_r4'])} | {r['n_above_r1']} | {r['n_above_r4']} | {r['n_both']} | {r['holds']} |")
out.append("")
out.append(f"Cells with `n_both` ≥ 6: {sum(1 for r in cells.values() if r['holds'] == 'true')} of {sum(1 for r in cells.values() if r['usable'] == 'true')} usable cells; with `n_both` ≥ 1: {sum(1 for r in cells.values() if r['usable'] == 'true' and int(r['n_both']) >= 1)}.\n")
out.append("**Episodes of the two C4 cells** (episode = a maximal run of consecutive refused fills of the coin in its entry-time order; distinct = the runs' [first, last] intervals of the 8 parts merged where they overlap; the span column is last − first refused entry over the 8 parts):\n")
out.append("| month | cell | coins with a refusal | refused fills per part (min / median / max, summed over coins) | distinct episodes (sum over coins) | the coins of the largest money change |\n|---|---|---|---|---|---|")
for m in ("A", "B"):
    es = rows(a3 / f"episodes-{m}.csv")
    for cell in ("c4-w240-y90-e50", "c4-w240-y80-e50"):
        sub = [r for r in es if r["cell"] == cell]
        n_ep = sum(int(r["distinct_episodes"]) for r in sub)
        out.append(f"| {m} | {cell} | {len(sub)} | {sum(int(r['refused_min']) for r in sub)} / {sum(int(r['refused_med']) for r in sub)} / {sum(int(r['refused_max']) for r in sub)} | {n_ep} | see per-coin table |")
out.append("")
out.append("| month | cell | coin | parts with a refusal | refused fills per part min / median / max | runs per part min / median / max | distinct episodes | first – last refused entry (UTC) |\n|---|---|---|---|---|---|---|---|")
for m, coins in (("B", ("QUSDT", "B2USDT")), ("A", ("AINUSDT",))):
    for r in rows(a3 / f"episodes-{m}.csv"):
        if r["sym"] in coins:
            out.append(f"| {m} | {r['cell']} | {r['sym']} | {r['parts_with_refusal']} | {r['refused_min']} / {r['refused_med']} / {r['refused_max']} | {r['runs_min']} / {r['runs_med']} / {r['runs_max']} | {r['distinct_episodes']} | {r['first_utc']} – {r['last_utc']} |")
(a3 / "readme-fragments.md").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
print("written", a3 / "readme-fragments.md")
