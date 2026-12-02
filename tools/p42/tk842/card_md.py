#!/usr/bin/env python3
"""TK-842: card tables from the srv DB /data/p42-tk842/tk842.sqlite (numbers = DB). Runs on srv, prints markdown to stdout.

  python3 card_md.py > /data/p42-tk842/card_tables.md
"""
import sqlite3
import sys

import pandas as pd

DB = "/data/p42-tk842/tk842.sqlite"
c = sqlite3.connect(DB)
rd = lambda t: pd.read_sql(f"select * from {t}", c)  # noqa: E731
cells, outc, sg, hz, conc, kinds = rd("ps1137_cells"), rd("ps1137_outcome"), rd("ps1137_signs"), rd("ps1137_horizon"), rd("ps1137_conc"), rd("ps1137_kinds")
ct, cl, cp = rd("ps1137_causes_trades"), rd("ps1137_causes_lots"), rd("ps1137_causes_top")
for _df in (cells, conc, kinds):
    _df["one_position"] = _df.one_position.astype(bool)


def f2(x, d=2):
    if x is None or (isinstance(x, float) and x != x):
        return "—"
    return f"{x:,.{d}f}".replace(",", " ")


P1 = {}


def row(r, with_delta, beside=False):
    cols = [r["variant"], r["regime"], "1" if r["one_position"] else "3", r["period"], f2(r["sum_usd"]), f2(r["pct_margin"])]
    if with_delta:
        d = r["delta_usd"]
        cols += ["—" if d != d else f"{d:+.2f} [{r['d_lo']:+.2f}; {r['d_hi']:+.2f}]", "—" if r["p_le0"] != r["p_le0"] else f"{r['p_le0']:.2f}" + ("" if r["p_holm"] != r["p_holm"] else f" / {r['p_holm']:.2f}")]
    cols += [str(int(r["n_trades"])), f"{int(r['win_n'])} × {f2(r['win_avg'])}", f"{int(r['loss_n'])} × {f2(r['loss_avg'])}", f2(r["rr"]), f"{int(r['stops_n'])} / {f2(r['stops_usd'])}",
             f2(r["loss_per_stop"]), f"{f2(r['mdd_usd'])} / {f2(r['mdd_pct'])}", f"{int(r['rehigh_longest'])} / {f2(r['rehigh_mean'])} / {f2(r['rehigh_p90'], 1)} / {int(r['rehigh_tail'])}",
             f2(r["sharpe_day"]), f2(r["compound_pct"])]
    if beside:
        q = P1[(r["variant"], r["regime"], r["period"])]
        cols.append(f2(q["sum_usd"]) + ("" if not with_delta else f" ({q['delta_usd']:+.2f})"))
    return "| " + " | ".join(cols) + " |"


def table(df, with_delta, beside=False):
    h = ["Variant", "Mode", "p", "Period", "Σ $", "% margin"] + (["Δ $ [95 %]", "p / Holm"] if with_delta else []) + \
        ["trades", "plus: n × avg $", "minus: n × avg $", "R:R", "stops n / $", "loss per stop $", "drawdown $ / %", "re-high longest / mean / p90 / tail, d", "Sharpe", "compound %"] + (["`p=1`: Σ $ (Δ)"] if beside else [])
    out = ["| " + " | ".join(h) + " |", "|" + "---|" * len(h)]
    out += [row(r, with_delta, beside) for _, r in df.iterrows()]
    return "\n".join(out)


ordr = {"R0 (R2)": 0, "W1 rs=15": 1, "W2 e=0.2": 2, "W3 rnt=100": 3, "W4 rns=300": 4, "W5 lvs=300": 5}
cells["o"] = cells.variant.map(ordr)
cells["m"] = cells.regime.map({"ENb": 0, "ED": 1})
cells = cells.sort_values(["m", "one_position", "o", "period"])
for _, r in cells[cells.one_position].iterrows():
    P1[(r["variant"], r["regime"], r["period"])] = r
print("### R2 range (R0): ENb … ED, A and B, p=3 with p=1 beside\n")
print(table(cells[(cells.o == 0) & ~cells.one_position].sort_values(["m", "period"]), False, True))
print("\n### Variants against R0, p=3 (main; `p=1` beside)\n")
print(table(cells[(cells.o > 0) & ~cells.one_position], True, True))
print("\n### Variants against R0, p=1 (reference, п. 44)\n")
print(table(cells[(cells.o > 0) & cells.one_position], True))
print("\n### Outcome by PS-1137 (mechanical)\n")
o = outc.copy()
for col in o.columns:
    o[col] = o[col].map(lambda x: f"{x:.2f}" if isinstance(x, float) else str(x))
print("| " + " | ".join(o.columns) + " |\n|" + "---|" * len(o.columns))
for _, r in o.iterrows():
    print("| " + " | ".join(r.values) + " |")
print("\n### Sign of Δ $ by mode × p × period\n")
s = sg.copy()
print("| " + " | ".join(s.columns) + " |\n|" + "---|" * len(s.columns))
for _, r in s.iterrows():
    print("| " + " | ".join([r["variant"]] + [f"{r[k]:+.2f}" for k in s.columns[1:]]) + " |")
print("\n### Forward horizon (form of PS-1121; 328 days 01.01–24.11.2026, p=3)\n")
print("| Variant | Mode | Δ $/day | noise of daily Δ (block) $ | days for 80 % power (5 %) | days (Holm on two) | smallest visible Δ $/day, 60 d (5 % / Holm) | 120 d (5 % / Holm) |\n|---|---|---|---|---|---|---|---|")
for _, r in hz.iterrows():
    inf = lambda x: "∞" if x == float("inf") else f2(x, 0)  # noqa: E731
    print(f"| {r['variant']} | {r['regime']} | {r['delta_day']:+.2f} | {f2(r['noise_day_block'])} | {inf(r['n80_a05'])} | {inf(r['n80_holm2'])} | {f2(r['mde_60d_a05'])} / {f2(r['mde_60d_holm2'])} | {f2(r['mde_120d_a05'])} / {f2(r['mde_120d_holm2'])} |")
print("\n### Exits by kind (n / $), all modes\n")
k = kinds.pivot_table(index=["variant", "regime", "one_position", "period"], columns="kind", values=["n", "usd"], aggfunc="sum", fill_value=0)
kd = sorted({x[1] for x in k.columns})
print("| Variant | Mode | p | Period | " + " | ".join(kd) + " |\n|" + "---|" * (4 + len(kd)))
for (v, m, one, p), r in k.iterrows():
    print(f"| {v} | {m} | {1 if one else 3} | {p} | " + " | ".join(f"{int(r[('n', x)])} / {f2(r[('usd', x)])}" for x in kd) + " |")
print("\n### Concentration of Δ (one trade, one coin, one day)\n")
print("| Variant | Mode | p | Period | Δ $ | trades changed | best trade | Δ without it | Δ without best 3 | best coin | Δ without it | best day | Δ without it |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for _, r in conc.sort_values(["regime", "one_position", "variant", "period"]).iterrows():
    print(f"| {r['variant']} | {r['regime']} | {1 if r['one_position'] else 3} | {r['period']} | {r['delta']:+.2f} | {r['n_changed']} | {r['top_trade']} | {r['wo_top1']:+.2f} | {r['wo_top3']:+.2f} | {r['top_sym']} | {r['wo_sym']:+.2f} | {r['top_day']} | {r['wo_day']:+.2f} |")
for nm, df in (("Causes, trade level (ENb, p=3): exit kind R0 → variant", ct), ("Causes, lot level (ENb, p=3)", cl), ("Best and worst changed trades (ENb, p=3)", cp)):
    print(f"\n### {nm}\n")
    if len(df) == 0:
        print("(none)")
        continue
    print("| " + " | ".join(df.columns) + " |\n|" + "---|" * len(df.columns))
    for _, r in df.iterrows():
        print("| " + " | ".join(f2(x) if isinstance(x, float) else str(x) for x in r.values) + " |")
sys.stdout.flush()
