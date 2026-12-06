#!/usr/bin/env python3
"""TK-922 (PS-1196): S1 / R30 / S1 + R30 ×1,5 vs a random ×1,5 of the same size — K0N / K5N, 2025 / 2026 / pooled.

  python3 levers.py <rows-2025.csv> <rows-2026.csv> <out.md>      (TK-912 dump.py output; srv venv with numpy)

Δ = 0,5 × Σ $ of the boosted set; placebo = 10 000 random sets of the same size (stratified by year when pooled), seed 922;
excess = Δ − mean placebo Δ, P = share of placebo Δ ≥ Δ; day block bootstrap (circular, block ⌈days^{1/3}⌉) of Δ and of the excess;
three lines (big stops / small minuses / wins) of the boosted set vs the rest; risk per stop at ×1,5; months; top 3 out; dd / gap; S1 ∩ R30.
"""
import csv
import math
import sys
from datetime import date, timedelta

import numpy as np

SPAN = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
REG = {("K0N", "2025"): (76.6, 188.1), ("K0N", "2026"): (237.6, 300.8), ("K5N", "2025"): (103.5, 87.3), ("K5N", "2026"): (250.1, 230.3)}
LEV = [("S1", lambda r: r["s1"]), ("R30", lambda r: r["rep"]), ("S1 + R30", lambda r: r["s1"] or r["rep"])]
NDRAW = 10000


def f1(x):
    return f"{x:+.1f}".replace(".", ",").replace("-", "−")


def f0(x):
    return f"{x:.1f}".replace(".", ",")


def fp(x):
    return f"{x:.3f}".replace(".", ",")


def load(paths):
    rows = []
    for p in paths:
        for r in csv.DictReader(open(p)):
            if r["cell"] != "none":
                continue
            rows.append(dict(year=r["year"], base=r["base"], sym=r["sym"], day=r["day"], ent=int(r["ent"]), ext=int(r["ext"]), kind=r["kind"], pnl=float(r["pnl"]),
                             s1=r["s1"] == "1", rep=r["rep"] == "1"))
    return rows


def days(year):
    a, b = (date.fromisoformat(x) for x in SPAN[year])
    return [(a + timedelta(d)).isoformat() for d in range((b - a).days + 1)]


def daily(rows, val, dlist):
    ix = {d: i for i, d in enumerate(dlist)}
    v = np.zeros(len(dlist))
    for r, x in zip(rows, val):
        v[ix[r["day"]]] += x
    return v


def bboot(v, rng, n=NDRAW):
    """circular block bootstrap of the day series → 2,5 / 97,5 % of the sum."""
    L = len(v)
    b = max(1, math.ceil(L ** (1 / 3)))
    k = math.ceil(L / b)
    st = rng.integers(0, L, size=(n, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % L
    s = v[idx].reshape(n, -1)[:, :L].sum(axis=1)
    return np.percentile(s, 2.5), np.percentile(s, 97.5)


def ddgap(rows, fac, year):
    a, b = SPAN[year]
    t0 = int(np.datetime64(a + "T00:00:00").astype("datetime64[ms]").astype(np.int64))
    t1 = int(np.datetime64(b + "T00:00:00").astype("datetime64[ms]").astype(np.int64)) + 86400000
    cum = peak = dd = 0.0
    last, gap = t0, 0
    for r, f in sorted(zip(rows, fac), key=lambda x: x[0]["ext"]):
        cum += r["pnl"] * f
        if cum > peak:
            gap = max(gap, r["ext"] - last)
            peak, last = cum, r["ext"]
        dd = max(dd, peak - cum)
    gap = max(gap, t1 - last) / 86400000
    return dd, gap


def lines(xs):
    s = [x for x in xs if x["kind"] == "stop"]
    m = [x for x in xs if x["kind"] != "stop" and x["pnl"] <= 0]
    w = [x for x in xs if x["pnl"] > 0]
    n = len(xs) or 1
    g = lambda z: f"{len(z)} ({len(z) / n * 100:.0f} %) · {f1(sum(x['pnl'] for x in z))}"  # noqa: E731
    return g(s), g(m), g(w)


def hyper_p(N, K, n, k):
    """P(X ≥ k), X ~ hypergeometric(N, K stops, n drawn)."""
    tot = math.comb(N, n)
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / tot


def holm(ps):
    o = sorted(range(len(ps)), key=lambda i: ps[i])
    adj, run = [0.0] * len(ps), 0.0
    for j, i in enumerate(o):
        run = max(run, min(1.0, (len(ps) - j) * ps[i]))
        adj[i] = run
    return adj


def main():
    p25, p26, out = sys.argv[1:4]
    rows = load([p25, p26])
    rng = np.random.default_rng(922)
    W = []
    w = W.append
    gate = []
    res = {}
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            br = [r for r in rows if r["base"] == b and r["year"] == y]
            ds = sum(0.5 * r["pnl"] for r in br if r["s1"])
            dr = sum(0.5 * r["pnl"] for r in br if r["rep"])
            e = REG[(b, y)]
            ok = abs(ds - e[0]) <= 0.1 and abs(dr - e[1]) <= 0.1
            gate.append(f"{b} {y}: {len(br)} trades, Σ {f1(sum(r['pnl'] for r in br))}; S1 Δ {f1(ds)} (registry {f1(e[0])}), R30 Δ {f1(dr)} (registry {f1(e[1])}) — {'PASS' if ok else 'FAIL'}")
            if not ok:
                print("\n".join(gate), file=sys.stderr)
                sys.exit("gate FAIL")
    w("## Gate (registry ΔΣ to ±0,1 $)\n")
    w("\n".join("- " + g for g in gate))

    # main table
    for b in ("K0N", "K5N"):
        for nm, fl in LEV:
            for per in ("2025", "2026", "pooled"):
                ys = ("2025", "2026") if per == "pooled" else (per,)
                br = [r for r in rows if r["base"] == b and r["year"] in ys]
                pn = np.array([r["pnl"] for r in br])
                bo = np.array([bool(fl(r)) for r in br])
                yr = np.array([r["year"] for r in br])
                d = 0.5 * pn[bo].sum()
                pl = np.zeros(NDRAW)
                expv = 0.0
                for yy in ys:
                    m = yr == yy
                    p_y = pn[m]
                    k = int(bo[m].sum())
                    expv += 0.5 * k * p_y.mean()
                    # random k-subsets via argsort of uniform keys (vectorized)
                    keys = rng.random((NDRAW, len(p_y)))
                    sel = np.argpartition(keys, k, axis=1)[:, :k] if k < len(p_y) else np.tile(np.arange(len(p_y)), (NDRAW, 1))
                    pl += 0.5 * p_y[sel].sum(axis=1)
                ex = d - pl.mean()
                P = float((pl >= d).mean())
                # day bootstrap of Δ and excess
                cis = []
                for which in ("d", "x"):
                    tot = []
                    vs = []
                    for yy in ys:
                        m = yr == yy
                        sub = [r for r, mm in zip(br, m) if mm]
                        kfrac = bo[m].mean()
                        val = 0.5 * pn[m] * bo[m] if which == "d" else 0.5 * (bo[m] - kfrac) * pn[m]
                        vs.append(daily(sub, val, days(yy)))
                    v = np.concatenate(vs)
                    cis.append(bboot(v, rng))
                    tot.append(v.sum())
                # top 3 out
                bs = sorted([r for r in br if fl(r)], key=lambda r: -r["pnl"])
                top3 = sum(0.5 * r["pnl"] for r in bs[:3])
                # coins
                cs = {}
                for r in bs:
                    cs[r["sym"]] = cs.get(r["sym"], 0) + 0.5 * r["pnl"]
                tc = sorted(cs.items(), key=lambda x: -x[1])[:3]
                res[(b, nm, per)] = dict(n=int(bo.sum()), N=len(br), d=d, exp=pl.mean(), ex=ex, P=P, cid=cis[0], cix=cis[1], dt3=d - top3, ext3=ex - top3 + 3 * 0.5 * pn.mean() if len(bs) >= 3 else float("nan"),
                                         tc=tc, nc=len(cs))
    pool = [(b, nm) for b in ("K0N", "K5N") for nm, _ in LEV]
    adj = holm([res[(b, nm, "pooled")]["P"] for b, nm in pool])
    for (b, nm), a in zip(pool, adj):
        res[(b, nm, "pooled")]["Ph"] = a

    w("\n\n## Excess over a random ×1,5 of the same size (10 000 draws, seed 922; P = share of random Δ ≥ actual; CI = day block bootstrap 95 %)\n")
    w("| base | lever | period | boosted n / N | Δ $ [CI] | random Δ $ (mean) | excess $ [CI] | P | P Holm (6) | Δ w/o top 3 | excess w/o top 3 | top coins (Δ $) · coins |")
    w("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for b in ("K0N", "K5N"):
        for nm, _ in LEV:
            for per in ("2025", "2026", "pooled"):
                s = res[(b, nm, per)]
                ph = fp(s["Ph"]) if "Ph" in s else "–"
                w(f"| {b} | {nm} | {per} | {s['n']} / {s['N']} | {f1(s['d'])} [{f1(s['cid'][0])}; {f1(s['cid'][1])}] | {f1(s['exp'])} | **{f1(s['ex'])}** [{f1(s['cix'][0])}; {f1(s['cix'][1])}] | {fp(s['P'])} | {ph} "
                  f"| {f1(s['dt3'])} | {f1(s['ext3'])} | {', '.join(f'{c[:-4]} {f1(v)}' for c, v in s['tc'])} · {s['nc']} |")

    # verdict per lever by PS-1196
    w("\n\n## Verdict by PS-1196\n")
    w("| lever | excess > 0 in 2025 and 2026 on K0N / K5N | pooled P Holm K0N / K5N | verdict |\n|---|---|---|---|")
    verdicts = {}
    for nm, _ in LEV:
        pos = [res[(b, nm, y)]["ex"] > 0 for b in ("K0N", "K5N") for y in ("2025", "2026")]
        ph = [res[(b, nm, "pooled")]["Ph"] for b in ("K0N", "K5N")]
        pr = [res[(b, nm, "pooled")]["P"] for b in ("K0N", "K5N")]
        exn = [res[(b, nm, "pooled")]["ex"] for b in ("K0N", "K5N")]
        dneg = all(res[(b, nm, y)]["d"] < 0 for b in ("K0N", "K5N") for y in ("2025", "2026"))
        if all(pos) and all(p <= 0.05 for p in ph):
            v = "real excess"
        elif (all(x < 0 for x in exn) and all(p >= 0.95 for p in pr)) or dneg:
            v = "harmful"
        else:
            v = "by construction (фрейминг)"
        verdicts[nm] = v
        w(f"| {nm} | {'/'.join('y' if x else 'n' for x in pos[:2])} · {'/'.join('y' if x else 'n' for x in pos[2:])} | {fp(ph[0])} / {fp(ph[1])} | **{v}** |")

    # three lines + risk per stop
    w("\n\n## Three lines at ×1: boosted set vs the rest (big stops = exit kind stop; small minuses = non-stop $ ≤ 0; wins = $ > 0); n (% of the set) · $\n")
    w("| base · year | lever | set | big stops | small minuses | wins | Σ $ | stops expected from the rest's rate · P(≥ seen) |\n|---|---|---|---|---|---|---|---|")
    risk = []
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            br = [r for r in rows if r["base"] == b and r["year"] == y]
            for nm, fl in LEV:
                bs = [r for r in br if fl(r)]
                rest = [r for r in br if not fl(r)]
                ks = sum(r["kind"] == "stop" for r in bs)
                kr = sum(r["kind"] == "stop" for r in rest)
                K = ks + kr
                exp = len(bs) * kr / len(rest)
                P = hyper_p(len(br), K, len(bs), ks)
                for lab, xs, tail in (("boosted", bs, f"{f0(exp)} · {fp(P)}"), ("rest", rest, "")):
                    a, m_, wn = lines(xs)
                    w(f"| {b} · {y} | {nm} | {lab} | {a} | {m_} | {wn} | {f1(sum(r['pnl'] for r in xs))} | {tail} |")
                st = sorted([r for r in bs if r["kind"] == "stop"], key=lambda r: r["pnl"])
                allst = [r["pnl"] for r in br if r["kind"] == "stop"]
                risk.append(f"| {b} · {y} | {nm} | {len(st)} | {f1(1.5 * sum(r['pnl'] for r in st))} (×1 {f1(sum(r['pnl'] for r in st))}) | "
                            f"{f1(1.5 * st[0]['pnl']) if st else '–'} ({st[0]['sym'][:-4] + ' ' + st[0]['day'][5:] if st else ''}) | {f1(min(allst))} | "
                            + "; ".join(f"{r['sym'][:-4]} {r['day'][5:]} {f1(1.5 * r['pnl'])}" for r in st) + " |")
    w("\n\n## Risk per stop at ×1,5 (500 $ margin, lev 5): every boosted stop at ×1,5\n")
    w("| base · year | lever | boosted stops | Σ at ×1,5 | worst at ×1,5 | worst stop of the base at ×1 | the stops at ×1,5 |\n|---|---|---|---|---|---|---|")
    W.extend(risk)

    # dd / gap
    w("\n\n## Drawdown and longest gap per year (closes, simple P&L)\n")
    w("| base · year | base Σ · dd $ · gap d | " + " | ".join(f"{nm} Σ · dd $ · gap d" for nm, _ in LEV) + " |\n|---|---|" + "---|" * len(LEV))
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            br = [r for r in rows if r["base"] == b and r["year"] == y]
            cells = []
            for fac in [[1.0] * len(br)] + [[1.5 if fl(r) else 1.0 for r in br] for _, fl in LEV]:
                dd, g = ddgap(br, fac, y)
                cells.append(f"{f1(sum(r['pnl'] * f for r, f in zip(br, fac)))} · {f0(dd)} · {g:.0f}")
            w(f"| {b} · {y} | " + " | ".join(cells) + " |")

    # months
    w("\n\n## Months: boosted n · Δ $ · excess $ (Δ − 0,5 × n × the year's $ per trade of the base)\n")
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            br = [r for r in rows if r["base"] == b and r["year"] == y]
            mean = sum(r["pnl"] for r in br) / len(br)
            w(f"\n{b} {y}:\n")
            w("| month | base n · Σ $ | " + " | ".join(nm for nm, _ in LEV) + " |\n|---|---|" + "---|" * len(LEV))
            for mo in sorted({r["day"][:7] for r in br}):
                mr = [r for r in br if r["day"][:7] == mo]
                cells = []
                for nm, fl in LEV:
                    bs = [r for r in mr if fl(r)]
                    d = 0.5 * sum(r["pnl"] for r in bs)
                    cells.append(f"{len(bs)} · {f1(d)} · {f1(d - 0.5 * len(bs) * mean)}")
                w(f"| {mo[5:]} | {len(mr)} · {f1(sum(r['pnl'] for r in mr))} | " + " | ".join(cells) + " |")
            pos = {nm: sum(1 for mo in {r['day'][:7] for r in br} if 0.5 * sum(r['pnl'] for r in br if r['day'][:7] == mo and fl(r)) - 0.5 * sum(1 for r in br if r['day'][:7] == mo and fl(r)) * mean > 0)
                   for nm, fl in LEV}
            w("\nmonths with excess > 0: " + ", ".join(f"{k} {v} of {len({r['day'][:7] for r in br})}" for k, v in pos.items()))

    # overlap
    w("\n\n## Overlap S1 ∩ R30 (three lines at ×1)\n")
    w("| base · year | S1 n | R30 n | S1 ∩ R30 n | expected if independent | ∩ big stops | ∩ small minuses | ∩ wins | ∩ Σ $ | S1 only Σ $ (n) | R30 only Σ $ (n) |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            br = [r for r in rows if r["base"] == b and r["year"] == y]
            s1 = [r for r in br if r["s1"]]
            rp = [r for r in br if r["rep"]]
            both = [r for r in br if r["s1"] and r["rep"]]
            so = [r for r in br if r["s1"] and not r["rep"]]
            ro = [r for r in br if r["rep"] and not r["s1"]]
            a, m_, wn = lines(both)
            w(f"| {b} · {y} | {len(s1)} | {len(rp)} | {len(both)} | {f0(len(s1) * len(rp) / len(br))} | {a} | {m_} | {wn} | {f1(sum(r['pnl'] for r in both))} | "
              f"{f1(sum(r['pnl'] for r in so))} ({len(so)}) | {f1(sum(r['pnl'] for r in ro))} ({len(ro)}) |")
    open(out, "w").write("\n".join(W) + "\n")
    print("verdicts: " + "; ".join(f"{k}: {v}" for k, v in verdicts.items()))


if __name__ == "__main__":
    main()
