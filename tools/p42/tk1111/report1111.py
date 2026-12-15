#!/usr/bin/env python3
"""TK-1111: the tables of the results file from the machine outputs (nothing is typed by hand).

usage: report1111.py <xnull.csv> <engine.csv> <engine.json> <out dir>
Out: <out>/nulls.md (per line: which nulls a reading clears), <out>/engine.md (A: the RULE picks against the grid and their twins; B: the E + delta cells).
«clears» is the rule written for this task before the numbers were read: a null is cleared by a reading when its raw p is at most 0.05 (rank: the one-sided normal p of the z of the
within-month ranks); the Holm column clears when the adjusted p within the family is at most 0.05. A mark is a label of the reading, never a closure (RULEBOOK §4)."""
import csv
import json
import os
import sys
from collections import OrderedDict

ALPHA = 0.05
FAM_TITLE = {"registered": "the four registered procedures", "worst-first": "the «worst month first» selectors", "strata": "the sum inside strata of the loss of one stop (|loss per stop| at most 1.6 / 2.5 / 3.3 % of the deposit)"}


def mark(p):
    return "yes" if p <= ALPHA else "no"


def f(x, d=2):
    return f"{float(x):.{d}f}"


def nulls(rows, out):
    md = ["# TK-1111 step 1: the nulls, the selectors and the strata from the stored dumps of sweep 1\n",
          "Unit: pp a month of the 500 $ deposit (one place, no leverage, engine fills E in the grid), Σ of the 11 fold differences «pick − the base cell of the line, same month» ÷ 11; "
          "headline walk = expanding (training from 2025-08, tests 2026-01 … 2026-11), the reversed walk = training from 2026-11 backwards, tests 2026-01 … 2025-12 stepping back (11 folds, the only walk that tests 2025-08 … 2025-12). "
          "Trial count N = the variants of the panel (cells), printed per row of the CSV; draws of the re-selection null: 1 000 (the smallest p it can print is 0.001).\n",
          f"Clears = raw p at most {ALPHA} (rank: one-sided normal p of the z of the within-month ranks; fixed = exact sign flip of the 11 differences, picks held, 2^11 patterns; re-selection = sign flip of every variant's difference per month "
          "with the selection redone in each draw); Holm = the step-down adjusted p of the re-selection null within the family of the table, at most 0.05. Found on seen data; a label of the reading.\n"]
    fams = OrderedDict()
    for r in rows:
        fams.setdefault(r["family"], []).append(r)
    for fam, rs in fams.items():
        md.append(f"\n## {FAM_TITLE.get(fam, fam)}\n")
        md.append("| panel | procedure | N cells | Σ Δ pp a month | folds >0 / <0 / =0 | worst test month | months <0 (base) | rank z (p) | rank | fixed picks p | fixed | re-selection p | re-sel. | Holm (family) | Holm | null Σ 5th … 95th |")
        md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for r in rs:
            md.append(f"| {r['panel']} | {r['procedure']} | {int(r['N_cells']):,} | {f(r['delta_pp_month'])} | {r['folds_above_0']} / {r['folds_below_0']} / {r['folds_at_0']} | {f(r['worst_test_month_pp'])} | "
                      f"{r['test_months_below_0']} ({r['base_months_below_0']}) | {f(r['rank_z'])} ({f(r['p_rank'], 4)}) | {mark(float(r['p_rank']))} | {f(r['p_flip_fixed_picks'], 4)} | {mark(float(r['p_flip_fixed_picks']))} | "
                      f"{f(r['p_flip_reselect'], 3)} | {mark(float(r['p_flip_reselect']))} | {f(r['holm_reselect_family'], 3)} | {mark(float(r['holm_reselect_family']))} | {f(r['null_sum_lo5_pp_month'])} … {f(r['null_sum_hi95_pp_month'])} |")
    # per line summary of the registered family: which nulls the four readings clear
    md.append("\n## Per line: which nulls the registered readings clear (total / months-up × expanding / reversed)\n")
    md.append("| panel | rank | fixed picks | re-selection | Holm (family of 40) |")
    md.append("|---|---|---|---|---|")
    reg = [r for r in rows if r["family"] == "registered"]
    for panel in OrderedDict((r["panel"], 0) for r in reg):
        rs = [r for r in reg if r["panel"] == panel]
        def cell(key, thr=ALPHA):
            ok = [r["procedure"].replace("total", "T").replace("monthsup", "M").replace("-expanding", "e").replace("-reversed", "r") for r in rs if float(r[key]) <= thr]
            return f"{len(ok)} of {len(rs)}" + (f" ({', '.join(ok)})" if ok else "")
        md.append(f"| {panel} | {cell('p_rank')} | {cell('p_flip_fixed_picks')} | {cell('p_flip_reselect')} | {cell('holm_reselect_family')} |")
    md.append("\n(T = total, M = months-up, e = expanding, r = reversed.)\n")
    open(os.path.join(out, "nulls.md"), "w", encoding="utf-8", newline="\n").write("\n".join(md) + "\n")


def engine(rows, out):
    md = ["# TK-1111 step 2: the engine checks (srv, the sweep's PGO binary, `breakout tick --variants`, 16 windows, E fills)\n",
          "Unit: % of the 500 $ deposit, one place, no leverage, Bybit VIP 3 maker 1.4 / taker 3.5 bps, delay 4 ms; 16 monthly buckets 2025-08 … 2026-11 (the 17th apart); pp a month = Σ of the 16 buckets ÷ 16, always beside the worst month and the months below 0. "
          "Trades = first come (`busy`), the classes as `tools/p42/tk1110/stage2.py`.\n",
          "\n## A. The RULE picks: engine against the grid, with the twin without the rule and the best price-alone column\n",
          "| cell | rule column | exit core (s n_tp rf t_low t_high) | trades | pp a month | worst month | months <0 | stops n · Σ | small minuses n · Σ | wins n · Σ | перехай d | DD % | max month diff to grid | Σ16 diff to grid |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        if r["group"] not in ("rule", "twin_none", "twin_price"):
            continue
        k = dict(t.split("=", 1) for t in r["keys"].split())
        core = " ".join(k.get(x, "?") for x in ("s", "n_tp", "rf", "t_low", "t_high"))
        md.append(f"| {r['cell']} | {r['rule']} | {core} | {r['trades16']} | {r['pp_a_month']} | {r['worst_month']} | {r['months_below_0']} | {r['stops_n']} · {r['stops_sum']} | {r['small_n']} · {r['small_sum']} | "
                  f"{r['wins_n']} · {r['wins_sum']} | {r['rehigh_days']} | {r['dd']} | {r['grid_max_month_diff']} | {r['grid_sum16_diff']} |")
    md += ["\n## B. The E + Δ cells (E from the engine; E + Δ = a MODEL on the engine's exit-kind counts, see `tools/p42/tk1111/engine_read.py`)\n",
           "| cell | keys (over the base line) | trades | E pp a month | gain vs base | E + Δ model pp a month | gain vs base | worst month | months <0 | stops n · Σ | small minuses n · Σ | wins n · Σ | R:R | перехай d | DD % | exit kinds |",
           "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    base = next((r for r in rows if r["cell"] == "ed_base"), None)
    for r in rows:
        if r["group"] != "ed":
            continue
        gE = float(r["pp_a_month"]) - float(base["pp_a_month"]) if base else float("nan")
        gD = float(r["e_plus_delta_pp"]) - float(base["e_plus_delta_pp"]) if base else float("nan")
        md.append(f"| {r['cell']} | {r['keys'] or 'base'}{' + xr=' + r['rule'] if r['rule'] != 'none' else ''} | {r['trades16']} | {r['pp_a_month']} | {gE:+.2f} | {r['e_plus_delta_pp']} | {gD:+.2f} | {r['worst_month']} | {r['months_below_0']} | "
                  f"{r['stops_n']} · {r['stops_sum']} | {r['small_n']} · {r['small_sum']} | {r['wins_n']} · {r['wins_sum']} | {r['rr']} | {r['rehigh_days']} | {r['dd']} | {r['kinds']} |")
    open(os.path.join(out, "engine.md"), "w", encoding="utf-8", newline="\n").write("\n".join(md) + "\n")


def extra(ej, out):
    """C: WR, the longest rows, the robustness of the E + delta cells and their monthly lines (parts by month)."""
    d = json.load(open(ej, encoding="utf-8"))
    rows = [r for r in d["rows"] if r["group"] == "ed"]
    months = [f"2025-{m:02d}" for m in range(8, 13)] + [f"2026-{m:02d}" for m in range(1, 12)]
    md = ["\n## C. Robustness and the monthly lines of the E + Δ cells (E, 16 buckets; parts by month, never a single figure)\n",
          "| cell | WR % | R:R | stops in a row | minuses in a row | pp a month | without top 3 trades | without top 10 trades | without the best month (÷ 15) | without the best coin | best coin | 17th bucket |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        md.append(f"| {r['cell']} | {r['wr']:.1f} | {r['rr']:.2f} | {r['stops_row']} | {r['minus_row']} | {r['pp']:.3f} | {r['no_top3']:.3f} | {r['no_top10']:.3f} | {r['no_bestmonth']:.3f} | {r['no_bestcoin']:.3f} | {r['best_coin']} | {r['b17']:.2f} |")
    md += ["\nMonthly nets, % of the 500 $ deposit (Σ of the trades of the month of their signal day):\n",
           "| month | " + " | ".join(r["cell"] for r in rows) + " |", "|---|" + "---|" * len(rows)]
    for i, mo in enumerate(months):
        md.append(f"| {mo} | " + " | ".join(f"{d['monthly'][r['cell']][i]:.2f}" for r in rows) + " |")
    with open(os.path.join(out, "engine.md"), "a", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(md) + "\n")


def main():
    xn, en, ej, out = sys.argv[1:5]
    os.makedirs(out, exist_ok=True)
    nulls(list(csv.DictReader(open(xn, encoding="utf-8"))), out)
    engine(list(csv.DictReader(open(en, encoding="utf-8"))), out)
    extra(ej, out)
    json.dump(json.load(open(ej, encoding="utf-8")).get("beta"), open(os.path.join(out, "beta.json"), "w"))
    print("ok")


main()
