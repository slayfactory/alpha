#!/usr/bin/env python3
"""TK-1125 retune run A, the equality gate of the driver's account book against the stored calendar table (`calmonth.tsv`).

The control cells (`retune gen --kind controls`, ids 0 = ctrl-r3, 1 = ctrl-r2) are run over the three tune blocks at the four phases; their book rows must equal the rows of the
8 live control parts of `/data/tk1125/retune-v4/controls2/cal-<label>/calmonth.tsv` (the walker's `calmonth`, keys 2026-10 / 2026-11 / 2026-12) in every column that does not depend on the deposit.
Glue only: reads two tables, prints the differences, exit 1 when any.
"""
import csv
import math
import sys

# calmonth column -> book column
PAIRS = [
    ("usd", "net"), ("dd_usd", "dd"), ("wr", "wr"), ("sharpe", "sharpe"), ("loss_run", "loss_run"), ("positions", "n_pos"), ("coins", "coins"),
    ("max_lots", "max_lots"), ("max_lots_sym", "max_lots_coin"), ("perehai", "perehai"), ("perehai_open", "perehai_open"), ("best", "best"), ("worst", "worst"),
    ("n_win", "n_win"), ("usd_win", "usd_win"), ("n_loss", "n_loss"), ("usd_loss", "usd_loss"), ("avg_win", "avg_win"), ("avg_loss", "avg_loss"), ("rr", "rr"),
    ("no_best", "no_best"), ("no_top3", "no_top3"), ("best_coin", "best_coin"),
]
LABELS = {0: "r0", 1: "W10s10"}


def num(x):
    try:
        return float(x)
    except ValueError:
        return None


def main(book_path, cal_root):
    rows = {}
    with open(book_path, encoding="utf-8") as f:
        lines = [ln for ln in f if not ln.startswith("#")]
    for r in csv.DictReader(lines, delimiter="\t"):
        rows[(int(r["cell"]), int(r["part"]), r["block"])] = r
    bad = 0
    checked = 0
    for cell, lab in LABELS.items():
        for ph in (0, 250, 500, 750):
            with open(f"{cal_root}/cal-{lab}-ph{ph}/calmonth.tsv", encoding="utf-8") as f:
                cal = {r["key"]: r for r in csv.DictReader(f, delimiter="\t")}
            for blk in ("2026-10", "2026-11", "2026-12"):
                b = rows.get((cell, ph, blk))
                c = cal.get(blk)
                if b is None or c is None:
                    print(f"MISSING cell={cell} ph={ph} {blk}: book={b is not None} cal={c is not None}")
                    bad += 1
                    continue
                for cc, bc in PAIRS:
                    x, y = c[cc], b[bc]
                    nx, ny = num(x), num(y)
                    checked += 1
                    if nx is None or ny is None or math.isnan(nx) or math.isnan(ny):
                        ok = (x.lower() == y.lower()) or (nx is not None and ny is not None and math.isnan(nx) and math.isnan(ny))
                    else:
                        # calmonth prints 2-4 decimals
                        ok = abs(nx - ny) <= (5.1e-3 if cc == "wr" else 6e-4 + 1e-9 * abs(nx)) if cc not in ("usd", "dd_usd", "usd_win", "usd_loss", "no_best", "no_top3", "best", "worst") else abs(nx - ny) <= 2e-3
                    if not ok:
                        bad += 1
                        print(f"DIFF {lab} ph{ph} {blk} {cc}: calmonth={x} book={y}")
    print(f"compared {checked} values over {len(LABELS) * 4 * 3} rows, {bad} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "/data/tk1125/retune-v4/controls2"))
