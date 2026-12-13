#!/usr/bin/env python3
"""TK-1036 owner addition 13.12.2026 («меня слабо интересуют метрики авг / меня интересуют устойчивость стратегии и помесячные метрики»): the monthly table and the robustness block
for the base L1, A8 (rf 0.5), A10 (rf 0.3), A11 (rf 0.4), and the neighbourhood A2 (0.2) / A9 (1.0). All measured on the seen data, 16 months (2025-08 .. 2026-11-13), % of the deposit, position = deposit, no leverage.
Conventions: P&L, n, WR, stops, small minuses, Δ per ENTRY month (the reader's setup key; a setup in one cell only counts 0 in the other); max DD inside the month = on that month's trades ordered by exit time (peak from 0);
equity / перехай / max DD / recovery on the continuous daily series by EXIT day 2025-08-01 .. 2026-11-13; перехай = max days without a new equity high (as `report.metrics`); the quarters Q3-25 and Q4-26 are partial (Aug-Sep, Oct-Nov 13).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python robust36.py <root1,root2> > monthly-robust.md
"""
import datetime as dt
import os
import sys

import numpy as np

import lib as L

ROOTS = sys.argv[1].split(",")
CELLS = os.environ["ROB_CELLS"].split(",") if os.environ.get("ROB_CELLS") else ["x_e25_cn", "a8_l1", "a10_l1", "a11_l1"]     # TK-1042: env override, defaults = stage 1
L2C = "cn_s6p0_m2"


def base_of(c):
    """the control of the cell's line (L2 cells and the L2 control against `cn_s6p0_m2`, all others against `x_e25_cn`)."""
    return L2C if c == L2C or c.endswith("_l2") else "x_e25_cn"


NEIGH = [("base", "x_e25_cn"), ("rf 0.2 rk 0 (A2)", "a2_l1"), ("rf 0.3 (A10)", "a10_l1"), ("rf 0.4 (A11)", "a11_l1"), ("rf 0.5 (A8)", "a8_l1"), ("rf 1.0 (A9)", "a9_l1")]
M = 16.0
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 11, 13)
NDAY = (D1 - D0).days + 1
NEIGH = [tuple(x.split("=", 1)) for x in os.environ["ROB_NEIGH"].split(";")] if os.environ.get("ROB_NEIGH") else NEIGH
QUARTERS = [("Q3-25 (Aug-Sep)", "2025-08", "2025-09"), ("Q4-25", "2025-10", "2025-12"), ("Q1-26", "2026-01", "2026-03"), ("Q2-26", "2026-04", "2026-06"), ("Q3-26", "2026-07", "2026-09"), ("Q4-26 (Oct-Nov 13)", "2026-10", "2026-11")]


def get(c):
    for r in ROOTS:
        if os.path.isdir(f"{r}/m02/{c}"):
            rr = L.rows(r, c)
            assert rr and max(x["day"] for x in rr) <= "2026-11-13", c        # TK-1042: no unseen entry is ever read
            return rr
    raise SystemExit(f"no cell {c}")


def day_idx(ms):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date() - D0).days


def daily(rr):
    a = np.zeros(NDAY)
    for r in rr:
        i = day_idx(r["ext"])
        if 0 <= i < NDAY:
            a[i] += r["pnl"] / 25.0
    return a


def rehigh_and_dd(d):
    eq = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    gap = max(gap, NDAY - 1 - last)
    peak, pk_i, dd, dd_pk, dd_tr = 0.0, -1, 0.0, -1, -1
    for i, v in enumerate(eq):
        if v > peak + 1e-12:
            peak, pk_i = v, i
        if peak - v > dd + 1e-12:
            dd, dd_pk, dd_tr = peak - v, pk_i, i
    rec = None
    pv = eq[dd_pk] if dd_pk >= 0 else 0.0
    for j in range(dd_tr + 1, NDAY):
        if eq[j] >= pv - 1e-12:
            rec = j - dd_tr
            break
    return gap, dd, dd_tr - dd_pk, rec, (NDAY - 1 - dd_tr)


def monthly(rr, months):
    out = {}
    for m in months:
        x = sorted((r for r in rr if r["mo"] == m), key=lambda r: r["ext"])
        cum = peak = dd = 0.0
        for r in x:
            cum += r["pnl"] / 25.0
            peak = max(peak, cum)
            dd = max(dd, peak - cum)
        out[m] = dict(pnl=sum(r["pnl"] for r in x) / 25.0, n=len(x), wr=100.0 * sum(1 for r in x if r["pnl"] > 0) / len(x) if x else float("nan"),
                      stops=sum(1 for r in x if r["kind"] == "stop"), minus=sum(1 for r in x if r["kind"] != "stop" and r["pnl"] <= 0), dd=dd)
    return out


def paired_month(c, b, months):
    cs, bs = {L.skey(r): r for r in c}, {L.skey(r): r for r in b}
    d = {m: 0.0 for m in months}
    for k in set(cs) | set(bs):
        r0 = bs.get(k) or cs.get(k)
        d[r0["mo"]] += ((cs[k]["pnl"] if k in cs else 0.0) - (bs[k]["pnl"] if k in bs else 0.0)) / 25.0
    return d


rows = {c: get(c) for c in set(CELLS + [x[1] for x in NEIGH] + [base_of(c) for c in CELLS] + ["x_e25_cn"])}
months = sorted({r["mo"] for r in rows["x_e25_cn"]})
assert len(months) == 16, months
mon = {c: monthly(rows[c], months) for c in rows}
dm = {c: paired_month(rows[c], rows[base_of(c)], months) for c in rows}


def block(c):
    v = [mon[c][m]["pnl"] for m in months]
    r3 = [sum(v[i:i + 3]) for i in range(len(v) - 2)]
    i3 = int(np.argmin(r3))
    gap, dd, dd_len, rec, since = rehigh_and_dd(daily(rows[c]))
    srt = sorted(rows[c], key=lambda r: -r["pnl"])
    coin = {}
    for r in rows[c]:
        coin[r["sym"]] = coin.get(r["sym"], 0.0) + r["pnl"]
    top5c = sorted(coin, key=lambda s: -coin[s])[:5]
    tot = sum(r["pnl"] for r in rows[c])
    beat = sum(1 for m in months if mon[c][m]["pnl"] > mon[base_of(c)][m]["pnl"]) if c != base_of(c) else None
    sd = float(np.std(v, ddof=1))
    return dict(v=v, tot=tot / 25.0 / M, nonneg=sum(1 for x in v if x >= 0), beat=beat, worst=min(v), worst_m=months[v.index(min(v))], w3=r3[i3], w3_m=f"{months[i3]}..{months[i3 + 2]}",
                gap=gap, dd=dd, dd_len=dd_len, rec=rec, since=since, mean=float(np.mean(v)), sd=sd, sh=float(np.mean(v) / sd * np.sqrt(12)) if sd > 0 else float("nan"),
                no5=(tot - sum(r["pnl"] for r in srt[:5])) / 25.0 / M, no10=(tot - sum(r["pnl"] for r in srt[:10])) / 25.0 / M,
                no5c=(tot - sum(coin[s] for s in top5c)) / 25.0 / M, top5c=top5c, n=len(rows[c]))


B = {c: block(c) for c in rows}
print("# TK-1036 monthly table and robustness block (measured; seen data 2025-08-01 .. 2026-11-13; % of the deposit, position = deposit, no leverage; $ = pp × 5 on $500)\n")
for c in CELLS:
    lab = {"x_e25_cn": "base L1 (`x_e25_cn`)", "a8_l1": "A8 L1 (`rf 0.5 rk 0`)", "a10_l1": "A10 L1 (`rf 0.3 rk 0`)", "a11_l1": "A11 L1 (`rf 0.4 rk 0`)"}.get(c, f"`{c}` (control `{base_of(c)}`)")
    print(f"## {lab}: by month (entry month; max DD inside the month on that month's trades by exit time)\n")
    print("| month | P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |\n|---|---|---|---|---|---|---|---|")
    for m in months:
        x = mon[c][m]
        print(f"| {m} | {x['pnl']:+.1f} | {'—' if c == base_of(c) else format(dm[c][m], '+.2f')} | {x['wr']:.0f} | {x['n']} | {x['stops']} | {x['minus']} | {x['dd']:.1f} |")
    print()
print("## Robustness block (measured; pp = % of the deposit a month over 16 months)\n")
print("| measure | " + " | ".join(c for c in CELLS) + " |\n|---|" + "---|" * len(CELLS))
rowsdef = [("pp a month, 16 months", lambda b: f"{b['tot']:+.2f}"), ("months ≥ 0 (of 16)", lambda b: str(b["nonneg"])),
           ("months beating the base (of 16)", lambda b: "—" if b["beat"] is None else str(b["beat"])), ("worst month", lambda b: f"{b['worst']:+.1f} ({b['worst_m']})"),
           ("worst 3-month window", lambda b: f"{b['w3']:+.1f} ({b['w3_m']})"), ("перехай, days (max without a new equity high, whole period)", lambda b: str(b["gap"])),
           ("max DD % (daily, exit day)", lambda b: f"{b['dd']:.1f}"), ("DD length peak → trough, days", lambda b: str(b["dd_len"])),
           ("recovery after the max DD, days (trough → the old peak)", lambda b: str(b["rec"]) if b["rec"] is not None else f"not recovered (trough {b['since']} days before the end)"),
           ("monthly mean / std, pp", lambda b: f"{b['mean']:+.2f} / {b['sd']:.2f}"), ("monthly Sharpe (mean / std × √12)", lambda b: f"{b['sh']:.2f}"),
           ("without the top 5 trades, pp a month", lambda b: f"{b['no5']:+.2f}"), ("without the top 10 trades", lambda b: f"{b['no10']:+.2f}"),
           ("without the top 5 coins", lambda b: f"{b['no5c']:+.2f}"), ("the top 5 coins", lambda b: ", ".join(b["top5c"]))]
for nm, f in rowsdef:
    print(f"| {nm} | " + " | ".join(f(B[c]) for c in CELLS) + " |")
print("\n## Parameter neighbourhood on L1 (return depth rf, rk 0, rs 0; base = rf 0.2 rk 1): plateau or spike\n")
print("| cell | pp a month | Δ vs base | months ≥ 0 | months beating base | worst month | worst 3-month window | перехай days | max DD % | without top 5 trades | without top 10 | without top 5 coins | monthly Sharpe |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for lab, c in NEIGH:
    b = B[c]
    print(f"| {lab} | {b['tot']:+.2f} | {b['tot'] - B[base_of(c)]['tot']:+.2f} | {b['nonneg']} | {'—' if b['beat'] is None else b['beat']} | {b['worst']:+.1f} | {b['w3']:+.1f} | {b['gap']} | {b['dd']:.1f} | {b['no5']:+.2f} | {b['no10']:+.2f} | {b['no5c']:+.2f} | {b['sh']:.2f} |")
print("\n## Each quarter separately (sum of the monthly P&L, % of the deposit; Δ vs base; n; stops)\n")
print("| quarter | " + " | ".join(f"{c} P&L / Δ / n / stops" for c in CELLS) + " |\n|---|" + "---|" * len(CELLS))
for q, a, z in QUARTERS:
    ms = [m for m in months if a <= m <= z]
    cells = []
    for c in CELLS:
        p = sum(mon[c][m]["pnl"] for m in ms)
        d = sum(dm[c][m] for m in ms)
        cells.append(f"{p:+.1f} / {'—' if c == base_of(c) else format(d, '+.1f')} / {sum(mon[c][m]['n'] for m in ms)} / {sum(mon[c][m]['stops'] for m in ms)}")
    print(f"| {q} ({len(ms)} mo) | " + " | ".join(cells) + " |")

if "a8_l1" in rows and "x_e25_cn" in rows and "a8_l1" in CELLS:
  print("\n## Compact table for the card: A8 L1 against the base L1, by month\n")
  print("| month | base P&L % | A8 P&L % | Δ vs base | A8 WR % | A8 n | A8 stops n | A8 small minuses n | A8 max DD in month % |\n|---|---|---|---|---|---|---|---|---|")
  for m in months:
      a, b = mon["a8_l1"][m], mon["x_e25_cn"][m]
      print(f"| {m} | {b['pnl']:+.1f} | {a['pnl']:+.1f} | {dm['a8_l1'][m]:+.2f} | {a['wr']:.0f} | {a['n']} | {a['stops']} | {a['minus']} | {a['dd']:.1f} |")

if os.environ.get("ROB_COMPACT"):                    # TK-1042: months x cells, P&L % / Δ vs the control of the line (the card's headline table)
    cc = [c for c in CELLS]
    print("\n## Compact monthly table: P&L % / Δ vs the control of the line (entry month)\n")
    print("| month | " + " | ".join(cc) + " |\n|---|" + "---|" * len(cc))
    for m in months:
        print(f"| {m} | " + " | ".join(f"{mon[c][m]['pnl']:+.1f}" + ("" if c == base_of(c) else f" / {dm[c][m]:+.2f}") for c in cc) + " |")
