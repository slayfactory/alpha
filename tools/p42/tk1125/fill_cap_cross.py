#!/usr/bin/env python
"""TK-1125 fill cap, item 4 cross-check (glue: joins two finished tables, computes nothing of the engine).

The engine's cap 100 % net (kb/task/TK-1125/fill-cap/books.tsv, cut.tsv) against the fill-realism `scaled net` model column
(kb/task/TK-1125/fill-realism/coins.tsv `net_scaled_maker_fill`: net x min(1, 1 / participation) of the maker fills, linear, the unfilled part not valued).
The `fs` row (side rules, no cap) separates the taker-price / side-aware-touch effect (the critic's F1 / F2) from the cap.

  python -I tools/p42/tk1125/fill_cap_cross.py [--cap kb/task/TK-1125/fill-cap] [--real kb/task/TK-1125/fill-realism] [--out kb/task/TK-1125/fill-cap/cross.md]
"""
import argparse
import csv
import sys
from pathlib import Path

BOOKS = ["off", "stop", "c2", "c4"]


def rows(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cap", default="kb/task/TK-1125/fill-cap")
    ap.add_argument("--real", default="kb/task/TK-1125/fill-realism")
    ap.add_argument("--out", default=None)
    a = ap.parse_args()
    cap, real = Path(a.cap), Path(a.real)
    books = {(r["book"], r["row"]): r for r in rows(cap / "books.tsv")}
    cut = {}
    for r in rows(cap / "cut.tsv"):
        cut[(r["book"], r["row"], r["coin"])] = r
    model = {}
    for r in rows(real / "coins.tsv"):
        model[(r["book"], r["coin"])] = r

    out = []
    p = out.append
    p("# Cap 100 % against the fill-realism scaled-net model (TK-1125)\n")
    p("Model = `net_scaled_maker_fill` of `kb/task/TK-1125/fill-realism/coins.tsv` (measured net x min(1, 1 / participation of the maker fills in the fill second); nothing re-entered, taker exits not scaled). Engine = the pass of `fill_cap.sh` (the lot's weighted $ in the engine's own path: the capped lot changes what the book does next).\n")
    p("| book | measured net (model input) | model: scaled net | engine none | engine fs (side rules) | engine cap100 | cap100 - model | cap100 - fs | cap25 |")
    p("|---|---|---|---|---|---|---|---|---|")
    for b in BOOKS:
        m = model[(b, "all")]
        mn = float(m["net_scaled_maker_fill"])
        g = {k: float(books[(b, k)]["net_usd"]) for k in ("none", "fs", "cap100", "cap25")}
        p(f"| {b} | {float(m['net_usd']):.0f} | {mn:.0f} | {g['none']:.0f} | {g['fs']:.0f} | {g['cap100']:.0f} | {g['cap100'] - mn:+.0f} | {g['cap100'] - g['fs']:+.0f} | {g['cap25']:.0f} |")

    p("\n## By coin: the coins where the engine's cap-100 net and the model differ most (per book, top 8 by |difference|; LYNUSDT and AKEUSDT always)\n")
    for b in BOOKS:
        diffs = []
        for (bk, row, coin), r in cut.items():
            if bk != b or row != "cap100":
                continue
            m = model.get((b, coin))
            mn = float(m["net_scaled_maker_fill"]) if m else 0.0
            en = float(r["net_row"])
            diffs.append((en - mn, coin, float(r["net_none"]), mn, en, int(r["lots_none"]), int(r["lots_row"])))
        diffs.sort(key=lambda x: -abs(x[0]))
        tot_abs = sum(abs(d[0]) for d in diffs)
        tot = sum(d[0] for d in diffs)
        p(f"### {b}: sum of (engine - model) over {len(diffs)} coins = {tot:+.0f} $; sum of |difference| = {tot_abs:.0f} $\n")
        p("| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |")
        p("|---|---|---|---|---|---|---|")
        shown = set()
        for d in diffs[:8] + [x for x in diffs if x[1] in ("LYNUSDT", "AKEUSDT")]:
            if d[1] in shown:
                continue
            shown.add(d[1])
            p(f"| {d[1]} | {d[2]:.0f} | {d[3]:.0f} | {d[4]:.0f} | {d[0]:+.0f} | {d[5]} | {d[6]} |")
        p("")
    text = "\n".join(out) + "\n"
    if a.out:
        Path(a.out).write_text(text, encoding="utf-8", newline="\n")
    sys.stdout.write(text[:6000])


if __name__ == "__main__":
    main()
