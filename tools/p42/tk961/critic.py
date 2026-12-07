#!/usr/bin/env python3
"""TK-961 critic of TK-960 (e 0,25). srv only; lib.py / cmp.py = copies of tools/p42/tk960.
  python3 critic.py <out md>
Sections: (1) recount + e grid both bases both years (key metrics, owner 08.12); (2) max-d fragility (shortfall of the longest stretch);
(3) months 2025 / 2026 base vs e 0,25 (stops n·$, small n·$, Σ, gap); (4) forward from 25.11 (bot tree); (5) the «stall» set = removed by e 0,25;
(6) night: K0 vs K0N 2026 stretch."""
import collections, sys
import lib as L

OUT = sys.argv[1]
B1, B2, B3, N1 = "/data/tk960/b1", "/data/tk960/b2", "/data/tk960/b3", "/data/tk961/b1"
SPEC = [("K0 e 0,30 (base)", B1, "c0"), ("K0 e 0,20", B1, "e20"), ("K0 e 0,22", N1, "k0_e22"), ("K0 e 0,23", N1, "k0_e23"),
        ("K0 e 0,25", B1, "e25"), ("K0 e 0,27", N1, "k0_e27"), ("K0 e 0,28", N1, "k0_e28"), ("K0 e 0,35", B1, "e35"), ("K0 e 0,40", B1, "e40"),
        ("K0N (night)", B1, "cn"), ("K0N e 0,25", B2, "x_e25_cn"), ("K0 e 0,25 s 3,0", B3, "x_e25_s30"),
        ("K5N e 0,30 (base)", B1, "c5n"), ("K5N e 0,20", B3, "k5n_e20"), ("K5N e 0,22", N1, "k5n_e22"), ("K5N e 0,23", N1, "k5n_e23"),
        ("K5N e 0,25", B3, "k5n_e25"), ("K5N e 0,27", N1, "k5n_e27"), ("K5N e 0,28", N1, "k5n_e28"), ("K5N e 0,25 s 3,0", B3, "k5n_e25_s30")]
D = {}
for lab, root, cell in SPEC:
    try:
        D[lab] = L.load_cell(root, cell)
    except Exception as ex:  # a cell not run yet
        print("skip", lab, ex)
o = ["# TK-961 critic of TK-960 — e 0,25 under attack\n\nMoney: engine net × 5, p = 3, simple P&L; stop = engine stop exit; small = non-stop ≤ 0 $. "
     "max d = longest days without a new high (year to 31.12 / 04.12).\n"]

HDR = "| variant | n | max d | shortfall $ | 2nd d | Sharpe | WR % | st× | −× | minuses | stops n · $ | small n · $ | R:R | Σ $ |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"


def stretch(rows, y):
    """longest stretch (days), its start date, the $ shortfall of the best point inside it vs the peak, 2nd-longest days."""
    tr = sorted((r["ext"], r["pnl"]) for r in rows if r["y"] == y)
    lo, hi = L.YEARS[y]
    end = L.C.ms(hi) + L.DAYMS
    cum = peak = 0.0
    last = L.C.ms(lo)
    st = []  # (days, start, best_inside - peak)
    best = -1e18
    for t, p in tr:
        cum += p
        if cum > peak + 1e-9:
            st.append(((t - last) / L.DAYMS, last, best - peak))
            peak, last, best = cum, t, -1e18
        else:
            best = max(best, cum)
    st.append(((end - last) / L.DAYMS, last, best - peak))
    st.sort(reverse=True)
    import datetime as dt
    d0 = dt.datetime.utcfromtimestamp(st[0][1] / 1000).date().isoformat()
    return st[0][0], d0, -st[0][2] if st[0][2] > -1e17 else float("nan"), (st[1][0] if len(st) > 1 else 0)


for y in ("2025", "2026"):
    o.append(f"\n## {y} — e grid, both bases\n\n" + HDR)
    for lab in D:
        m = L.metrics(D[lab], y)
        g, d0, sf, g2 = stretch(D[lab], y)
        o.append(f"| {lab} | {m['n']} | {g:.0f} (from {d0}) | {sf:.0f} | {g2:.0f} | {m['sh']:.2f} | {m['wr']:.0f} | {m['ss']} | {m['ms']} | {m['mn']} | "
                 f"{m['sn']} · {m['st']:+.0f} | {m['smn']} · {m['sm']:+.0f} | {m['rr']:.2f} | {m['tot']:+.0f} |\n")

# months
for base, var in (("K0 e 0,30 (base)", "K0 e 0,25"), ("K5N e 0,30 (base)", "K5N e 0,25")):
    for y in ("2025", "2026"):
        mb, mv = L.metrics(D[base], y)["mon"], L.metrics(D[var], y)["mon"]
        o.append(f"\n### Months {y}: {base} → {var}\n\n| month | gap d | Sharpe | WR % | stops n · $ | small n · $ | −× | Σ $ |\n|---|---|---|---|---|---|---|---|\n")
        for k in mb:
            a, b = mb[k], mv[k]
            o.append(f"| {k:02d} | {a['gap']:.0f} → {b['gap']:.0f} | {a['sh']:.2f} → {b['sh']:.2f} | {a['wr']:.0f} → {b['wr']:.0f} | {a['sn']}·{a['st']:+.0f} → {b['sn']}·{b['st']:+.0f} | "
                     f"{a['smn']}·{a['sm']:+.0f} → {b['smn']}·{b['sm']:+.0f} | {a['ms']} → {b['ms']} | {a['tot']:+.0f} → {b['tot']:+.0f} |\n")

# without November 2025, with each month of 2025 dropped in turn (K0 / K5N, base vs e 0,25): Sharpe and max d
o.append("\n## 2025 drop-one-month (base → e 0,25): Sharpe · max d\n\n| dropped | K0 | K5N |\n|---|---|---|\n")
for m in range(0, 13):
    cells = []
    for base, var in (("K0 e 0,30 (base)", "K0 e 0,25"), ("K5N e 0,30 (base)", "K5N e 0,25")):
        def mk(rows):
            return [r for r in rows if not (r["y"] == "2025" and int(r["day"][5:7]) == m)]
        a, b = L.metrics(mk(D[base]), "2025"), L.metrics(mk(D[var]), "2025")
        cells.append(f"{a['sh']:.2f} → {b['sh']:.2f} · {a['gap']:.0f} → {b['gap']:.0f}")
    o.append(f"| {'none' if m == 0 else f'{m:02d}'} | {cells[0]} | {cells[1]} |\n")

# forward from 25.11.2026 (bot tree), all trades to the last bot day
o.append("\n## Forward 25.11.2026 → last bot data (fwd window, descriptive)\n\n| variant | n | stops n · $ | small n · $ | wins n · $ | Σ $ | last day |\n|---|---|---|---|---|---|---|\n")
for lab, root, cell in SPEC:
    if lab not in D:
        continue
    rs = L.C.ld(f"{root}/run/fwd/{cell}", "fwd", "2026-11-05", "2026-11-25", "2026-12-31")
    c = {x: [0, 0.0] for x in ("stop", "small", "win")}
    for r in rs:
        c[r["cl"]][0] += 1
        c[r["cl"]][1] += r["pnl"]
    o.append(f"| {lab} | {len(rs)} | {c['stop'][0]} · {c['stop'][1]:+.0f} | {c['small'][0]} · {c['small'][1]:+.0f} | {c['win'][0]} · {c['win'][1]:+.0f} | "
             f"{sum(r['pnl'] for r in rs):+.0f} | {max([r['day'] for r in rs] or ['-'])} |\n")


# stall set = K0 trades removed by e 0,25 (level-paired), by-construction check
def keyed(rows, y):
    out, seen = {}, collections.Counter()
    for r in rows:
        if r["y"] != y:
            continue
        k0 = (r["w"], r["sym"], r["level"])
        out[k0 + (seen[k0],)] = r
        seen[k0] += 1
    return out


o.append("\n## Removed by e 0,25 (= «stall 25–30 bps» set) vs kept, K0\n\n| year | part | n | stops | stop % | small n · $ | wins n · $ |\n|---|---|---|---|---|---|---|\n")
for y in ("2025", "2026"):
    b, v = keyed(D["K0 e 0,30 (base)"], y), keyed(D["K0 e 0,25"], y)
    for part, rs in (("removed", [b[k] for k in b if k not in v]), ("kept", [b[k] for k in b if k in v]), ("all", list(b.values()))):
        c = collections.Counter(r["cl"] for r in rs)
        s = collections.defaultdict(float)
        for r in rs:
            s[r["cl"]] += r["pnl"]
        o.append(f"| {y} | {part} | {len(rs)} | {c['stop']} | {100 * c['stop'] / max(1, len(rs)):.1f} | {c['small']} · {s['small']:+.0f} | {c['win']} · {s['win']:+.0f} |\n")
    # flat stretch 2025 of K0: stop rate with / without the removed set
    if y == "2025":
        lo, hi = "2025-05-10", "2025-12-31"
        fl = [k for k in b if lo <= b[k]["day"] <= hi]
        fr = [k for k in fl if k not in v]
        ns = sum(b[k]["cl"] == "stop" for k in fl)
        nr = sum(b[k]["cl"] == "stop" for k in fr)
        o.append(f"\nK0 2025 flat 10.05–31.12: {len(fl)} trades, {ns} stops ({100 * ns / len(fl):.1f} %); removed set {len(fr)} trades, {nr} stops; "
                 f"without it {len(fl) - len(fr)} trades, {ns - nr} stops ({100 * (ns - nr) / (len(fl) - len(fr)):.1f} %).\n")
    else:
        ns = sum(r["cl"] == "stop" for r in b.values())
        rr = [k for k in b if k not in v]
        nr = sum(b[k]["cl"] == "stop" for k in rr)
        o.append(f"\nK0 2026 whole year: {len(b)} trades, {ns} stops ({100 * ns / len(b):.1f} %); without removed set {len(b) - len(rr)} trades, "
                 f"{ns - nr} stops ({100 * (ns - nr) / (len(b) - len(rr)):.1f} %).\n")

# night 2026: K0 vs K0N longest stretch, removed night trades inside it
o.append("\n## Night skip 2026: K0 vs K0N\n\n")
for lab in ("K0 e 0,30 (base)", "K0N (night)", "K0 e 0,25", "K0N e 0,25", "K5N e 0,30 (base)"):
    g, d0, sf, g2 = stretch(D[lab], "2026")
    o.append(f"- {lab}: max d {g:.0f} from {d0}, shortfall {sf:.0f} $, 2nd {g2:.0f} d\n")
b, v = keyed(D["K0 e 0,30 (base)"], "2026"), keyed(D["K0N (night)"], "2026")
rem = sorted((b[k] for k in b if k not in v), key=lambda r: r["ext"])
mo = collections.defaultdict(lambda: [0, 0, 0, 0.0])
for r in rem:
    x = mo[r["day"][:7]]
    x[0] += 1
    x[1] += r["cl"] == "stop"
    x[2] += r["cl"] == "small"
    x[3] += r["pnl"]
o.append("\nRemoved night trades 2026 per month (n · stops · small · Σ $): " + "; ".join(f"{k[5:]} {x[0]}·{x[1]}·{x[2]}·{x[3]:+.0f}" for k, x in sorted(mo.items())) + "\n")
open(OUT, "w").write("".join(o))
print("written", OUT)
