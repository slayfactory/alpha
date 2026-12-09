#!/usr/bin/env python3
"""TK-964 amendment 2 (PS-1249, post hoc): young levels (setup age < T min) at reduced size instead of a skip — trade P&L × factor, list-based.
Lines K0, K5N (TK-960 reference lists) and K0 + e 0,25, K5N + e 0,25 (TK-960 b1 e25 / b3 k5n_e25); factors 0,33 / 0,5 / 0,67 × T 120 / 180 / 240 / 300; both years.
  python3 size.py <trades.csv> <out md>     (srv; rules.py next to it, ../tk960/lib.py)"""
import collections, csv, os, sys
sys.path.insert(0, os.environ.get("TK960", "/data/tk960/code"))
_a = sys.argv
sys.argv = _a[:1] + [_a[1], "/data/tk964/out/diff.json", "/dev/null"]
os.environ.pop("TK964_PLATEAU", None)
import importlib.util
spec = importlib.util.spec_from_file_location("rules", os.path.join(os.path.dirname(os.path.abspath(__file__)), "rules.py"))
RU = importlib.util.module_from_spec(spec)
spec.loader.exec_module(RU)
L, np = RU.L, RU.np
OUT = _a[2]
rng = np.random.default_rng(9641)


def setup_age(root, cell):
    out = {}
    for w, t0, lo, hi in L.C.W25 + L.C.W26:
        b = L.C.ms(t0)
        for r in csv.DictReader(open(f"{root}/run/{w}/{cell}/short-setup.csv")):
            if r["role"] == "age":
                kv = dict(p.split("=", 1) for p in r["reason"].split(";") if "=" in p)
                out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = float(kv["setup_age_min"])
    return out


LINES = []
for nm, root, cell in (("K0", "/data/tk960/b1", "c0"), ("K5N", "/data/tk960/b3", "c5n"), ("K0 + e 0,25", "/data/tk960/b1", "e25"), ("K5N + e 0,25", "/data/tk960/b3", "k5n_e25")):
    rows = L.load_cell(root, cell)
    sa = setup_age(root, cell)
    for r in rows:
        r["sa"] = sa[(r["w"], r["sym"], r["level"], r["sig"])]
    LINES.append((nm, rows))


def scaled(rows, f, T):
    out = []
    for r in rows:
        x = dict(r)
        if r["sa"] < T:
            x["pnl"] = r["pnl"] * f
        out.append(x)
    return out


def daily(rows, y):
    lo, hi = L.YEARS[y]
    y0 = L.C.ms(lo)
    nd = (L.C.ms(hi) - y0) // L.DAYMS + 1
    d = np.zeros(nd)
    for r in rows:
        if r["y"] == y:
            d[min(nd - 1, (r["ext"] - y0) // L.DAYMS)] += r["pnl"]
    return d


def boot(a_rows, b_rows, y):
    a, b = daily(a_rows, y), daily(b_rows, y)
    n = len(a)
    blk = int(np.ceil(n ** (1 / 3)))
    nb = int(np.ceil(n / blk))
    st = rng.integers(0, n - blk + 1, (5000, nb))
    idx = (st[:, :, None] + np.arange(blk)).reshape(5000, -1)[:, :n]
    dS = (b[idx] - a[idx]).sum(axis=1)
    lo_, hi_ = np.percentile(dS, [5, 95])
    return f"{b.sum() - a.sum():+.0f} [{lo_:+.0f}; {hi_:+.0f}]"


def km(m):
    return (f"{m['gap']:.0f} · {m['wr']:.0f} · {m['sh']:.2f} · {m['ss']} · {m['ms']} · {m['mn']} · {m['sn']}·{m['st']:+.0f} · {m['smn']}·{m['sm']:+.0f} · {m['rr']:.2f}")


o = ["# TK-964 amendment 2 (PS-1249, post hoc) — young levels at reduced size\n\n"
     "Key metrics: max d · WR % · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R. Cell (PS-1249): true+ = both years Sharpe ≥ base, stops $ and small $ smaller, max d ≤ base + 7 d.\n\n"]
SUM = []
MON = []
for nm, rows in LINES:
    base = {y: L.metrics(rows, y) for y in ("2025", "2026")}
    o.append(f"## {nm}\n\n| factor · T min | young trades 2025 · 2026 | 2025 key metrics | 2026 key metrics | ΔΣ 2025 [90 %] | ΔΣ 2026 [90 %] | cell |\n|---|---|---|---|---|---|---|\n")
    o.append(f"| base | — | {km(base['2025'])} | {km(base['2026'])} | — | — | — |\n")
    ntp = 0
    for T in (120, 180, 240, 300):
        for f in (0.33, 0.5, 0.67):
            v = scaled(rows, f, T)
            m = {y: L.metrics(v, y) for y in ("2025", "2026")}
            ok = {y: m[y]["sh"] >= base[y]["sh"] and m[y]["st"] > base[y]["st"] and m[y]["sm"] > base[y]["sm"] and m[y]["gap"] <= base[y]["gap"] + 7 for y in m}
            c = "**true+**" if ok["2025"] and ok["2026"] else "2025-only" if ok["2025"] else "2026-only" if ok["2026"] else "false+"
            ntp += c == "**true+**"
            ny = [sum(1 for r in rows if r["y"] == y and r["sa"] < T) for y in ("2025", "2026")]
            o.append(f"| × {f} · < {T} | {ny[0]} · {ny[1]} | {km(m['2025'])} | {km(m['2026'])} | {boot(rows, v, '2025')} | {boot(rows, v, '2026')} | {c} |\n")
            if (f, T) in ((0.5, 180), (0.5, 240), (0.33, 180)):
                MON.append((nm, f, T, base, m))
    SUM.append((nm, ntp))
    o.append(f"\ntrue+ cells: {ntp} of 12.\n\n")
o.append("## Summary\n\n| line | true+ cells of 12 |\n|---|---|\n" + "".join(f"| {n} | {k} |\n" for n, k in SUM))
o.append("\n## Months (n · max d · WR · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R), base → variant\n")
for nm, f, T, base, m in MON:
    o.append(f"\n### {nm} · × {f} · < {T} min\n\n| month | base | variant |\n|---|---|---|\n")
    for y in ("2025", "2026"):
        for k in base[y]["mon"]:
            a, b = base[y]["mon"][k], m[y]["mon"][k]
            fm = lambda q: f"{q['n']} · {q['gap']:.0f} · {q['wr']:.0f} · {q['sh']:.2f} · {q['ss']} · {q['ms']} · {q['mn']} · {q['sn']}·{q['st']:+.0f} · {q['smn']}·{q['sm']:+.0f} · {q['rr']:.2f}"
            o.append(f"| {y}-{k:02d} | {fm(a)} | {fm(b)} |\n")
open(OUT, "w").write("".join(o))
print("written", OUT)
