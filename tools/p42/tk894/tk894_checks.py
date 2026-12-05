#!/usr/bin/env python3
"""TK-894 step 4: attacks on the PS-1176 cells (п. 45) — plateau of the sign thresholds (post-hoc, descriptive), strata controls (3-day move, NATR30, S1), coin concentration, the two largest stops, correlation of d24h with price context.
  python3 tk894_checks.py /data/tk886/gate /data/tk894/out/c5n-oi.csv > checks.md      (srv)
"""
import os, sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk894_desc as D  # noqa: E402

R = D.R
C = R.C


def seg(label, rs, K):
    n = len(rs)
    k = sum(r["kind"] == "stop" for r in rs)
    return f"{label}: n {n}, stops {k}/{K}, Σ {sum(r['pnl'] for r in rs):+.1f} ({sum(r['pnl'] for r in rs) / n if n else 0:+.2f}/tr)"


def dlt(base, cell, h):
    return R.tot(cell, h) - R.tot(base, h)


def main():
    rows = R.flags(D.join(R.load_at(R.GATE, "c5n"), D.ARGV[2]))
    base = R.mk(rows)
    K = sum(r["kind"] == "stop" for r in rows)
    print("## Plateau of the O2 sign threshold (post-hoc; ×1,5 where d24h ≥ x; ΔΣ A1 / A2 / excess over random A1 / A2; dd A1 / A2)\n\n| x (bp) | set n | ΔΣ A1 | ΔΣ A2 | excess A1 | excess A2 | dd A1 | dd A2 |\n|---|---|---|---|---|---|---|---|")
    for x in (-1000, -500, -250, 0, 250, 500, 1000, 2000):
        fl = lambda r, x=x: r["d24h"] >= x
        cell = R.mk(rows, size=fl)
        ex = []
        for h in ("A1", "A2"):
            sub = R.pick(base, h)
            ss = [r for r in sub if fl(r)]
            ex.append(0.5 * (sum(r["pnl"] for r in ss) - len(ss) * sum(r["pnl"] for r in sub) / len(sub)))
        print(f"| {x} | {sum(fl(r) for r in rows)} | {dlt(base, cell, 'A1'):+.1f} | {dlt(base, cell, 'A2'):+.1f} | {ex[0]:+.1f} | {ex[1]:+.1f} | {R.st(cell, 'A1')['dd']:.1f} | {R.st(cell, 'A2')['dd']:.1f} |")
    print("\n## Plateau of the O1 skip (d24h < x & lvl7 < y; ΔΣ A1 / A2, stops cut, cut n)\n\n| x | y | cut n | stops cut | ΔΣ A1 | ΔΣ A2 | dd A1 | dd A2 |\n|---|---|---|---|---|---|---|---|")
    for x in (-500, 0, 500):
        for y in (-500, 0, 500):
            fl = lambda r, x=x, y=y: r["d24h"] < x and r["lvl7"] < y
            cell = R.mk(rows, skip=fl)
            print(f"| {x} | {y} | {sum(fl(r) for r in rows)} | {sum(fl(r) and r['kind'] == 'stop' for r in rows)} | {dlt(base, cell, 'A1'):+.1f} | {dlt(base, cell, 'A2'):+.1f} | {R.st(cell, 'A1')['dd']:.1f} | {R.st(cell, 'A2')['dd']:.1f} |")
    print("\n## Is d24h just price context? Spearman-like correlation (rank) of d24h with 3-day move m3, NATR30, range rg3\n")
    def rk(v):
        v = np.array(v, float)
        o = np.argsort(np.argsort(v))
        return o
    for nm in ("m3", "natr30", "rg3", "lvl7"):
        a = np.array([r["d24h"] for r in rows])
        b = np.array([r[nm] for r in rows])
        ok = ~np.isnan(a) & ~np.isnan(b)
        print(f"- rank corr(d24h, {nm}) = {np.corrcoef(rk(a[ok]), rk(b[ok]))[0, 1]:+.2f} on {ok.sum()} trades")
    print("\n## Strata controls: inside each stratum, d24h ≥ 0 vs d24h < 0 (n, stops of 19, Σ; A1 / A2 Σ)\n")
    for nm in ("m3", "natr30"):
        v = np.array([r[nm] for r in rows])
        ok = v[~np.isnan(v)]
        c1, c2 = np.percentile(ok, [33.3, 66.7])
        print(f"\n**{nm}** terciles cut {c1:.3f} / {c2:.3f}\n\n| stratum | d24h ≥ 0 | d24h < 0 |\n|---|---|---|")
        for lab, fn in (("low", lambda r: r[nm] < c1), ("mid", lambda r: c1 <= r[nm] < c2), ("high", lambda r: r[nm] >= c2)):
            st = [r for r in rows if fn(r)]
            up = [r for r in st if r["d24h"] >= 0]
            dn = [r for r in st if r["d24h"] < 0]
            f = lambda q: f"n {len(q)}, stops {sum(r['kind'] == 'stop' for r in q)}, Σ {sum(r['pnl'] for r in q):+.1f} (A1 {sum(r['pnl'] for r in q if r['half'] == 'A1'):+.1f} / A2 {sum(r['pnl'] for r in q if r['half'] == 'A2'):+.1f})"
            print(f"| {nm} {lab} | {f(up)} | {f(dn)} |")
    print("\n## Coin concentration\n")
    for nm, fl in (("O1 set", lambda r: r["d24h"] < 0 and r["lvl7"] < 0), ("O2 set", lambda r: r["d24h"] >= 0)):
        s = [r for r in rows if fl(r)]
        by = {}
        for r in s:
            by[r["sym"]] = by.get(r["sym"], 0.0) + r["pnl"]
        top = sorted(by.items(), key=lambda kv: -abs(kv[1]))[:4]
        print(f"- {nm}: {len(s)} trades on {len(by)} coins of {len(set(r['sym'] for r in rows))}; largest |Σ| coins " + ", ".join(f"{k} {v:+.1f}" for k, v in top))
    print("\n## O1 without the two largest stops (both sit in the O1 set)\n")
    big = sorted((r for r in rows if r["kind"] == "stop"), key=lambda r: r["pnl"])[:2]
    print("- two largest stops: " + ", ".join(f"{r['sym']} {r['day']} {r['pnl']:+.1f} (d24h {r['d24h']:+.0f}, lvl7 {r['lvl7']:+.0f})" for r in big))
    ids = {id(r) for r in big}
    o1 = lambda r: r["d24h"] < 0 and r["lvl7"] < 0
    for h in ("A1", "A2"):
        d = -sum(r["pnl"] for r in R.pick(rows, h) if o1(r) and id(r) not in ids)
        print(f"- ΔΣ {h} of O1 if those two stops were not in the data: {d:+.1f} (with them {-sum(r['pnl'] for r in R.pick(rows, h) if o1(r)):+.1f})")
    print("\n## O1 set: other stops (not the two largest) — count and mean\n")
    oth = [r for r in rows if o1(r) and r["kind"] == "stop" and id(r) not in ids]
    print(f"- {len(oth)} other stops in O1, mean {np.mean([r['pnl'] for r in oth]):+.1f} $; stops outside O1: {sum(r['kind'] == 'stop' and not o1(r) for r in rows)}, mean {np.mean([r['pnl'] for r in rows if r['kind'] == 'stop' and not o1(r)]):+.1f}")
    print("\n## O3 by quarter (Σ K5N vs O3)\n\n| quarter | K5N n · Σ | O3 n · Σ | Δ |\n|---|---|---|---|")
    o3 = R.mk(rows, skip=o1, size=lambda r: r["d24h"] >= 0)
    for q, ms in (("Q1", ("01", "02", "03")), ("Q2", ("04", "05", "06")), ("Q3", ("07", "08", "09")), ("Q4", ("10", "11", "12"))):
        a = [r for r in base if r["day"][5:7] in ms]
        b = [r for r in o3 if r["day"][5:7] in ms]
        print(f"| {q} | {len(a)} · {sum(r['pnl'] for r in a):+.1f} | {len(b)} · {sum(r['pnl'] for r in b):+.1f} | {sum(r['pnl'] for r in b) - sum(r['pnl'] for r in a):+.1f} |")
    print("\n## Calendar: does the OI sign depend on time of day? (entry hour GMT+4 buckets 04–12 / 12–20 / 20–04): share d24h < 0\n")
    for lab, lo, hi in (("04–12", 4, 12), ("12–20", 12, 20), ("20–04", 20, 28)):
        s = [r for r in rows if lo <= ((r["sig"] + 4 * 3600_000) // 3600_000 % 24 + (24 if (lo >= 20 and ((r["sig"] + 4 * 3600_000) // 3600_000 % 24) < 4) else 0)) < hi]
        print(f"- {lab}: n {len(s)}, share d24h<0 {sum(r['d24h'] < 0 for r in s) / max(1, len(s)) * 100:.0f} %")


if __name__ == "__main__":
    main()
