#!/usr/bin/env python3
"""TK-998: verdict logic + markdown tables from `grid.json` (output of grid.py).   python3 report.py kb/task/TK-998/data/grid.json  ->  stdout (tables for the finding)."""
from __future__ import annotations

import json
import sys

STOPS = ("2p5", "4p0", "10p0")
TAKES = ("1", "2")
XS = ("A", "B", "C")
TWIN = {"A": "TA", "B": "TB", "C": "TC"}
LINES = ("K0N", "K5N")
PERS = ("2025", "2026")
NAME = {"2p5": "2,5 %", "4p0": "4 %", "10p0": "10 %"}
TNAME = {"1": "base", "2": "far"}
XNAME = {"off": "off", "A": "300 s", "B": "600 s", "C": "300 s+50bp", "TA": "tw300", "TB": "tw600", "TC": "tw50bp"}


def load(p):
    return json.load(open(p))["cells"]


def pp(c, line, s, t, x, per):
    return c[f"{line}|{s}|{t}|{x}|{per}"]["pp"]


def deltas(c):
    """per cell (s, x, t): lists of 4 deltas (K0N 25, K0N 26, K5N 25, K5N 26) vs engine base / vs matched off / vs twin."""
    out = {}
    for s in STOPS:
        for t in TAKES:
            for x in XS + ("off",):
                vb, vo, vt = [], [], []
                for line in LINES:
                    for per in PERS:
                        v = pp(c, line, s, t, x, per)
                        vb.append(v - pp(c, line, "2p5", "1", "off", per))
                        vo.append(v - pp(c, line, s, t, "off", per))
                        if x in TWIN:
                            vt.append(v - pp(c, line, s, t, TWIN[x], per))
                out[(s, x, t)] = dict(base=vb, off=vo, twin=vt)
    return out


def neighbours(s, x, t):
    n = []
    for x2 in XS:
        if x2 != x:
            n.append((s, x2, t))
    i = STOPS.index(s)
    for j in (i - 1, i + 1):
        if 0 <= j < len(STOPS):
            n.append((STOPS[j], x, t))
    n.append((s, x, "2" if t == "1" else "1"))
    return n


def verdicts(c):
    d = deltas(c)
    rows = []
    for (s, x, t), v in d.items():
        if x == "off":
            continue
        w1 = all(z > 0 for z in v["base"])
        w2 = all(z > 0 for z in v["off"])
        nb = [k for k in neighbours(s, x, t) if all(z > 0 for z in d[k]["base"])]
        tw = all(z > 0 for z in v["twin"])
        rows.append(dict(cell=(s, x, t), base=v["base"], off=v["off"], twin=v["twin"], works=w1, plateau=len(nb), exit_adds=w2, beats_twin=tw))
    return rows


def f(v):
    return f"{v:+.2f}"


def main(p):
    c = load(p)
    rows = verdicts(c)
    print("## grid: Δ pp a month against the engine base (K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026) and against the matched off-cell")
    print("| stop | take | exit | vs base 4 periods | vs off 4 periods | twin Δ | works (4 of 4) | neighbours also | exit adds | beats twin |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for s in STOPS:
        for t in TAKES:
            for x in ("off",) + XS:
                v = next((r for r in rows if r["cell"] == (s, x, t)), None)
                if x == "off":
                    d = deltas(c)[(s, x, t)]["base"]
                    print(f"| {NAME[s]} | {TNAME[t]} | off | {' / '.join(f(z) for z in d)} | — | — | {'yes' if all(z > 0 for z in d) else '—'} | | | |")
                    continue
                print(f"| {NAME[s]} | {TNAME[t]} | {XNAME[x]} | {' / '.join(f(z) for z in v['base'])} | {' / '.join(f(z) for z in v['off'])} | {' / '.join(f(z) for z in v['twin'])} | {'yes' if v['works'] else '—'} | {v['plateau']} | {'yes' if v['exit_adds'] else '—'} | {'yes' if v['beats_twin'] else '—'} |")
    print()
    print("works n =", sum(r["works"] for r in rows), "of", len(rows), "| exit adds n =", sum(r["exit_adds"] for r in rows), "| works+plateau>=2 n =", sum(r["works"] and r["plateau"] >= 2 for r in rows),
          "| works+plateau>=2+exit adds =", [r["cell"] for r in rows if r["works"] and r["plateau"] >= 2 and r["exit_adds"]])
    print("exit adds cells:", [(r["cell"], [round(z, 2) for z in r["off"]]) for r in rows if r["exit_adds"]])
    print("best by mean Δ vs off (exit's own value):")
    for r in sorted(rows, key=lambda r: -sum(r["off"]))[:6]:
        print("  ", r["cell"], [round(z, 2) for z in r["off"]], "vs base", [round(z, 2) for z in r["base"]])




# ───────────────────────────── detail tables (second mode: `python3 report.py grid.json tables`) ─────────────────────────────

KEY = [("2p5", "1", "off"), ("2p5", "2", "off"), ("4p0", "2", "off"), ("4p0", "2", "A"), ("10p0", "1", "off"), ("10p0", "2", "off"), ("10p0", "2", "A"), ("10p0", "2", "B"), ("10p0", "2", "C"), ("10p0", "2", "TA")]


def line_row(z, base_pp):
    fo = z["fires_orig"]
    return (f"{z['pp']:+.2f} | {z['pp'] - base_pp:+.2f} | {z['stop'][0]} · {z['stop'][1]:+.1f} | {z['small'][0]} · {z['small'][1]:+.1f} | {z['win'][0]} · {z['win'][1]:+.1f} | {z['tail'][0]} · {z['tail'][1]:+.1f} | "
            f"{z['fires']} ({fo['stop']}/{fo['small']}/{fo['win']}) | {z['wr']:.1f} | {z['rr']:.2f} | {z['sharpe']:.2f} | {z['rehigh']} | {z['max_stops_row']} / {z['max_minus_row']} | {z['acct_pp']:+.2f} | {z['refill_pp']:+.2f}")


def tables(p):
    d = json.load(open(p))
    c = d["cells"]
    hdr = "| cell | pp a month | vs base | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | tail (< −2,5 %) n · Σ % | fires (on stop/small/win) | win rate % | R:R | Sharpe | перехай, days | stops / minuses in a row | pp with the account rule | pp with freed slots refilled |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
    for line in LINES:
        for per in PERS:
            print(f"\n### {line} + e · {per}\n{hdr}")
            bp = c[f"{line}|2p5|1|off|{per}"]["pp"]
            for s, t, x in KEY:
                z = c[f"{line}|{s}|{t}|{x}|{per}"]
                print(f"| stop {NAME[s]} · {TNAME[t]} take · {XNAME[x]} | " + line_row(z, bp) + " |")
    print("\n### account rule: pp a month with / without, every off-cell (K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026)")
    print("| stop | take | without | with the rule |\n|---|---|---|---|")
    for s in STOPS:
        for t in TAKES:
            a = [c[f"{l}|{s}|{t}|off|{p_}"] for l in LINES for p_ in PERS]
            print(f"| {NAME[s]} | {TNAME[t]} | {' / '.join(f(z['pp']) for z in a)} | {' / '.join(f(z['acct_pp']) for z in a)} |")
    print("\n### by month, Σ % of the deposit (stops · small · wins) — base, 10 % + far off, 10 % + far A")
    for line in LINES:
        for per in PERS:
            ms = sorted(c[f"{line}|2p5|1|off|{per}"]["months"])
            print(f"\n{line} {per}\n| month | base | 10 % + far take, no exit | 10 % + far take + 300 s exit |\n|---|---|---|---|")
            for mo in ms:
                cols = []
                for s, t, x in (("2p5", "1", "off"), ("10p0", "2", "off"), ("10p0", "2", "A")):
                    m = c[f"{line}|{s}|{t}|{x}|{per}"]["months"].get(mo)
                    cols.append(f"{m['sum']:+.2f} ({m['stop'][0]}·{m['stop'][1]:+.1f} / {m['small'][0]}·{m['small'][1]:+.1f} / {m['win'][0]}·{m['win'][1]:+.1f})" if m else "—")
                print(f"| {mo} | " + " | ".join(cols) + " |")
    print("\n### D1 — how often the wide stop is reached (trades whose adverse move from the entry reached x %; path of the 10 % cell)")
    print("| line · year | x | trades (of) | worst month (n) | per month | longest run in a row | max in any 30 days |\n|---|---|---|---|---|---|---|")
    for k, v in d["d1"].items():
        k = k.replace("|", " · ")
        for x in ("2.5", "4.0", "6.0", "10.0"):
            z = v[x]
            print(f"| {k} (uncovered {v['uncovered']}) | {x} % | {z['n']} of {z['of']} | {z['worst_month'][0] if z['worst_month'] else '—'} ({z['worst_month'][1] if z['worst_month'] else 0}) | {', '.join(f'{m[5:]}:{n}' for m, n in sorted(z['by_month'].items()))} | {z['max_row']} | {z['max_30d']} |")
    print("\n### D3 — slippage and rises")
    g = d["d3"]
    print("| stop level | engine stop fills n | engine fill beyond the stop price: median / worst 5 / worst (%) | tape: crossings n | +1 s / +5 s / +30 s after the first bar beyond the level: median (%) | worst of each (%) | worst + coin, date at +30 s |\n|---|---|---|---|---|---|---|")
    for s in ("2.5", "4.0", "10.0"):
        e, z = g["engine_fill"][s], g[s]
        if z["n"]:
            print(f"| {s} % | {e['n']} | {e['median']:.3f} / {e['worst5']} / {e['worst'][0]} {e['worst'][1]} {e['worst'][2]} | {z['n']} (beyond the tape: {e['beyond_tape']}) | {z['1']['median']:+.3f} / {z['5']['median']:+.3f} / {z['30']['median']:+.3f} | {z['1']['worst5'][0]} / {z['5']['worst5'][0]} / {z['30']['worst5'][0]} (max price in 30 s {z['mx30']['worst5'][0]}) | {z['30']['worst'][0]} {z['30']['worst'][1]} |")
        else:
            print(f"| {s} % | {e['n']} | {e['median']:.3f} / {e['worst5']} / {e['worst'][0]} {e['worst'][1]} {e['worst'][2]} | 0 (all {e['beyond_tape']} past the tape end) | — | — | — |")
    print("\nlargest rises over the stored tape (616 trades, 30 min before the signal … exit + 15 min):")
    print("1-s:", g["rise_1s_top5"])
    print("5-s:", g["rise_5s_top5"])


if __name__ == "__main__":
    tables(sys.argv[1]) if len(sys.argv) > 2 and sys.argv[2] == "tables" else main(sys.argv[1])
