"""TK-1125 spec v3: the tables of `kb/task/TK-1125/spec-v3.md`, made from the stored per-coin csv files (no engine run).

Reads `kb/task/TK-1125/data/wick-only/`: `r2-depth-window-gate/best-cell-per-coin.csv` (the base: grid RUN W60 s / floor 2 % /
approach share >= 0.33 on 5 / 30 s, one capital per coin), `r5-stack-exits/per-coin-all-cells.csv.gz` and `cells-summary.csv`
(the owner's exit list per stack on that base). Writes markdown fragments to the output directory:
  base-table.md       every coin of the base, the owner's metric set (% first, $ last), sorted by net %
  base-parts.md       the base by the coin's own number of trades (counts of coins, no pooled mean)
  named-coins.md      the nine named coins under the base and the R5 cells (net %; max drawdown %; trades)
  r5-addons.md        the R5 cells that matter, from cells-summary.csv
  coin-sets.md        the base's «outside the band» marks on the two sets of ≥ 30-trade coins (the run's own 12, the E1 base's 17)
Usage: python -I spec_v3_tables.py <repo root> <out dir>
"""
import csv
import gzip
import os
import sys

ROOT, OUT = sys.argv[1], sys.argv[2]
D = os.path.join(ROOT, "kb/task/TK-1125/data/wick-only")
NAMED = ("UAIUSDT", "SIRENUSDT", "QUSDT", "IRYSUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT", "LYNUSDT", "PTBUSDT")
COLS = ("coin", "trades", "episodes", "net %", "gross profit %", "gross loss %", "max dd %", "Sharpe (daily)", "best trade %",
        "worst trade %", "max losses in a row", "win %", "MFE % med / worst", "MAE % med / worst", "capital $", "net $")


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return 0.0


def row_md(r, mark=""):
    c = [r["coin"].replace("USDT", "") + mark, "%d" % num(r["trades"]), "%d" % num(r.get("episodes", 0)), "%.2f" % num(r["net_pct"]),
         "%.2f" % num(r["gross_profit_pct"]), "%.2f" % num(r["gross_loss_pct"]), "%.2f" % num(r["max_dd_pct"]),
         "%.2f" % num(r["sharpe"]), "%.2f" % num(r["best_pct"]), "%.2f" % num(r["worst_pct"]), "%d" % num(r["max_losses_row"]),
         "%.1f" % num(r["win_pct"]), "%.2f / %.2f" % (num(r["mfe_med_pct"]), num(r["mfe_min_pct"])),
         "%.2f / %.2f" % (num(r["mae_med_pct"]), num(r["mae_worst_pct"])), "%d" % num(r["capital"]), "%.0f" % num(r["net_usd"])]
    return "| " + " | ".join(c) + " |"


def head_md(cols):
    return "| " + " | ".join(cols) + " |\n|" + "---|" * len(cols)


base = list(csv.DictReader(open(os.path.join(D, "r2-depth-window-gate/best-cell-per-coin.csv"))))
base.sort(key=lambda r: -num(r["net_pct"]))
with open(os.path.join(OUT, "base-table.md"), "w", encoding="utf-8") as f:
    f.write(head_md(COLS) + "\n")
    f.write("\n".join(row_md(r, "*" if r["cap_src"] != "base" else "") for r in base) + "\n")

# the base by the coin's own trades
lines = ["| part of the base (by the coin's own trades) | coins | trades | coins net % > 0 | coins net % < 0 | coins net % = 0 |",
         "|---|---|---|---|---|---|"]
for name, lo, hi in (("< 10 trades", 0, 9), ("10 – 29 trades", 10, 29), ("≥ 30 trades", 30, 10 ** 6), ("all", 0, 10 ** 6)):
    cl = [r for r in base if lo <= num(r["trades"]) <= hi]
    lines.append("| %s | %d | %d | %d | %d | %d |" % (name, len(cl), sum(num(r["trades"]) for r in cl),
                 sum(1 for r in cl if num(r["net_pct"]) > 0.005), sum(1 for r in cl if num(r["net_pct"]) < -0.005),
                 sum(1 for r in cl if abs(num(r["net_pct"])) <= 0.005)))
caps = [num(r["capital"]) for r in base]
lines.append("")
lines.append("Capital per coin (the E1 base capital; the 3 coins marked * have none and carry the largest capital over the passes): "
             "min %d $, max %d $, %d coins." % (min(caps), max(caps), len(caps)))
vs = {}
for r in base:
    vs[r["vs_base"]] = vs.get(r["vs_base"], 0) + 1
lines.append("Against the E1 base, outside the coin's own P1a band (all 51 coins): above %d, inside %d, below %d."
             % (vs.get("above", 0), vs.get("inside", 0), vs.get("below", 0)))
with open(os.path.join(OUT, "base-parts.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(lines) + "\n")

# the nine named coins under the base and the R5 cells
cells = ("ctrl-live", "stk-cut4", "stk-takenat2", "stk-stopcap2", "tog-stopcap2+takepx2", "ref-ctrpart50", "ref-cut2d", "ref-ttakeI4V")
per = {}
for r in csv.DictReader(gzip.open(os.path.join(D, "r5-stack-exits/per-coin-all-cells.csv.gz"), "rt")):
    if r["cell"] in cells:
        per[(r["cell"], r["coin"])] = r
with open(os.path.join(OUT, "named-coins.md"), "w", encoding="utf-8") as f:
    f.write(head_md(["R5 cell"] + [c.replace("USDT", "") for c in NAMED]) + "\n")
    for c in cells:
        out = []
        for k in NAMED:
            r = per.get((c, k))
            out.append("%.1f (%.1f; %d)" % (num(r["net_pct"]), num(r["max_dd_pct"]), num(r["trades"])) if r else "—")
        f.write("| %s | %s |\n" % (c, " | ".join(out)))

# R5 cells that matter
want = ("ctrl-live", "stk-cut4", "stk-takenat2", "stk-takepx2", "stk-stopcap8", "stk-stopcap2", "tog-stopcap2+takepx2",
        "tog-stopcap5+takepx2", "stk-mem80", "stk-frozen", "ref-ctrpart50", "ref-cut2d", "ref-ttakeI4V")
sm = {r["cell"]: r for r in csv.DictReader(open(os.path.join(D, "r5-stack-exits/cells-summary.csv")))}
with open(os.path.join(OUT, "r5-addons.md"), "w", encoding="utf-8") as f:
    f.write(head_md(["cell", "fills", "coins", "largest dd % (coin)", "ex-UAI money % of E1 base", "% of the gated base's own",
                     "UAI month %", "worst coin %", "outside band ≥ 30 tr. above / below vs gated", "label", "end of tape"]) + "\n")
    for c in want:
        r = sm.get(c)
        if not r:
            continue
        f.write("| %s | %s | %s | %.1f (%s) | %.1f | %.1f | %.1f | %.1f | %s / %s | %s | %s |\n" % (
            c, r["trades"], r["coins"], num(r["largest_dd_pct"]), r["largest_dd_coin"].replace("USDT", ""),
            num(r["exUAI_pct_of_base"]), num(r["exUAI_pct_of_gated"]), num(r["UAI_pct"]), num(r["worst_coin_pct"]),
            r["vs_gated_out_above_30"], r["vs_gated_out_below_30"], r["vs_gated_different"], r["n_end_of_tape"]))
# the two sets of >= 30-trade coins: R2 used the run's own, R0 / R1 / R3 / R5 / R6 the E1 base's
e1 = [r["coin"] for r in csv.DictReader(open(os.path.join(D, "e1-exit-grid/base-per-coin.csv"))) if num(r["trades"]) >= 30]
bm = {r["coin"]: r for r in base}
own = [r["coin"] for r in base if num(r["trades"]) >= 30]
lines = ["| set of ≥ 30-trade coins | coins | above the E1 base's band | below | inside |", "|---|---|---|---|---|"]
for name, cl in (("the run's own (R2)", own), ("the E1 base's (R0, R1, R3, R5, R6)", e1)):
    g = {"above": [], "below": [], "inside": []}
    for c in cl:
        if c in bm:
            g[bm[c]["vs_base"]].append(c.replace("USDT", ""))
    lines.append("| %s | %d | %d: %s | %d: %s | %d |" % (name, len(cl), len(g["above"]), ", ".join(g["above"]), len(g["below"]),
                 ", ".join(g["below"]), len(g["inside"])))
with open(os.path.join(OUT, "coin-sets.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(lines) + "\n")
print("ok")
