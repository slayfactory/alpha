#!/usr/bin/env python3
"""TK-894 step 3: the pre-registered OI cells of PS-1176 on K5N (engine c5n), derived on the trade list (p = 3 never binds; same machinery as TK-886 `report.py`).
  python3 tk894_cells.py /data/tk886/gate /data/tk894/out/c5n-oi.csv > cells.md       (srv)
Cells: O1 skip d24h < 0 & lvl7 < 0 · O2 size x1.5 d24h >= 0 · O3 = O1 + O2. Rule: ΔΣ > 0 vs K5N in A1 AND A2, dd of each half <= 1.2 x K5N's.
Observations (no verdict): L-403 replica, TK-701 M4 basket d4h > +150 bp, O1 on top of K5N + S1 x1.5, F / December.
"""
import math, os, sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk894_desc as D  # noqa: E402

R = D.R
C = R.C
T = C.T
DAY = T.DAY


def cdf(k, N, K, n):
    return 1.0 - R.hyper_sf(k + 1, N, K, n)


def perm_p(ref, set_sum, n, B=20000, greater=True):
    rng = np.random.default_rng(894)
    a = np.array(ref)
    if n == 0 or n > len(a):
        return float("nan")
    s = np.array([a[rng.choice(len(a), n, replace=False)].sum() for _ in range(B)])
    return ((s >= set_sum).sum() + 1) / (B + 1) if greater else ((s <= set_sum).sum() + 1) / (B + 1)


def gaps(rows, start="2026-01-01", end="2026-12-04"):
    rs = sorted(rows, key=lambda r: r["ext"])
    cum = peak = 0.0
    last = T.ms(start)
    out = []
    for r in rs:
        cum += r["pnl"]
        if cum > peak:
            out.append((r["ext"] - last, last, r["ext"]))
            peak, last = cum, r["ext"]
    out.append((T.ms(end) + DAY - last, last, T.ms(end) + DAY))
    g = max(out)
    f = lambda t: T.day_of(t)
    return g[0] / DAY, f(g[1]), f(min(g[2], T.ms(end) + DAY - 1))


def size_yard(name, ref, flag, fac=1.5):
    out = []
    for h in ("A1", "A2", "ALL"):
        sub = R.pick(ref, h)
        ss = [r for r in sub if flag(r)]
        n, tot = len(ss), sum(r["pnl"] for r in ss)
        N, K = len(sub), sum(r["kind"] == "stop" for r in sub)
        mean = sum(r["pnl"] for r in sub) / N
        k = sum(r["kind"] == "stop" for r in ss)
        ex = (fac - 1) * (tot - n * mean)
        p = perm_p([r["pnl"] for r in sub], tot, n)
        ci = "—"
        if h != "ALL":
            sz = R.mk(sub, size=flag)
            lo, hi = R.boot_ci(R.day_delta(sz, sub, h) if False else C.daily(sz, *R.HALF[h]) - C.daily(sub, *R.HALF[h]))
            ci = f"[{lo:+.1f}; {hi:+.1f}]"
        out.append(f"| {name} | {h} | {n} | {k} of {K} (P(X ≤ k) {cdf(k, N, K, n):.3f}) | {(fac - 1) * tot:+.1f} | {(fac - 1) * n * mean:+.1f} | {ex:+.1f} | {p:.4f} | {ci} |")
    return out


def no_best(rows):
    best = max(rows, key=lambda r: r["pnl"])
    return sum(r["pnl"] for r in rows) - best["pnl"], best["pnl"], best["sym"], best["day"]


def monthly(base, cell):
    months = sorted({r["day"][:7] for r in base})
    print("\n| month | K5N n | K5N Σ | cell n | cell Σ | Δ |\n|---|---|---|---|---|---|")
    for m in months:
        a = [r["pnl"] for r in base if r["day"][:7] == m]
        b = [r["pnl"] for r in cell if r["day"][:7] == m]
        print(f"| {m} | {len(a)} | {sum(a):+.1f} | {len(b)} | {sum(b):+.1f} | {sum(b) - sum(a):+.1f} |")


def main():
    rows = R.flags(D.join(R.load_at(R.GATE, "c5n"), D.ARGV[2]))
    o1f = lambda r: r["d24h"] < 0 and r["lvl7"] < 0
    o2f = lambda r: r["d24h"] >= 0
    base = R.mk(rows)
    cells = [("O1 skip d24h<0 & lvl7<0", R.mk(rows, skip=o1f), "skip"), ("O2 size ×1,5 d24h≥0", R.mk(rows, size=o2f), "size"),
             ("O3 = O1 + O2", R.mk(rows, skip=o1f, size=o2f), "line")]
    print("## Rule table (ALL = 01.01–04.12, lev 5 money; ΔΣ vs K5N)\n\n" + R.HEAD)
    print(R.fmt_row("K5N (base)", base, base)[0])
    res = {}
    for nm, rs, kind in cells:
        line, ok, d, a = R.fmt_row(nm, rs, base)
        print(line)
        res[nm] = (ok, d, a, rs, kind)
    b1, b2 = R.st(base, "A1")["dd"], R.st(base, "A2")["dd"]
    print(f"\nLimits: dd A1 ≤ {1.2 * b1:.1f} $, dd A2 ≤ {1.2 * b2:.1f} $ (K5N {b1:.1f} / {b2:.1f}).")
    for nm, (ok, d, a, rs, kind) in res.items():
        print(f"- {nm}: ΔΣ A1 {d['A1']:+.1f} · A2 {d['A2']:+.1f} · F {d['F']:+.1f} · Dec {d['DEC']:+.1f}; dd A1 {a['A1']['dd']:.1f} · A2 {a['A2']['dd']:.1f}; pass **{'YES' if ok else 'no'}**")
    print("\n## Longest time to a new high (closed-trade curve by exit time, 01.01–04.12) and Σ without the best trade\n\n| cell | longest gap d | from → to (UTC days) | Σ without best trade | best trade |\n|---|---|---|---|---|")
    for nm, rs in [("K5N", base)] + [(n, r[3]) for n, r in res.items()]:
        g = gaps(rs)
        nb = no_best(rs)
        print(f"| {nm} | {g[0]:.0f} | {g[1]} → {g[2]} | {nb[0]:+.1f} | {nb[1]:+.1f} {nb[2]} {nb[3]} |")
    print("\n## Yardstick — skip cells (stops cut, enrichment, excess over random removal)\n\n" + R.YHEAD)
    for nm, (ok, d, a, rs, kind) in res.items():
        if kind in ("skip", "line"):
            print(R.yard(nm, base, rs))
    print("\n## Yardstick — size ×1,5 on the set (ΔΣ = 0,5 × set Σ; excess over random sizing; permutation p one-sided; day-block CI of ΔΣ)\n\n| set | half | set n | stops in set | ΔΣ $ | random 0,5·n·mean | excess | perm p | ΔΣ CI |\n|---|---|---|---|---|---|---|---|---|")
    for l in size_yard("O2 d24h ≥ 0", base, o2f):
        print(l)
    print("\n## Skip cells — day-block CI of ΔΣ per half\n\n| cell | half | ΔΣ | CI 95 % |\n|---|---|---|---|")
    for nm, (ok, d, a, rs, kind) in res.items():
        for h in ("A1", "A2"):
            lo, hi = R.boot_ci(C.daily(R.pick(rs, h), *R.HALF[h]) - C.daily(R.pick(base, h), *R.HALF[h]))
            print(f"| {nm} | {h} | {d[h]:+.1f} | [{lo:+.1f}; {hi:+.1f}] |")
    print("\n## Mechanism of the cells (win / non-stop loss / stop separately, per half; $ at ×1)\n\n| set | half | n | wins n·avg | non-stop losses n·avg | stops n·avg | Σ |\n|---|---|---|---|---|---|---|")
    for lab, fl in (("O1 set (d24h<0 & lvl7<0)", o1f), ("O1 rest", lambda r: not o1f(r)), ("O2 set (d24h≥0)", o2f), ("O2 rest (d24h<0)", lambda r: not o2f(r))):
        for h in ("A1", "A2"):
            x = [r for r in R.pick(base, h) if fl(r)]
            w = [r["pnl"] for r in x if r["pnl"] > 0 and r["kind"] != "stop"]
            l = [r["pnl"] for r in x if r["pnl"] <= 0 and r["kind"] != "stop"]
            s = [r["pnl"] for r in x if r["kind"] == "stop"]
            f = lambda v: f"{len(v)} · {np.mean(v):+.2f}" if v else "0"
            print(f"| {lab} | {h} | {len(x)} | {f(w)} | {f(l)} | {f(s)} | {sum(r['pnl'] for r in x):+.1f} |")
    for nm, (ok, d, a, rs, kind) in res.items():
        print(f"\n### Monthly Σ — {nm} vs K5N")
        monthly(base, rs)
    print("\n## Observation rows (no verdict)\n\n" + R.HEAD)
    obs = [("L-403 replica: skip oi_c1 > −2,9 (keep ≤ −2,9)", R.mk(rows, skip=lambda r: r["oi_c1_701"] > -2.9)),
           ("L-403 replica: size ×1,5 oi_c1 ≤ −2,9", R.mk(rows, size=lambda r: r["oi_c1_701"] <= -2.9)),
           ("TK-701 M4 basket: size ×1,5 d4h > +150 bp", R.mk(rows, size=lambda r: r["d4h"] > 150)),
           ("O3' = O1 skip + O2 size, d24h ≥ 0 only where lvl7 ≥ 0 (stricter crowd)", R.mk(rows, skip=o1f, size=lambda r: r["d24h"] >= 0 and r["lvl7"] >= 0))]
    for nm, rs in obs:
        print(R.fmt_row(nm, rs, base)[0])
    s1 = R.mk(rows, size=lambda r: r["s1"] == 1)
    print("\nO1 on top of the TK-884 line (K5N + S1 ×1,5) — ref = K5N + S1 ×1,5:\n\n" + R.HEAD)
    print(R.fmt_row("K5N + S1 ×1,5", s1, base)[0])
    print(R.fmt_row("K5N + S1 ×1,5 + O1 skip", R.mk(rows, skip=o1f, size=lambda r: r["s1"] == 1), s1)[0])
    print(R.fmt_row("K5N + S1 ×1,5 + O1 skip + O2 (×1,5 once if S1 or d24h≥0)", R.mk(rows, skip=o1f, size=lambda r: r["s1"] == 1 or o2f(r)), s1)[0])
    print("\nTrial counter: descriptive ≈ 45 looks + 3 pre-registered cells (PS-1176) + 4 observation rows + 2 S1-line rows; no cell was added or altered after the first cell run.")


if __name__ == "__main__":
    main()
