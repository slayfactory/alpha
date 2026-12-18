"""TK-1125 spec v2: the tables of `kb/task/TK-1125/spec-v2.md`, made from the stored per-coin csv files (no engine run).

Reads `kb/task/TK-1125/data/wick-only/`: `e1-exit-grid/base-per-coin.csv` (the composed base, = `e2-exit-grid/base-per-coin.csv`),
`e2-exit-grid/exit-grid-per-coin.csv.gz` (rule `ctrfrz30s`, the P1a band mark), `p1a-phase-step/noise-band.csv`,
`p1b-leg-floor/per-coin-variants.csv`. Writes one markdown fragment per table to the output directory.
Usage: python -I spec_v2_tables.py <repo root> <out dir>
"""
import collections
import csv
import gzip
import os
import sys

ROOT, OUT = sys.argv[1], sys.argv[2]
D = os.path.join(ROOT, "kb/task/TK-1125/data/wick-only")
COLS = ("coin", "trades", "net %", "gross profit %", "gross loss %", "max dd %", "Sharpe (daily)", "best trade %",
        "worst trade %", "max losses in a row", "win %", "MFE % med / worst", "MAE % med / worst", "capital $", "net $")


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return 0.0


def row_md(r, extra=()):
    c = [r["coin"].replace("USDT", ""), "%d" % num(r["trades"]), "%.2f" % num(r["net_pct"]), "%.2f" % num(r["gross_profit_pct"]),
         "%.2f" % num(r["gross_loss_pct"]), "%.2f" % num(r["max_dd_pct"]), "%.2f" % num(r["sharpe"]), "%.2f" % num(r["best_pct"]),
         "%.2f" % num(r["worst_pct"]), "%d" % num(r["max_losses_row"]), "%.1f" % num(r["win_pct"]),
         "%.2f / %.2f" % (num(r["mfe_med_pct"]), num(r["mfe_min_pct"])), "%.2f / %.2f" % (num(r["mae_med_pct"]), num(r["mae_worst_pct"])),
         "%d" % num(r["capital"]), "%.0f" % num(r["net_usd"])]
    return "| " + " | ".join(c[:2] + list(extra) + c[2:]) + " |"


def head_md(extra=()):
    h = list(COLS[:2]) + list(extra) + list(COLS[2:])
    return "| " + " | ".join(h) + " |\n|" + "---|" * len(h)


base = list(csv.DictReader(open(os.path.join(D, "e1-exit-grid/base-per-coin.csv"))))
base.sort(key=lambda r: -num(r["net_pct"]))
band = {r["coin"]: r for r in csv.DictReader(open(os.path.join(D, "p1a-phase-step/noise-band.csv")))}
rows = list(csv.DictReader(gzip.open(os.path.join(D, "e2-exit-grid/exit-grid-per-coin.csv.gz"), "rt")))
frz = {r["coin"]: r for r in rows if r["rule"] == "ctrfrz30s"}

with open(os.path.join(OUT, "base-table.md"), "w", encoding="utf-8") as f:
    f.write(head_md() + "\n" + "\n".join(row_md(r) for r in base) + "\n")

ex = ("Δ net vs base, pp", "P1a band, pp", "vs band")
with open(os.path.join(OUT, "frozen-table.md"), "w", encoding="utf-8") as f:
    f.write(head_md(ex) + "\n")
    for r in base:
        z = frz[r["coin"]]
        f.write(row_md(z, ("%+.2f" % num(z["delta_net_pct_vs_base_pp"]), "%.2f" % num(z["p1a_band_pp"]), z["vs_p1a_band"])) + "\n")

# counts of the base: coins above / below zero by the coin's number of trades
lines = ["| part of the base (by the coin's own trades) | coins | trades | coins net % > 0 | coins net % < 0 |", "|---|---|---|---|---|"]
for name, lo, hi in (("< 10 trades", 0, 9), ("10 – 29 trades", 10, 29), ("≥ 30 trades", 30, 10 ** 6), ("all", 0, 10 ** 6)):
    cl = [r for r in base if lo <= num(r["trades"]) <= hi]
    lines.append("| %s | %d | %d | %d | %d |" % (name, len(cl), sum(num(r["trades"]) for r in cl),
                                                 sum(num(r["net_pct"]) > 0 for r in cl), sum(num(r["net_pct"]) < 0 for r in cl)))
flz = [num(frz[r["coin"]]["net_pct"]) for r in base]
lines.append("| frozen centre 30 s, all (same 1 998 fills) | %d | %d | %d | %d |" % (len(base), sum(num(r["trades"]) for r in base),
                                                                                     sum(x > 0 for x in flz), sum(x < 0 for x in flz)))
open(os.path.join(OUT, "counts-table.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")

# P1b variants against the P1a band (read here from the stored files; the P1b README had no band yet)
pv = collections.defaultdict(dict)
for r in csv.DictReader(open(os.path.join(D, "p1b-leg-floor/per-coin-variants.csv"))):
    pv[r["variant"]][r["sym"]] = r
b0 = pv["W10 p15 (base)"]
coins = [c for c, r in b0.items() if num(r["trades"]) > 0 and c in band]
big = [c for c in coins if num(b0[c]["trades"]) >= 10]
lines = ["| variant | coins with a base fill: inside / outside above / outside below | coins with ≥ 10 base trades: inside / above / below |", "|---|---|---|"]
for v in ("W3", "W5", "W20", "W30", "W60", "q0", "q5", "q30", "q50", "1V", "2V", "4V", "nofloor"):
    cells = []
    for grp in (coins, big):
        oa = ob = 0
        for c in grp:
            x = pv[v].get(c)
            d = (num(x["net_pct"]) if x else 0.0) - num(b0[c]["net_pct"])
            if abs(d) > num(band[c]["band_pp"]):
                oa, ob = oa + (d > 0), ob + (d < 0)
        cells.append("%d / %d / %d" % (len(grp) - oa - ob, oa, ob))
    lines.append("| %s | %s | %s |" % (v, cells[0], cells[1]))
lines.append("| (coins) | %d | %d |" % (len(coins), len(big)))
open(os.path.join(OUT, "p1b-band-table.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("ok", len(base), len(coins), len(big))

# the named coins under the exits (E1 + E2 files) and under the entry gates (E1 §5 file), net % (max drawdown %) of the coin's own capital
NAMED = ("UAIUSDT", "SIRENUSDT", "QUSDT", "IRYSUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT")
e1 = {(r["rule"], r["coin"]): r for r in csv.DictReader(gzip.open(os.path.join(D, "e1-exit-grid/exit-grid-per-coin.csv.gz"), "rt"))}
e2 = {(r["rule"], r["coin"]): r for r in rows}
src = (("base", e1), ("stop1d", e1), ("stop4d", e1), ("cut2d", e1), ("tstop_a0_b0.25", e1), ("ttakeI4V", e1),
       ("ctrfrz30s", e2), ("takepct0.5", e2), ("nstop2N", e2), ("nstop8N", e2))


def cell(t, rule, coin):
    r = t.get((rule, coin))
    return "–" if r is None else "%.1f (%.1f; %d)" % (num(r["net_pct"]), num(r["max_dd_pct"]), num(r["trades"]))


lines = ["| exit rule | " + " | ".join(c.replace("USDT", "") for c in NAMED) + " |", "|" + "---|" * (len(NAMED) + 1)]
for rule, t in src:
    lines.append("| %s | " % rule + " | ".join(cell(t, rule, c) for c in NAMED) + " |")
open(os.path.join(OUT, "named-exits-table.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")

gt = {(r["gate"], r["coin"]): r for r in csv.DictReader(gzip.open(os.path.join(D, "e1-exit-grid/gates-per-coin.csv.gz"), "rt")) if r["exit"] == "centre (base)"}
gates = ("none", "wick age <= 3 h", "wick age <= 6 h", "wick age <= 12 h", "approach share >= 0.33", "approach share >= 0.5", "depth <= 10 V", "cap 1", "cap 2",
         "pre sweep $ >= own earlier median", "no swing point of 4 h within 10 V beyond the entry")
lines = ["| entry gate (flag on the base, centre exit) | " + " | ".join(c.replace("USDT", "") for c in NAMED) + " |", "|" + "---|" * (len(NAMED) + 1)]
for g in gates:
    lines.append("| %s | " % g + " | ".join(cell(gt, g, c) if False else ("–" if (g, c) not in gt else "%.1f (%.1f; %d)" % (num(gt[(g, c)]["net_pct"]), num(gt[(g, c)]["max_dd_pct"]), num(gt[(g, c)]["trades"]))) for c in NAMED) + " |")
open(os.path.join(OUT, "named-gates-table.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
