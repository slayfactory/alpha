#!/usr/bin/env python3
"""TK-1125 exit T1, F4 (c): markdown pieces of README 6.9 from `exitr1p-z.tsv`, `exitr1p-parts.tsv`, `exitr1p-carried.tsv`, `exitmae.tsv` (glue; every number is computed by `alpha-wick exitr1p` / `exitmae`).

usage: exitr1p_md.py F4C_DIR WORST_DIR OUT.md
"""
import csv
import sys
from collections import defaultdict


def load(path):
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main(f4c, worst, out):
    z = load(f"{f4c}/exitr1p-z.tsv")
    parts = load(f"{f4c}/exitr1p-parts.tsv")
    car = load(f"{f4c}/exitr1p-carried.tsv")
    mae = load(f"{worst}/exitmae.tsv")
    split = {(r["part"], r["m"]): float(r["tape_gain"]) for r in load(f"{worst}/worst-split.tsv")}
    md = []
    md.append("| choice | m | z cached (bar) | z tape T1 against R1′ cache | z tape T1 against R1′ tape | bar on the R1′ tape | z needed for the bar (× of the z) | above |")
    md.append("|---|---|---|---|---|---|---|---|")
    for r in z:
        md.append(f"| {r['choice']} | {r['m']} | {float(r['z_cache']):.2f} ({float(r['bar_cache']):.2f}) | {float(r['z_t1tape_r1pcache']):.2f} | {float(r['z_t1tape_r1ptape']):.2f} | {float(r['bar_tape']):.2f} | ×{float(r['needs_factor']):.2f} | {r['above_t1tape_r1ptape']} |")
    md.append("")
    md.append("| month | m | R1′ mean per choice, cache → tape `$` (mean of 8) | R1′ sd per choice, cache → tape (model of the draws) | T1 tape gain per choice `$` | T1 tape gain − R1′ cache mean | T1 tape gain − R1′ tape mean |")
    md.append("|---|---|---|---|---|---|---|")
    for mon in "AB":
        for m in ("0", "5", "10"):
            ps = [p for p in parts if p["part"][0] == mon and p["m"] == m]
            n = len(ps)
            sm = sum(float(p["stock_mean"]) for p in ps) / n
            tm = sum(float(p["tape_mean"]) for p in ps) / n
            sdc = sum((float(p["stock_p95"]) - float(p["stock_p5"])) / 3.29 for p in ps) / n
            sdt = sum((float(p["tape_p95"]) - float(p["tape_p5"])) / 3.29 for p in ps) / n
            g = sum(split.get((p["part"], m), 0.0) for p in ps) / n
            md.append(f"| {mon} | {m} | {sm:+.0f} → {tm:+.0f} | {sdc:.0f} → {sdt:.0f} | {g:+.0f} | {g - sm:+.0f} | {g - tm:+.0f} |")
    md.append("")
    tot = sum(int(r["carried_entries"]) for r in car)
    chg = sum(int(r["entries_changed_over_0.5"]) for r in car)
    miss = sum(1 for r in car if int(r["missing_days"]) > 0)
    mis_e = sum(int(r["carried_entries"]) for r in car if int(r["missing_days"]) > 0)
    ent = sum(int(r["pool"]) for r in car)
    md.append(f"R1′ table entries read on the raw tape: {len(car)} touched positions (48 part × margin cells), {ent} entries, of them {tot} carried ({100.0 * tot / ent:.1f} %), {chg} of the carried entries differ from the cache by more than 0.5 `$`; positions with a missing day file inside the span: {miss} ({mis_e} carried entries).")
    md.append("")
    md.append("| month | coin | side | lots | notional `$` | worst mark `$` (% of notional) | worst at (min after the base exit) | first beyond the notional (min) | minutes beyond the notional: total / longest run (prints) | largest adverse move in 1 / 2 / 5 / 10 / 60 min (% of the entry price) |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for r in mae:
        lots = int(r["lots"])
        md.append(f"| {r['month']} | {r['sym']} | {r['side']} | {lots} | {lots * 500} | {float(r['worst_usd']):.0f} ({r['worst_pct_notional']} %) | {r['worst_after_min']} | {r['first_beyond_after_min']} | {r['beyond_total_min']} / {r['beyond_longest_min']} ({r['beyond_longest_prints']}) | {r['adv1m_pct']} / {r['adv2m_pct']} / {r['adv5m_pct']} / {r['adv10m_pct']} / {r['adv60m_pct']} |")
    with open(out, "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
