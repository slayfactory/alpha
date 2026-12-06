#!/usr/bin/env python3
"""TK-921: base recheck (framing audit TK-920 A1-1 / A1-2 / A1-11 / A1-12 / B1-4), prereg PS-1197. No engine here.

  python3 recheck.py <tk906 trades.csv> <tk921 run root> <out.md>        (srv, venv python with numpy; causes.py of TK-906 beside this file)

Item 1 — K0N (cn) vs K5N (c5n);  item 2 — coin-own heat (h3 = 1, btc_hot < 1,25) cut from K0N;  item 3 — nc24 key: cnx / c0x / c5nx (no key) vs cn / c0 / c5n.
Per year (2025 = 01.01–31.12.2025, 2026 = 01.01–04.12.2026) and pooled (daily series concatenated). Money = engine net × 5.
Three lines of the trades a rule removes: stops (kind stop), small minuses (non-stop, pnl ≤ 0), wins (pnl > 0) — beside the random-removal expectation f × base line.
ΔΣ interval: moving-block bootstrap by calendar day, block ⌈n^{1/3}⌉, 10 000 resamples, 95 %.
"""
import collections
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402  (TK-906: windows, ms, day_of)

YR = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
RNG = np.random.default_rng(921)
NB = 10_000


def days(a, b):
    d0, d1 = dt.date.fromisoformat(a), dt.date.fromisoformat(b)
    return [(d0 + dt.timedelta(days=i)).isoformat() for i in range((d1 - d0).days + 1)]


DAYS = {y: days(*YR[y]) for y in YR}


def load906(path):
    out = collections.defaultdict(list)
    for r in csv.DictReader(open(path)):
        x = dict(sym=r["sym"], sig=int(r["sig_abs"]), day=r["day"], kind=r["kind"], pnl=float(r["pnl"]), h3=r["h3"], bh=causes.num(r["btc_hot"]), year=r["year"])
        out[(r["year"], r["cell"])].append(x)
    return out


def load_run(root, cell):
    out = collections.defaultdict(list)
    for year, wins, sub in (("2025", causes.W25, "y25"), ("2026", causes.W26, "y26")):
        for w, t0, lo, hi in wins:
            base = causes.ms(t0)
            for r in csv.DictReader(open(f"{root}/{sub}/{w}/{cell}/short-trades.csv")):
                ent = base + int(r["entry_ms"])
                day = causes.day_of(ent)
                if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                    continue
                out[year].append(dict(sym=r["sym"], sig=base + int(r["sig_ms"]), day=day, kind=r["kind"], pnl=float(r["net"]) * 5, year=year))
    return out


def daily(xs, year):
    c = collections.Counter()
    for x in xs:
        c[x["day"]] += x["pnl"]
    return np.array([c.get(d, 0.0) for d in DAYS[year]])


def stats(v):
    sh = v.mean() / v.std(ddof=1) * math.sqrt(365) if v.std(ddof=1) > 0 else 0.0
    eq = np.cumsum(v)
    dd = float(np.max(np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:] - eq))
    return v.sum(), sh, dd


def months(xs, year):
    c = collections.Counter()
    for x in xs:
        c[x["day"][:7]] += x["pnl"]
    ms_ = sorted({d[:7] for d in DAYS[year]})
    return [(m, c.get(m, 0.0)) for m in ms_]


def boot(dv):
    n = len(dv)
    L = math.ceil(n ** (1 / 3))
    k = math.ceil(n / L)
    starts = RNG.integers(0, n - L + 1, size=(NB, k))
    cs = np.concatenate([[0.0], np.cumsum(dv)])
    s = (cs[starts + L] - cs[starts]).sum(axis=1) * (n / (k * L))
    return np.percentile(s, 2.5), np.percentile(s, 97.5)


def lines(xs):
    st = [x for x in xs if x["kind"] == "stop"]
    sm = [x for x in xs if x["kind"] != "stop" and x["pnl"] <= 0]
    wn = [x for x in xs if x["kind"] != "stop" and x["pnl"] > 0]
    return st, sm, wn


def hyper_ge(N, K, n, k):
    tot = math.comb(N, n)
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1)) / tot if tot else float("nan")


def key(x):
    return (x["sym"], x["sig"])


def f1(v):
    return f"{v:+,.1f}".replace(",", " ").replace(".", ",")


def f2(v):
    return f"{v:.2f}".replace(".", ",")


def removed_block(o, title, base, rem, add=None):
    """base: {year: trades}; rem: {year: trades removed}; add: {year: trades added} (slot effects)."""
    o.append(f"\n**{title}** — removed trades vs random removal of the same count (expected = share × the base line)\n")
    o.append("| year | base n | removed n (share) | stops n · $ (expected n · $) | P(stops ≥ obs) | small minuses n · $ (expected) | wins n · $ (expected) | removed Σ $ | excess over random $ | added by slots n · $ |")
    o.append("|---|---|---|---|---|---|---|---|---|---|")
    for y in ("2025", "2026", "pooled"):
        B = base[y] if y != "pooled" else base["2025"] + base["2026"]
        R = rem[y] if y != "pooled" else rem["2025"] + rem["2026"]
        A = (add[y] if y != "pooled" else add["2025"] + add["2026"]) if add else []
        f = len(R) / len(B)
        bst, bsm, bwn = lines(B)
        rst, rsm, rwn = lines(R)
        exp = lambda L: (f * len(L), f * sum(x["pnl"] for x in L))  # noqa: E731
        es, em, ew = exp(bst), exp(bsm), exp(bwn)
        rs = sum(x["pnl"] for x in R)
        o.append(f"| {y} | {len(B)} | {len(R)} ({100 * f:.1f} %) | {len(rst)} · {f1(sum(x['pnl'] for x in rst))} ({es[0]:.1f} · {f1(es[1])}) | {hyper_ge(len(B), len(bst), len(R), len(rst)):.3f}".replace(".", ",")
                 + f" | {len(rsm)} · {f1(sum(x['pnl'] for x in rsm))} ({f2(em[0])[:-1]} · {f1(em[1])}) | {len(rwn)} · {f1(sum(x['pnl'] for x in rwn))} ({f2(ew[0])[:-1]} · {f1(ew[1])}) | {f1(rs)} | {f1(f * sum(x['pnl'] for x in B) - rs)} | "
                 + (f"{len(A)} · {f1(sum(x['pnl'] for x in A))}" if add is not None else "–") + " |")


def variant_rows(o, rows):
    """rows: [(name, {year: trades})] — Σ, Sharpe, dd, months + per year and pooled."""
    o.append("| variant | year | n | Σ $ | % of 500 $ | Sharpe | dd $ | months + of all | stops n · $ | small minuses n · $ | wins n · $ |")
    o.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for name, tr in rows:
        for y in ("2025", "2026", "pooled"):
            xs = tr[y] if y != "pooled" else tr["2025"] + tr["2026"]
            v = daily(tr[y], y) if y != "pooled" else np.concatenate([daily(tr["2025"], "2025"), daily(tr["2026"], "2026")])
            s, sh, dd = stats(v)
            mm = months(tr[y], y) if y != "pooled" else months(tr["2025"], "2025") + months(tr["2026"], "2026")
            st, sm, wn = lines(xs)
            o.append(f"| {name} | {y} | {len(xs)} | {f1(s)} | {f1(s / 5)} % | {f2(sh)} | {f1(dd)[1:]} | {sum(1 for _, m in mm if m > 0)} of {len(mm)} | {len(st)} · {f1(sum(x['pnl'] for x in st))} | {len(sm)} · {f1(sum(x['pnl'] for x in sm))} | {len(wn)} · {f1(sum(x['pnl'] for x in wn))} |")


def delta_rows(o, pairs):
    """pairs: [(name, A {year: trades}, B {year: trades})] — ΔΣ = B − A with the day-bootstrap interval."""
    o.append("| change | ΔΣ 2025 [95 %] | ΔΣ 2026 [95 %] | ΔΣ pooled [95 %] | Δ dd 2025 / 2026 / pooled | Δ Sharpe 2025 / 2026 / pooled | pooled Δ without the 3 best days | months Δ > 0 2025 / 2026 |")
    o.append("|---|---|---|---|---|---|---|---|")
    for name, A, B in pairs:
        cells, ddd, dsh = [], [], []
        va = {y: daily(A[y], y) for y in ("2025", "2026")}
        vb = {y: daily(B[y], y) for y in ("2025", "2026")}
        va["pooled"] = np.concatenate([va["2025"], va["2026"]])
        vb["pooled"] = np.concatenate([vb["2025"], vb["2026"]])
        for y in ("2025", "2026", "pooled"):
            dv = vb[y] - va[y]
            lo, hi = boot(dv)
            cells.append(f"{f1(dv.sum())} [{f1(lo)}; {f1(hi)}]")
            sa, sb = stats(va[y]), stats(vb[y])
            ddd.append(f1(sb[2] - sa[2]))
            dsh.append(f"{sb[1] - sa[1]:+.2f}".replace(".", ","))
        dp = vb["pooled"] - va["pooled"]
        top3 = dp.sum() - np.sort(dp)[-3:].sum() if dp.sum() > 0 else dp.sum() - np.sort(dp)[:3].sum()
        mp = []
        for y in ("2025", "2026"):
            ma, mb = dict(months(A[y], y)), dict(months(B[y], y))
            mp.append(f"{sum(1 for m in ma if mb[m] - ma[m] > 0)} of {len(ma)}")
        o.append(f"| {name} | " + " | ".join(cells) + f" | {' / '.join(ddd)} | {' / '.join(dsh)} | {f1(top3)} | {' / '.join(mp)} |")


def month_table(o, rows):
    o.append("| variant | " + " | ".join(f"{m[5:]}.{m[2:4]}" for y in ("2025", "2026") for m, _ in months([], y)) + " |")
    o.append("|---|" + "---|" * sum(len(months([], y)) for y in ("2025", "2026")))
    for name, tr in rows:
        o.append(f"| {name} | " + " | ".join(f"{m:+.0f}" for y in ("2025", "2026") for _, m in months(tr[y], y)) + " |")


def main(t906, root, out):
    d = load906(t906)
    K0N = {y: d[(y, "cn")] for y in YR}
    K5N = {y: d[(y, "c5n")] for y in YR}
    o = ["# TK-921 tables (prereg PS-1197; generated by tools/p42/tk921/recheck.py)\n"]
    # reproduction of TK-904 / TK-903
    o.append("Check — reproduces TK-904 / TK-903: " + "; ".join(f"{c} {y} {len(d[(y, c)])} tr {f1(sum(x['pnl'] for x in d[(y, c)]))}" for c in ("cn", "c5n") for y in YR))
    # item 1
    o.append("\n## Item 1 — overheated skip (K0N → K5N)\n")
    k5 = {y: {key(x) for x in K5N[y]} for y in YR}
    k0 = {y: {key(x) for x in K0N[y]} for y in YR}
    cut = {y: [x for x in K0N[y] if key(x) not in k5[y]] for y in YR}
    new = {y: [x for x in K5N[y] if key(x) not in k0[y]] for y in YR}
    removed_block(o, "K5N cut from K0N", K0N, cut, new)
    # item 2
    own = {y: [x for x in cut[y] if x["bh"] == x["bh"] and x["bh"] < 1.25] for y in YR}
    mkt = {y: [x for x in cut[y] if x["bh"] == x["bh"] and x["bh"] >= 1.25] for y in YR}
    und = {y: [x for x in cut[y] if x["bh"] != x["bh"]] for y in YR}
    o.append(f"\nCut trades with undefined btc_hot: 2025 {len(und['2025'])}, 2026 {len(und['2026'])}; cut trades with h3 ≠ 1: {sum(1 for y in YR for x in cut[y] if x['h3'] not in ('1', '1.0'))}")
    o.append("\n## Item 2 — coin-own heat (h3 = 1, BTC calm: btc_hot < 1,25) vs market heat\n")
    removed_block(o, "coin-own heat part of the cut (BTC calm)", K0N, own)
    removed_block(o, "market-heat part of the cut (btc_hot ≥ 1,25)", K0N, mkt)
    ownk = {y: {key(x) for x in own[y]} for y in YR}
    K0Nown = {y: [x for x in K0N[y] if key(x) not in ownk[y]] for y in YR}
    # item 3
    o.append("\n## Item 3 — nc24 = 190 000 (engine run TK-921: cells without the key)\n")
    run = {c: load_run(root, c) for c in ("c0", "cn", "c5n", "c0x", "cnx", "c5nx")}
    o.append("Check — run bases = TK-906 join: " + "; ".join(f"{c} {y} {len(run[c][y])} vs {len(d[(y, c)])} tr, {f1(sum(x['pnl'] for x in run[c][y]))} vs {f1(sum(x['pnl'] for x in d[(y, c)]))}" for c in ("c0", "cn", "c5n") for y in YR))
    for a, b in (("cn", "cnx"), ("c0", "c0x"), ("c5n", "c5nx")):
        ka = {y: {key(x) for x in run[a][y]} for y in YR}
        kb = {y: {key(x) for x in run[b][y]} for y in YR}
        rem = {y: [x for x in run[b][y] if key(x) not in ka[y]] for y in YR}
        add = {y: [x for x in run[a][y] if key(x) not in kb[y]] for y in YR}
        removed_block(o, f"nc24 key: trades of {b} (no key) that {a} (key) removes; «added» = trades the key lets in through freed slots", run[b], rem, add)
    # variants
    o.append("\n## Options (per year and pooled)\n")
    rows = [("K0N (no overheated skip)", K0N), ("K5N (current base)", K5N), ("K0N + coin-own-heat skip only", K0Nown),
            ("K0N without nc24 (cnx)", run["cnx"]), ("K5N without nc24 (c5nx)", run["c5nx"]), ("K0 (c0)", run["c0"]), ("K0 without nc24 (c0x)", run["c0x"])]
    variant_rows(o, rows)
    o.append("\n## ΔΣ with the day-bootstrap interval (B − A)\n")
    delta_rows(o, [("K0N → K5N (overheated skip)", K0N, K5N), ("K0N → K0N + coin-own heat only", K0N, K0Nown), ("K0N + own heat → K5N (market-heat part)", K0Nown, K5N),
                   ("cnx → cn (nc24 on K0N)", run["cnx"], run["cn"]), ("c0x → c0 (nc24 on K0)", run["c0x"], run["c0"]), ("c5nx → c5n (nc24 on K5N)", run["c5nx"], run["c5n"])])
    o.append("\n## Months ($, entry month)\n")
    month_table(o, rows)
    open(out, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    main(*sys.argv[1:4])
