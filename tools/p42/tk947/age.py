#!/usr/bin/env python3
"""TK-947 part B (prereg PS-1223 B): coin age since listing (causal per entry) — buckets + the threshold grid (a) skip young, (b) skip young after a small loss
on the coin in the 7 d before, (c) young ×0,5 / old ×1,5 budget-neutral; K0 / K5N, 2025 / 2026, pick on one year → check the other.
  python3 age.py <new run root> <list dir> <out dir>      (srv, stdlib; cmp.py next to this file)
Listing day = first day of the coin's contiguous aggTrades run (gaps <= 30 d bridged) containing the entry day (data.binance.vision history 2019 →).
"""
import bisect, collections, csv, datetime as dt, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cmp as C

ROOT, LST, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
GRID = [60, 90, 120, 150, 180, 240, 300, 365]
BUCK = [(0, 60), (60, 90), (90, 180), (180, 365), (365, 10**6)]
YEARS = (("2025", "2025-01-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-04"))
DAYMS = 86_400_000


def D(s):
    return dt.date.fromisoformat(s)


days = collections.defaultdict(set)
for fn in ("agg-old.tsv", "agg.tsv"):
    for ln in open(f"{LST}/{fn}", encoding="utf-8"):
        s, d, _ = ln.rstrip("\n").split("\t")
        days[s].add(d)
RUNS = {}
for s, ds in days.items():
    ds = sorted(D(d) for d in ds)
    runs, a, b = [], ds[0], ds[0]
    for d in ds[1:]:
        if (d - b).days > 31:
            runs.append((a, b))
            a = d
        b = d
    runs.append((a, b))
    RUNS[s] = runs


def age(sym, day):
    d = D(day)
    st = [a for a, b in RUNS[sym] if a <= d]
    return (d - st[-1]).days


def stats(rows, y0, y1):
    """rows: list of (trade, weight)"""
    rs = sorted(rows, key=lambda t: t[0]["ext"])
    out = dict(n=len(rs))
    for c in ("stop", "small", "win"):
        x = [r["pnl"] * w for r, w in rs if r["cl"] == c]
        out[c] = (len(x), sum(x))
    cum = peak = dd = 0.0
    last, hi, gaps = C.ms(y0), 0, []
    for r, w in rs:
        cum += r["pnl"] * w
        if cum > peak + 1e-9:
            gaps.append(r["ext"] - last)
            peak, last, hi = cum, r["ext"], hi + 1
        dd = max(dd, peak - cum)
    gaps.append(C.ms(y1) + DAYMS - last)
    out.update(tot=cum, dd=dd, hi=hi, gap=max(gaps) / DAYMS)
    mon = collections.defaultdict(float)
    for r, w in rs:
        mon[r["day"][:7]] += r["pnl"] * w
    out["mon"] = mon
    return out


def fmt_line(s):
    return f"{s['stop'][0]} · {s['stop'][1]:+.0f} | {s['small'][0]} · {s['small'][1]:+.0f} | {s['win'][0]} · {s['win'][1]:+.0f} | {s['tot']:+.1f}"


o = ["# TK-947 coin age (PS-1223 B)\n\nAge = entry day − first day of the coin's contiguous tape run (gaps ≤ 30 d bridged), data.binance.vision history 2019 →. "
     "Money: net × 5 (500 $ margin, lev 5, p = 3), simple P&L. stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $.\n"]
trades_csv = open(f"{OUT}/trades-age.csv", "w", newline="")
tw = csv.writer(trades_csv)
tw.writerow(["base", "year", "day", "sym", "cls", "pnl", "age_d", "small_loss_7d"])
RES = {}
for name, cell in C.CELLS:
    allr, _ = C.load(cell, True, ROOT)
    allr.sort(key=lambda r: r["ent"])
    # shadow history: small losses of the coin (exit time) over all base trades
    sl = collections.defaultdict(list)
    for r in allr:
        if r["cl"] == "small":
            sl[r["sym"]].append(r["ext"])
    for v in sl.values():
        v.sort()
    for r in allr:
        r["age"] = age(r["sym"], r["day"])
        v = sl[r["sym"]]
        i = bisect.bisect_left(v, r["ent"])
        r["sl7"] = i > 0 and r["ent"] - v[i - 1] <= 7 * DAYMS
    for y, y0, y1 in YEARS:
        rows = [r for r in allr if r["day"][:4] == y]
        for r in rows:
            tw.writerow([name, y, r["day"], r["sym"], r["cl"], f"{r['pnl']:.4f}", r["age"], int(r["sl7"])])
        base = stats([(r, 1.0) for r in rows], y0, y1)
        RES[(name, y, "base", 0)] = base
        # buckets
        o.append(f"\n## {name} {y}: trades by coin age\n\n| age d | trades | stops n · $ | small losses n · $ | wins n · $ | Σ $ | stops % of trades |\n|---|---|---|---|---|---|---|\n")
        for a, b in BUCK:
            q = stats([(r, 1.0) for r in rows if a <= r["age"] < b], y0, y1)
            o.append(f"| {a}–{b if b < 10**6 else '∞'} | {q['n']} | {fmt_line(q)} | {100 * q['stop'][0] / max(q['n'], 1):.0f} % |\n")
        o.append(f"| all | {base['n']} | {fmt_line(base)} | {100 * base['stop'][0] / base['n']:.0f} % |\n")
        o.append(f"\nbase: dd {base['dd']:.0f} $, new highs {base['hi']}, longest gap {base['gap']:.0f} d\n")
        o.append(f"\n### {name} {y}: grid\n\n| var | A d | trades | stops n · $ (cut; exp.) | small n · $ (cut; exp.) | wins n · $ (cut; exp.) | Σ $ (Δ) | dd $ | new highs | gap d | months Δ + / − |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
        for var in "abc":
            for A in GRID:
                if var == "a":
                    sel = [(r, 1.0) for r in rows if r["age"] >= A]
                elif var == "b":
                    sel = [(r, 1.0) for r in rows if not (r["age"] < A and r["sl7"])]
                else:
                    ny = sum(1 for r in rows if r["age"] < A)
                    k = len(rows) / (0.5 * ny + 1.5 * (len(rows) - ny))
                    sel = [(r, k * (0.5 if r["age"] < A else 1.5)) for r in rows]
                q = stats(sel, y0, y1)
                RES[(name, y, var, A)] = q
                share = 1 - q["n"] / base["n"]
                cut = {c: base[c][0] - q[c][0] for c in ("stop", "small", "win")}
                mp = sum(1 for m in set(base["mon"]) | set(q["mon"]) if q["mon"].get(m, 0) - base["mon"].get(m, 0) > 0.005)
                mm = sum(1 for m in set(base["mon"]) | set(q["mon"]) if q["mon"].get(m, 0) - base["mon"].get(m, 0) < -0.005)
                if var == "c":
                    cs = f"{q['stop'][0]} · {q['stop'][1]:+.0f}", f"{q['small'][0]} · {q['small'][1]:+.0f}", f"{q['win'][0]} · {q['win'][1]:+.0f}"
                else:
                    cs = tuple(f"{q[c][0]} · {q[c][1]:+.0f} (−{cut[c]}; {share * base[c][0]:.1f})" for c in ("stop", "small", "win"))
                o.append(f"| {var} | {A} | {q['n']} | {cs[0]} | {cs[1]} | {cs[2]} | {q['tot']:+.1f} ({q['tot'] - base['tot']:+.1f}) | {q['dd']:.0f} | {q['hi']} | {q['gap']:.0f} | {mp} / {mm} |\n")
trades_csv.close()
# selection (PS-1223 B): plateau pick on year S, check on the other
o.append("\n## Pick on one year → check the other (PS-1223 B)\n\n| base | var | pick year | pick A | ΔΣ pick | check year | ΔΣ check | dd check / base | gap check / base | check |\n|---|---|---|---|---|---|---|---|---|---|\n")
VERD = collections.defaultdict(dict)
for name, _ in C.CELLS:
    for var in "abc":
        for S, T in (("2025", "2026"), ("2026", "2025")):
            bS, bT = RES[(name, S, "base", 0)], RES[(name, T, "base", 0)]
            d = {A: RES[(name, S, var, A)]["tot"] - bS["tot"] for A in GRID}
            ok = []
            for i, A in enumerate(GRID):
                nb = [GRID[j] for j in (i - 1, i + 1) if 0 <= j < len(GRID)]
                if d[A] > 0 and all(d[x] > 0 for x in nb):
                    ok.append(A)
            if not ok:
                o.append(f"| {name} | {var} | {S} | no plateau | {max(d.values()):+.1f} max | {T} | – | – | – | – |\n")
                VERD[(var, S)][name] = False
                continue
            A = max(ok, key=lambda x: d[x])
            q = RES[(name, T, var, A)]
            dT = q["tot"] - bT["tot"]
            p = dT > 0 and q["dd"] <= 1.2 * bT["dd"] and q["gap"] <= bT["gap"] + 7
            VERD[(var, S)][name] = p
            o.append(f"| {name} | {var} | {S} | {A} | {d[A]:+.1f} | {T} | {dT:+.1f} | {q['dd']:.0f} / {bT['dd']:.0f} | {q['gap']:.0f} / {bT['gap']:.0f} | {'PASS' if p else 'fail'} |\n")
o.append("\n| var | 2025 → 2026 | 2026 → 2025 | class |\n|---|---|---|---|\n")
for var in "abc":
    a1 = all(VERD[(var, "2025")].get(n, False) for n, _ in C.CELLS)
    a2 = all(VERD[(var, "2026")].get(n, False) for n, _ in C.CELLS)
    o.append(f"| {var} | {'K0 + K5N PASS' if a1 else 'no'} | {'K0 + K5N PASS' if a2 else 'no'} | {'holds' if a1 and a2 else 'candidate' if a1 or a2 else 'не подтверждено'} |\n")
# months per threshold for every row (data file)
with open(f"{OUT}/grid-months.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["base", "year", "var", "A", "month", "pnl_base", "pnl_var", "delta"])
    for (name, y, var, A), q in sorted(RES.items()):
        if var == "base":
            continue
        b = RES[(name, y, "base", 0)]
        for m in sorted(set(b["mon"]) | set(q["mon"])):
            w.writerow([name, y, var, A, m, f"{b['mon'].get(m, 0):.2f}", f"{q['mon'].get(m, 0):.2f}", f"{q['mon'].get(m, 0) - b['mon'].get(m, 0):.2f}"])
open(f"{OUT}/age.md", "w").write("".join(o))
print("".join(o))
