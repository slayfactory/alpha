#!/usr/bin/env python3
"""TK-963 critic of TK-948: owner key metrics (08.12) per year AND month for every TK-948 candidate, from existing outputs only.

  /data/tk592/venv/bin/python -I keym.py <tk948 code dir> <trades.csv> <tk948 runs root> <sim_l2.csv> <out.md>

Cells: base, E1–E6 (engine lists /data/tk948/y25|y26/<w>/<pre><E>), S1 / S2a / S2b (TK-948 static lot-2 replay, same formula as analyze.py §3).
Key metrics = tools/p42/tk960/lib.py `om` (max d = longest stretch without a new high, Sharpe daily × √365, WR, st× / −× = max stops / minuses
in a row, minuses n, stops n, R:R = mean win / |mean minus|). Money = engine net × 5, p = 3, simple P&L (TK-948 convention).
Extra: Δ per day block bootstrap 90 % (block 7 d, 2 000 draws) variant − base; months with Δstops < 0 / Δsmall-$ > 0.
"""
import collections
import sys

import numpy as np

code, tp, root, simp, outp = sys.argv[1:6]
sys.path.insert(0, code)
import analyze as A  # noqa: E402
import causes  # noqa: E402

DAY = 86_400_000


def om(rs, lo, hi, gaps_iv):
    tr = sorted((r["ext"], r["pnl"], r["c"]) for r in rs)
    gap = max([(min(b, hi) - max(a, lo)) / DAY for a, b in gaps_iv if min(b, hi) > max(a, lo)] or [0.0])
    n = len(tr)
    wins = [p for _, p, c in tr if c == "win"]
    mins = [p for _, p, c in tr if c != "win"]
    nd = max(1, round((hi - lo) / DAY))
    dp = np.zeros(nd)
    for t, p, _ in tr:
        dp[min(nd - 1, max(0, (t - lo) // DAY))] += p
    sd = dp.std(ddof=1) if nd > 1 else 0
    sh = float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0
    ss = mm = cs = cm = 0
    for _, _, c in tr:
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, mm = max(ss, cs), max(mm, cm)
    rr = (np.mean(wins) / abs(np.mean(mins))) if wins and mins else float("nan")
    st = [p for _, p, c in tr if c == "stop"]
    sm = [p for _, p, c in tr if c == "small"]
    return dict(n=n, gap=gap, wr=100 * len(wins) / n if n else 0.0, sh=sh, ss=ss, mm=mm, mn=len(mins), sn=len(st), st=sum(st), smn=len(sm), sm=sum(sm),
                wn=len(wins), w=sum(wins), tot=sum(p for _, p, _ in tr), rr=rr, dp=dp)


def year(rs, y):
    lo, hi = (causes.ms(x) for x in A.SPAN[y])
    cum = peak = dd = 0.0
    last, iv = lo, []
    for r in sorted(rs, key=lambda z: z["ext"]):
        cum += r["pnl"]
        if cum > peak + 1e-9:
            iv.append((last, r["ext"]))
            peak, last = cum, r["ext"]
        dd = max(dd, peak - cum)
    iv.append((last, hi))
    o = om(rs, lo, hi, iv)
    o["dd"] = dd
    mon = {}
    for m in range(1, 13):
        m0 = causes.ms(f"{y}-{m:02d}-01")
        if m0 >= hi:
            break
        m1 = min(causes.ms(f"{int(y) + m // 12}-{m % 12 + 1:02d}-01"), hi)
        mon[m] = om([r for r in rs if m0 <= r["ext"] < m1], m0, m1, iv)
    o["mon"] = mon
    return o


def boot(d0, d1, rng):
    d = d1 - d0
    n, b = len(d), 7
    k = -(-n // b)
    s = []
    for _ in range(2000):
        st = rng.integers(0, n - b + 1, k)
        s.append(np.concatenate([d[i:i + b] for i in st])[:n].sum())
    return np.percentile(s, [5, 95])


def f0(x):
    return f"{x:+.0f}".replace("-", "−")


def f2(x):
    return f"{x:.2f}".replace(".", ",").replace("-", "−")


def main():
    base = A.load_base(tp)
    sim = {(r["base"], r["sym"], int(r["ent"])): r for r in __import__("csv").DictReader(open(simp))}
    V = {}
    for b, cell, pre in A.BASES:
        for y in A.YEARS:
            B = [r for r in base if r["base"] == b and r["year"] == y]
            V[(b, y, "base")] = B
            for e in A.EC:
                V[(b, y, e)] = A.load_cell(root, y, pre + e)
            for s in A.SC:
                rs = []
                for r in B:
                    x = dict(r)
                    if r["lot2"] == "1":
                        q = sim[(b, r["sym"], r["ent"])]
                        new2 = 0.0 if s == "S1" else float(q["n2_a" if s == "S2a" else "n2_b"])
                        x["pnl"] = r["pnl"] - float(q["net2"]) + new2
                    x["c"] = A.cls(x["kind"], x["pnl"])
                    rs.append(x)
                V[(b, y, s)] = rs
    names = {"base": "base", **A.EC, **A.SC}
    rng = np.random.default_rng(963)
    W = ["# TK-963 — owner key metrics of the TK-948 candidates (existing outputs, no new engine run)\n",
         "max d = longest days without a new high · WR % · Sharpe (daily × √365) · st× / −× = max stops / minuses in a row · minuses n · stops n · R:R; "
         "$ alongside: stops n·$ · small n·$ · Σ; ΔΣ 90 % = day-block bootstrap (7 d) variant − base; mon = months (of 12) where the variant beats the base on "
         "month Σ higher / stops n lower / small-loss $ better.\n"]
    R = {}
    for b, _, _ in A.BASES:
        W.append(f"\n## {b}\n")
        W.append("| variant | year | max d | WR | Sharpe | st× | −× | minuses | stops n·$ | small n·$ | R:R | Σ $ | dd $ | ΔΣ 90 % | mon Σ+ / st− / sm+ |")
        W.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for v in names:
            for y in A.YEARS:
                o = year(V[(b, y, v)], y)
                o0 = R.get((b, y, "base")) or o
                R[(b, y, v)] = o
                ci = mo = ""
                if v != "base":
                    lo, hi = boot(o0["dp"], o["dp"], rng)
                    ci = f"[{f0(lo)}; {f0(hi)}]"
                    ks = o["mon"].keys()
                    mo = (f"{sum(o['mon'][m]['tot'] > o0['mon'][m]['tot'] + 0.005 for m in ks)} / {sum(o['mon'][m]['sn'] < o0['mon'][m]['sn'] for m in ks)} / "
                          f"{sum(o['mon'][m]['sm'] > o0['mon'][m]['sm'] + 0.005 for m in ks)}")
                W.append(f"| {v} {names[v] if v != 'base' else ''} | {y} | {o['gap']:.0f} | {o['wr']:.0f} | {f2(o['sh'])} | {o['ss']} | {o['mm']} | {o['mn']} | "
                         f"{o['sn']}·{f0(o['st'])} | {o['smn']}·{f0(o['sm'])} | {f2(o['rr'])} | {f0(o['tot'])} | {o['dd']:.0f} | {ci} | {mo} |")
        W.append("")
    # months: Sharpe and stops / small per month for base, E2, E3, E4, S1
    for b, _, _ in A.BASES:
        W.append(f"\n## {b} months (Sharpe · stops n · small n·$ · Σ $)\n")
        for y in A.YEARS:
            W.append(f"\n{y}\n")
            ms_ = list(R[(b, y, 'base')]["mon"].keys())
            W.append("| variant | " + " | ".join(f"{m:02d}" for m in ms_) + " |")
            W.append("|---|" + "---|" * len(ms_))
            for v in ("base", "E2", "E3", "E4", "E5", "E6", "S1"):
                o = R[(b, y, v)]["mon"]
                W.append(f"| {v} | " + " | ".join(f"{f2(o[m]['sh'])} · {o[m]['sn']} · {o[m]['smn']}·{f0(o[m]['sm'])} · {f0(o[m]['tot'])}" for m in ms_) + " |")
    open(outp, "w").write("\n".join(W) + "\n")


main()
