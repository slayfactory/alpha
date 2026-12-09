#!/usr/bin/env python3
"""TK-960 step 1: dissection of the 2025 stretches without a new high (K0, K5N) — what lost inside them, by month, coin age, coin, setup, market regime.
  python3 dissect.py <out md>      (srv; lib.py + cmp.py next to it)
Inside = trades whose exit falls in a stretch > 30 d without a new high; outside = the rest of the year. Expected counts = base rate of the year × n."""
import collections, sys
import numpy as np
import lib as L

OUT = sys.argv[1]
o = []
P = o.append
BASES = (("K0", "c0"), ("K5N", "c5n"))
R = {n: L.enrich(L.load_cell(None, c)) for n, c in BASES}


def day(t):
    return L.C.day_of(t)


def cls_tab(rows):
    c = {k: [0, 0.0] for k in ("stop", "small", "win")}
    for r in rows:
        c[r["cl"]][0] += 1
        c[r["cl"]][1] += r["pnl"]
    return c


def cell(c, k):
    return f"{c[k][0]} · {c[k][1]:+.0f}"


P("# TK-960 step 1 — 2025 stretches without a new high (K0, K5N)\n\n")
P("Money engine net × 5, p = 3. Stretch = from a new high to the next new high (or year end); inside = trades with exit in a stretch > 30 d.\n\n")
for n, _ in BASES:
    rows = R[n]
    P(f"## {n} — year key metrics\n\n| year | key metrics | costs | dd $ |\n|---|---|---|---|\n")
    for y in ("2025", "2026"):
        m = L.metrics(rows, y)
        P(f"| {y} | {L.line(m)} | {L.costs(m)} | {m['dd']:.0f} |\n")
    for y in ("2025", "2026"):
        m = L.metrics(rows, y)
        P(f"\n### {n} {y} — months\n\n| month | max d | WR | Sh | stops n · $ | small n · $ | wins n · $ | Σ | avg win | avg stop | avg small |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
        for k, q in m["mon"].items():
            P(f"| {k:02d} | {q['gap']:.0f} | {q['wr']:.0f} | {q['sh']:.1f} | {q['sn']} · {q['st']:+.0f} | {q['smn']} · {q['sm']:+.0f} | {q['wn']} · {q['w']:+.0f} | {q['tot']:+.0f} | "
              f"{(q['w'] / q['wn'] if q['wn'] else 0):+.1f} | {(q['st'] / q['sn'] if q['sn'] else 0):+.1f} | {(q['sm'] / q['smn'] if q['smn'] else 0):+.1f} |\n")
    for y in ("2025", "2026"):
        m = L.metrics(rows, y)
        P(f"\n### {n} {y} — stretches > 20 d without a new high\n\n| from | to | days | trades | stops n · $ | small n · $ | wins n · $ | Σ | top losing coins |\n|---|---|---|---|---|---|---|---|---|\n")
        for a, b in m["iv"]:
            if (b - a) / L.DAYMS <= 20:
                continue
            sub = [r for r in rows if r["y"] == y and a < r["ext"] <= b]
            c = cls_tab(sub)
            bycoin = collections.Counter()
            for r in sub:
                bycoin[r["sym"]] += r["pnl"]
            top = ", ".join(f"{s} {v:+.0f}" for s, v in sorted(bycoin.items(), key=lambda x: x[1])[:4])
            P(f"| {day(a)} | {day(min(b, L.C.ms(L.YEARS[y][1])))} | {(b - a) / L.DAYMS:.0f} | {len(sub)} | {cell(c, 'stop')} | {cell(c, 'small')} | {cell(c, 'win')} | "
              f"{sum(r['pnl'] for r in sub):+.0f} | {top} |\n")

# ---------- inside vs outside the long stretches, 2025, by attribute ----------
BUCK = {
    "coin age A1": (lambda r: "<30" if r["A1"] < 30 else "30–90" if r["A1"] < 90 else "90–365" if r["A1"] < 365 else "≥365"),
    "exit kind": (lambda r: r["kind"]),
    "takes filled": (lambda r: str(min(r["takes"], 2))),
    "hour UTC": (lambda r: "00–04" if r["hour"] < 4 else "04–12" if r["hour"] < 12 else "12–20" if r["hour"] < 20 else "20–24"),
    "BTC 30 d": (lambda r: "≤ −10 %" if r["btc30"] <= -0.10 else "−10…0 %" if r["btc30"] <= 0 else "0…+10 %" if r["btc30"] <= 0.10 else "> +10 %"),
    "alt median 30 d": (lambda r: "≤ −15 %" if r["med30"] <= -0.15 else "−15…0 %" if r["med30"] <= 0 else "0…+15 %" if r["med30"] <= 0.15 else "> +15 %"),
    "alts up 7 d share": (lambda r: "< 0,3" if r["br7"] < 0.3 else "0,3–0,5" if r["br7"] < 0.5 else "0,5–0,7" if r["br7"] < 0.7 else "≥ 0,7"),
    "listings 30 d": (lambda r: "< 10" if r["G3"] < 10 else "10–19" if r["G3"] < 20 else "20–29" if r["G3"] < 30 else "≥ 30"),
    "coin 7 d": (lambda r: "nan" if r["c7"] != r["c7"] else "≤ −20 %" if r["c7"] <= -0.2 else "−20…0 %" if r["c7"] <= 0 else "0…+30 %" if r["c7"] <= 0.3 else "> +30 %"),
}
for n, _ in BASES:
    rows = R[n]
    for y in ("2025",):
        m = L.metrics(rows, y)
        longs = [(a, b) for a, b in m["iv"] if (b - a) / L.DAYMS > 30]
        ins = [any(a < r["ext"] <= b for a, b in longs) for r in rows]
        yr = [i for i, r in enumerate(rows) if r["y"] == y]
        base_st = np.mean([rows[i]["cl"] == "stop" for i in yr])
        base_sm = np.mean([rows[i]["cl"] == "small" for i in yr])
        P(f"\n## {n} {y} — inside the stretches > 30 d ({', '.join(day(a) + '→' + day(min(b, L.C.ms(L.YEARS[y][1]))) for a, b in longs)}) vs outside vs 2026\n\n")
        P(f"Year base rates: stop {100 * base_st:.1f} %, small {100 * base_sm:.1f} %.\n\n")
        for bname, f in BUCK.items():
            P(f"\n### by {bname}\n\n| bucket | inside: n · stops (exp.) · small (exp.) · wins · Σ | outside: n · stops (exp.) · small (exp.) · wins · Σ | 2026: n · stops · small · wins · Σ |\n|---|---|---|---|\n")
            keys = sorted({f(rows[i]) for i in range(len(rows))})
            for k in keys:
                cells = []
                for sel in ("in", "out", "26"):
                    if sel == "26":
                        sub = [r for r in rows if r["y"] == "2026" and f(r) == k]
                    else:
                        sub = [rows[i] for i in yr if f(rows[i]) == k and (ins[i] == (sel == "in"))]
                    c = cls_tab(sub)
                    if sel == "26":
                        cells.append(f"{len(sub)} · {cell(c, 'stop')} · {cell(c, 'small')} · {cell(c, 'win')} · {sum(r['pnl'] for r in sub):+.0f}")
                    else:
                        cells.append(f"{len(sub)} · {cell(c, 'stop')} ({len(sub) * base_st:.1f}) · {cell(c, 'small')} ({len(sub) * base_sm:.1f}) · {cell(c, 'win')} · {sum(r['pnl'] for r in sub):+.0f}")
                P(f"| {k} | " + " | ".join(cells) + " |\n")
        # coins inside
        P("\n### coins inside the long stretches (by Σ, worst 12)\n\n| coin | n | stops n · $ | small n · $ | wins n · $ | Σ | age at first trade |\n|---|---|---|---|---|---|---|\n")
        by = collections.defaultdict(list)
        for i in yr:
            if ins[i]:
                by[rows[i]["sym"]].append(rows[i])
        for s, sub in sorted(by.items(), key=lambda x: sum(r["pnl"] for r in x[1]))[:12]:
            c = cls_tab(sub)
            P(f"| {s} | {len(sub)} | {cell(c, 'stop')} | {cell(c, 'small')} | {cell(c, 'win')} | {sum(r['pnl'] for r in sub):+.0f} | {min(r['A1'] for r in sub)} |\n")
        # what Σ inside rests on
        sub = sorted((rows[i] for i in yr if ins[i]), key=lambda r: r["pnl"])
        P(f"\nInside: {len(sub)} trades, Σ {sum(r['pnl'] for r in sub):+.0f}; worst 10 trades: " + ", ".join(f"{r['day']} {r['sym']} {r['pnl']:+.0f}" for r in sub[:10]) + "\n")

open(OUT, "w").write("".join(o))
print("written", OUT)
