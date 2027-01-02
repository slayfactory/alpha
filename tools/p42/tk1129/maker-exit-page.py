#!/usr/bin/env python3
"""Glue: the tables of kb/task/TK-1129/maker-exit.md from maker-exit/rows.tsv. Prints them; computes nothing."""
import csv
import pathlib

D = pathlib.Path(__file__).parents[3] / "kb/task/TK-1129/maker-exit"
rows = {}
with open(D / "rows.tsv", encoding="utf-8") as f:
    for r in csv.reader(f, delimiter="\t"):
        span, arm, kind, side, month, fall, rr, usd, lots = r
        if span == "span":
            continue
        rows[(span, arm, side, month if kind == "month" else "-")] = (
            f"{float(fall):.2f} / {float(rr):.2f} / {float(usd):.0f} / {float(lots):.0f}"
        )
SPANS = ("feb-jul", "oct-18dec", "year")


def table(head, arms):
    print(f"| {head} | February - July (chosen on) | 1.10 - 18.12 (check) | year |\n|---|---|---|---|")
    for name, arm in arms:
        print(f"| {name} | " + " | ".join(rows[(s, arm, "all", "-")] for s in SPANS) + " |")


for s in ("v4", "c"):
    table(
        "version 4" if s == "v4" else "C",
        [("today: market", f"maker-lim-{s}")]
        + [(f"{n}", f"maker-{a}-{s}") for n, a in (
            ("**main: 100 ms at the best price**", "t100"), ("50 ms", "t50"), ("250 ms", "t250"),
            ("one step nearer, 100 ms", "n100"), ("one step nearer, 50 ms", "n50"), ("one step nearer, 250 ms", "n250"),
            ("upper bound: print AT the price, 100 ms", "a100"),
            ("exchange fees 0.02 / 0.05: market", "limfx"), ("exchange fees: main", "t100fx"),
        )],
    )
    print()
print("| year, side | v4 today | v4 main | C today | C main |\n|---|---|---|---|---|")
for side in ("all", "long", "short"):
    print(f"| {side} | " + " | ".join(
        rows[("year", f"maker-{a}", side, "-")] for a in ("lim-v4", "t100-v4", "lim-c", "t100-c")) + " |")
print()
print("| month | v4 today | v4 main | C today | C main |\n|---|---|---|---|---|")
months = sorted({k[3] for k in rows if k[3] != "-"})
for m in months:
    print(f"| {m} | " + " | ".join(
        rows.get(("year", f"maker-{a}", "all", m), "-") for a in ("lim-v4", "t100-v4", "lim-c", "t100-c")) + " |")
