#!/usr/bin/env python3
"""TK-976: compact markdown tables from report.py output (cells.csv, months.csv, summary.json) and cap.csv.

  python3 summ.py <rep_dir> <cap.csv> <out.md>
"""
import csv
import json
import sys

import numpy as np


def f(x, nd=1):
    try:
        v = float(x)
    except (TypeError, ValueError):
        return "—"
    if np.isnan(v):
        return "—"
    return f"{v:+.{nd}f}" if nd is not None else f"{v}"


COLS = ["n", "wr", "mean", "ci", "Σ % notional", "months +", "month mean / sd %", "max days to high", "worst", "max L row",
        "stops n · $", "small n · $", "exit < T", "wins n · $", "Σ $ (1 500 $)", "p=1 n · Σ $", "pay", "move", "placebo move", "kept"]


def row(c):
    return [c["n"], f"{float(c['wr']) * 100:.0f} %", f(c["mean_bps"]), f"[{f(c['ci_lo'])}; {f(c['ci_hi'])}]", f(c["sum_pct_notional"]),
            f"{c['months_pos']} / {c['months']}", f"{f(c['month_mean_pct'], 2)} / {float(c['month_sd_pct']):.2f}", c["max_days_new_high"],
            f(c["worst_bps"], 0), c["max_losses_row"], f"{c['stops_n']} · {f(c['stops_usd'], 0)}", f"{c['small_n']} · {f(c['small_usd'], 0)}", c.get("exit_before_stamp_n", "—"),
            f"{c['wins_n']} · {f(c['wins_usd'], 0)}", f(c["sum_usd"], 0), f"{c['p1_n']} · {f(c['p1_sum_usd'], 0)}", f(c["pay_bps"]),
            f(c["move_bps"]), f(c["placebo_move_bps"]), f"{float(c['kept_share']) * 100:.0f} %" if c["kept_share"] not in ("", "nan") else "—"]


def table(title, cells, label):
    out = [f"\n### {title}\n", "| " + " | ".join([label] + COLS) + " |", "|" + "---|" * (len(COLS) + 1)]
    for lab, c in cells:
        if c is None or c["n"] in ("0", ""):
            continue
        out.append("| " + " | ".join([lab] + [str(x) for x in row(c)]) + " |")
    return out


def main(rep, capp, outp):
    cells = {c["cell"]: c for c in csv.DictReader(open(f"{rep}/cells.csv"))}
    months = {}
    for m in csv.DictReader(open(f"{rep}/months.csv")):
        months.setdefault(m["cell"], []).append(m)
    sm = json.load(open(f"{rep}/summary.json"))
    L = [f"Events with ticks: {sm['events']}; cells: {sm['cells']} (signal × bucket × entry × exit × fee). Units: bps of the entry notional; $ on 1 500 $."]
    ents, exs = ["-60s", "-10s", "-2s"], ["X16", "X60", "X300", "M60", "M300", "S60", "S300"]
    for b in ["ge50", "ge30"]:
        L += table(f"PREV (causal), |prev| {b}, VIP 3 (Bybit) — every entry × exit", [(f"{e} {x}", cells.get(f"PREV|{b}|{e}|{x}|vip3")) for e in ents for x in exs], "entry exit")
    for e, x in [("-60s", "X16"), ("-2s", "X16"), ("-60s", "X60"), ("-60s", "M300")]:
        L += table(f"PREV, VIP 3 (Bybit), {e} {x} — by bucket", [(b, cells.get(f"PREV|{b}|{e}|{x}|vip3")) for b in ["30-50", "50-100", "100-200", "ge200", "ge50"]], "bucket")
        L += table(f"Signals, VIP 3 (Bybit), ge50, {e} {x}", [(s, cells.get(f"{s}|ge50|{e}|{x}|vip3")) for s in ["PREV", "PRED", "ORACLE"]], "signal")
        L += table(f"Fee rows, PREV ge50, {e} {x}", [(fe, cells.get(f"PREV|ge50|{e}|{x}|{fe}")) for fe in ["vip3", "vip3_refund", "vip0", "vip0_bnb"]], "fee")
    # best cells (search mode): PREV / PRED, VIP 3 (Bybit), by mean net with n ≥ 100
    cand = [c for c in cells.values() if c["fee"] == "vip3" and c["signal"] in ("PREV", "PRED") and c["n"] not in ("", "0") and int(c["n"]) >= 100
            and c["bucket"] in ("30-50", "50-100", "100-200", "ge200")]
    cand.sort(key=lambda c: -float(c["mean_bps"]))
    L += table(f"Top 10 of {len(cand)} causal VIP 3 (Bybit) cells (n ≥ 100) by mean net — best of many, descriptive", [(c["cell"], c) for c in cand[:10]], "cell")
    rule = [c for c in cand if float(c["mean_bps"]) > 0 and int(c["months_pos"]) >= 0.7 * int(c["months"]) and float(c["ci_lo"]) > 0
            and float(c["mean_wo_top_coin"]) > 0]
    L.append(f"\nCells passing the prereg rule (mean > 0, ≥ 70 % months +, day-CI > 0, w/o top coin > 0): {len(rule)} of {len(cand)}: "
             + ", ".join(c["cell"] for c in rule[:30]))
    # months of the top 3
    for c in cand[:3]:
        ms = months.get(c["cell"], [])
        L.append(f"\nMonths {c['cell']}: " + " · ".join(f"{m['month'][2:]} {m['n']} {f(m['pct_notional'], 2)} %" for m in ms))
    # bar-era pick
    L.append(f"\n### Bar era 2025 (minute proxy, PREV, taker 7 bps) → pick {sm['pick_cell']}\n")
    L.append("| bucket | entry | exit | n | mean net | WR | pay |")
    L.append("|---|---|---|---|---|---|---|")
    for b in sm["bars"]:
        L.append(f"| {b['bucket']} | {b['entry']} | {b['exit']} | {b['n']} | {f(b['mean_net_bps'])} | {b['wr'] * 100:.0f} % | {f(b['pay_bps'])} |" if b["n"] else
                 f"| {b['bucket']} | {b['entry']} | {b['exit']} | 0 | — | — | — |")
    pc = cells.get(sm["pick_cell"])
    if pc:
        L += table("Pick read once on the tick era", [(sm["pick_cell"], pc)], "cell")
    # path across the stamp
    pts = ["-30m", "-10s", "-2s", "-1s", "0", "+1s", "+2s", "+5s", "+10s", "+16s", "+300s"]
    L.append("\n### Receiver-side price path vs the last print ≤ T − 60 s (bps, mean; PREV bucket)\n")
    L.append("| bucket | anchor | n | " + " | ".join(pts) + " |")
    L.append("|---|---|---|" + "---|" * len(pts))
    for r in sm["path"]:
        L.append(f"| {r['bucket']} | {r['anchor']} | {r['n']} | " + " | ".join(f(r[k]) for k in pts) + " |")
    # I-03
    L.append("\n### I-03 legs (receiver side by PREV, no payment, mean bps · hit)\n")
    L.append("| bucket | n | pre T−30m→T−60s stamp | placebo −30 | placebo +30 | post T+16s→T+5m stamp | placebo −30 | placebo +30 |")
    L.append("|---|---|---|---|---|---|---|---|")
    for r in sm["i03"]:
        L.append(f"| {r['bucket']} | {r['n']} | {f(r['pre_stamp'])} · {r['pre_stamp_hit'] * 100:.0f} % | {f(r['pre_plc-30'])} | {f(r['pre_plc+30'])} | "
                 f"{f(r['post_stamp'])} · {r['post_stamp_hit'] * 100:.0f} % | {f(r['post_plc-30'])} | {f(r['post_plc+30'])} |")
    # scale
    L.append("\n### Scale: stamps / distinct coins / liquid-coin stamps a month (PREV bucket)\n")
    mons = list(sm["scale"]["ge50"].keys())
    L.append("| bucket | " + " | ".join(m[2:] for m in mons) + " |")
    L.append("|---|" + "---|" * len(mons))
    for b in ["30-50", "50-100", "100-200", "ge200", "ge50"]:
        L.append(f"| {b} | " + " | ".join(f"{v['stamps']} / {v['coins']} / {v['liquid']}" for v in sm["scale"][b].values()) + " |")
    # capacity
    cap = [r for r in csv.DictReader(open(capp)) if r.get("in_best")]
    if cap:
        def med(k):
            v = np.array([float(r[k]) for r in cap if r.get(k) not in ("", None)])
            return (np.percentile(v, 25), np.median(v), np.percentile(v, 75), len(v)) if len(v) else (np.nan,) * 3 + (0,)
        L.append(f"\n### Capacity (CHFT book at T − 2 s entry side / T + 16 s exit side), {len(cap)} sampled PREV ≥ 50 bps stamps: p25 · median · p75\n")
        L.append("| metric | entry side | exit side |")
        L.append("|---|---|---|")
        L.append(f"| spread bps | {' · '.join(f'{x:.1f}' for x in med('spread_bps')[:3])} | |")
        for k in ["depth_5", "depth_10", "depth_30"]:
            a, b = med("in_" + k), med("out_" + k)
            L.append(f"| $ within {k[6:]} bps | {' · '.join(f'{x:,.0f}' for x in a[:3])} | {' · '.join(f'{x:,.0f}' for x in b[:3])} |")
        for q in [1500, 10000, 50000, 250000]:
            a, b = med(f"in_slip_{q}"), med(f"out_slip_{q}")
            L.append(f"| slippage {q:,} $ bps (n filled) | {' · '.join(f'{x:.1f}' for x in a[:3])} ({a[3]}) | {' · '.join(f'{x:.1f}' for x in b[:3])} ({b[3]}) |")
    open(outp, "w").write("\n".join(L) + "\n")
    print("ok", len(L))


if __name__ == "__main__":
    main(*sys.argv[1:4])
