#!/usr/bin/env python3
"""TK-909 (H17, prereg PS-1182): the overheated-coin skip only when the whole market is NOT hot — cells derived on the trade files, no engine run.

  python3 gate.py <trades.csv> <out.md>      (srv, venv python with numpy; trades.csv = TK-906 join, /data/tk906/trades.csv)

Cell G<T>: K0N trades minus the K0N trades with h3 = 1 and BTC heat < T (BTC heat = btc_hot of TK-906 causes.py, causal).
Checks before the cells: (a) K0N minus all h3 = 1 trades = K5N trade for trade; (b) the bound of candidates the derivation can miss:
h3 = 1 candidates (ftab of the run) with BTC heat >= T, not night, not traded in K0N, whose signal falls inside a calm-cut K0N trade
[entry, exit + 60 min] (60 min = the longest portfolio pause, PortCfg mm_min / ww_min) — such a candidate could take a place the cut freed.
Money = engine net × 5 (500 $ margin, lev 5, p = 3); months by entry day (UTC).
"""
import collections
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
sys.path.insert(0, os.path.join(HERE, ".."))
import causes as C  # noqa: E402

TS = [1.25, 1.5, 2.0]
LAST = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
PAUSE = 60 * 60_000


def key(x):
    return (x["sym"], x["sig_abs"])


def daily(xs, a, b):
    d = collections.Counter()
    for x in xs:
        d[x["day"]] += x["pnl"]
    n = (dt.date.fromisoformat(b) - dt.date.fromisoformat(a)).days + 1
    return np.array([d.get((dt.date.fromisoformat(a) + dt.timedelta(days=i)).isoformat(), 0.0) for i in range(n)])


def curve(v):
    """dd $, longest / mean days between new highs of the cumulative daily P&L, share of days under water."""
    eq = np.concatenate([[0.0], np.cumsum(v)])
    pk = np.maximum.accumulate(eq)
    dd = float(np.max(pk - eq))
    gaps, last = [], 0
    for i in range(1, len(eq)):
        if eq[i] > pk[i - 1] + 1e-9:  # a new high
            gaps.append(i - last)
            last = i
    gaps.append(len(eq) - 1 - last)  # the open tail
    uw = float(np.mean(eq[1:] < pk[1:] - 1e-9))
    return dd, (max(gaps) if gaps else 0), (float(np.mean(gaps)) if gaps else 0.0), uw


def p1(xs):
    """p = 1 greedy model: trades in entry order, one open at a time (a model — the engine with p = 1 can take other candidates)."""
    out, free = [], -1
    for x in sorted(xs, key=lambda z: z["ent"]):
        if x["ent"] >= free:
            out.append(x)
            free = int(x["ext"])
    return out


def boot(d, n=10_000, seed=909):
    """moving block bootstrap by days (block ⌈n^{1/3}⌉) of the sum of daily differences: 95 % interval."""
    rng = np.random.default_rng(seed)
    m = len(d)
    b = math.ceil(m ** (1 / 3))
    k = math.ceil(m / b)
    st = rng.integers(0, m - b + 1, size=(n, k))
    idx = (st[:, :, None] + np.arange(b)).reshape(n, -1)[:, :m]
    s = d[idx].sum(axis=1)
    return float(np.percentile(s, 2.5)), float(np.percentile(s, 97.5))


def bound(rows_by, ts):
    """count candidates the derivation can miss (see the module doc), per year and T."""
    out = {}
    for year, wins in (("2025", C.W25), ("2026", C.W26)):
        k0 = rows_by[(year, "cn")]
        k0k = {key(x) for x in k0}
        for w, t0, lo, hi in wins:
            base = C.ms(t0)
            td = "/data/tk904/run" if year == "2025" else ("/data/tk903/run" if w in ("m06", "wa") else "/data/tk878/batch")
            cache = f"/data/tk904/w/{w}/cache" if year == "2025" else C.C26[w]
            _, bq = C.btc_close(cache)
            cand = []
            for r in csv.DictReader(open(f"{td}/ftab_{w}.csv")):
                if r["h3"] != "1":
                    continue
                sig = base + int(r["sig_ms"])
                d = C.day_of(sig)
                if not (lo <= d <= hi) or ((sig // 3_600_000) + 4) % 24 < 4 or (r["sym"], sig) in k0k:
                    continue
                e = int(r["sig_ms"]) // 60000 - 1
                bh = (bq[e + 1] - bq[e - 59]) / ((bq[e + 1] - bq[e - 1439]) / 24) if 1440 <= e < len(bq) - 1 and bq[e + 1] > bq[e - 1439] else float("nan")
                cand.append((sig, bh))
            for t in ts:
                cut = [x for x in k0 if x["h3"] == 1.0 and x["btc_hot"] < t and lo <= x["day"] <= hi]
                n = sum(1 for sig, bh in cand if bh >= t and any(x["ent"] <= sig <= int(x["ext"]) + PAUSE for x in cut))
                out[(year, t)] = out.get((year, t), 0) + n
                if n:
                    out.setdefault("wins", set()).add(w)
    return out


ENG = "/data/tk909/eng"


def eng_rows(w, cell, k0):
    """the engine trades of a re-run 2025 window (check (b)), owned entry days, money as causes.join; features from the K0N row when the trade is there."""
    _, t0, lo, hi = next(x for x in C.W25 if x[0] == w)
    base = C.ms(t0)
    out = []
    for r in csv.DictReader(open(f"{ENG}/{w}/{cell}/short-trades.csv")):
        ent = base + int(r["entry_ms"])
        day = C.day_of(ent)
        if not (lo <= day <= hi):
            continue
        k = (r["sym"], base + int(r["sig_ms"]))
        f = k0.get(k, {})
        out.append(dict(year="2025", w=w, cell=cell, sym=r["sym"], sig_abs=k[1], ent=ent, ext=base + int(r["exit_ms"]), day=day, m=day[:7], kind=r["kind"],
                        pnl=float(r["net"]) * 5, h3=f.get("h3", float("nan")), btc_hot=f.get("btc_hot", float("nan"))))
    return out


def main(inp, outp):
    R = C.load(inp)
    by = collections.defaultdict(list)
    for x in R:
        by[(x["year"], x["cell"])].append(x)
    o = ["# TK-909 tables (generated by tools/p42/tk909/gate.py; prereg PS-1182)", "", "Money = engine net × 5 (500 $ margin, lev 5, p = 3), months by entry day (UTC). «найдено на 2025, проверено на 2026».", ""]
    # (a) K0N minus h3 = K5N
    o += ["## Checks", ""]
    for y in ("2025", "2026"):
        k0, k5 = by[(y, "cn")], by[(y, "c5n")]
        der = {key(x): x["pnl"] for x in k0 if x["h3"] != 1.0}
        eng = {key(x): x["pnl"] for x in k5}
        dif = sum(1 for k in set(der) | set(eng) if abs(der.get(k, 1e9) - eng.get(k, -1e9)) > 1e-6)
        o.append(f"- (a) {y}: K0N minus h3 = 1 → {len(der)} trades {sum(der.values()):+.2f} $; engine K5N {len(eng)} trades {sum(eng.values()):+.2f} $; trades differing {dif}")
    bd = bound(by, TS)
    for y in ("2025", "2026"):
        o.append(f"- (b) {y}: candidates the derivation can miss (h3 = 1, BTC heat ≥ T, not night, not traded in K0N, inside a calm-cut trade + 60 min): "
                 + ", ".join(f"T {t}: {bd[(y, t)]}" for t in TS))
    o.append(f"- (b) windows with such candidates: {' '.join(sorted(bd.get('wins', ())))}")
    cells = {}
    for y in ("2025", "2026"):
        cells[(y, "K0N")] = by[(y, "cn")]
        cells[(y, "K5N")] = by[(y, "c5n")]
        for t in TS:
            cells[(y, f"G{int(round(t * 100))}")] = [x for x in by[(y, "cn")] if not (x["h3"] == 1.0 and x["btc_hot"] < t)]
    # (b) the engine re-run replaces the derived trades of the affected 2025 windows (run909.sh; gate k5 = c5n byte-equal)
    k0 = {key(x): x for x in by[("2025", "cn")]}
    for w in sorted(bd.get("wins", ())):
        for t in TS:
            nm = f"G{int(round(t * 100))}"
            der = [x for x in cells[("2025", nm)] if x["w"] == w]
            eng = eng_rows(w, nm.lower(), k0)
            dk, ek = {key(x): x["pnl"] for x in der}, {key(x): x["pnl"] for x in eng}
            dif = [k for k in set(dk) | set(ek) if abs(dk.get(k, 1e9) - ek.get(k, -1e9)) > 1e-6]
            o.append(f"- (b) engine {w} {nm}: derived {len(der)} · {sum(dk.values()):+.2f} $, engine {len(eng)} · {sum(ek.values()):+.2f} $, trades differing {len(dif)}: "
                     + ", ".join(f"{k[0]} {C.day_of(k[1])} {dk.get(k, 0):+.1f}→{ek.get(k, 0):+.1f}" for k in sorted(dif)))
            cells[("2025", nm)] = [x for x in cells[("2025", nm)] if x["w"] != w] + eng
    o.append("")
    names = ["K0N", "G125", "G150", "G200", "K5N"]
    # summary
    o += ["## Summary (rule PS-1182: 2026 Σ ≥ K5N AND plus months ≥ K5N; 2025 Σ > K5N AND plus months ≥ K5N)", "",
          "| year | cell | trades | Σ $ | % of 500 $ | plus months | Sharpe (day) | dd $ · % | longest to new high d · mean | under water | stops n · rate | p = 1 model n · Σ $ |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    res = {}
    for y in ("2025", "2026"):
        a, b = LAST[y]
        for nm in names:
            xs = cells[(y, nm)]
            v = daily(xs, a, b)
            s = float(v.sum())
            sh = v.mean() / v.std(ddof=1) * math.sqrt(365)
            dd, lg, mg, uw = curve(v)
            bym = collections.Counter()
            for x in xs:
                bym[x["m"]] += x["pnl"]
            pm = sum(1 for m in bym if bym[m] > 0)
            st = sum(1 for x in xs if x["kind"] == "stop")
            q = p1(xs)
            res[(y, nm)] = (s, pm, v)
            o.append(f"| {y} | {nm} | {len(xs)} | {s:+.1f} | {s / 5:+.1f} % | {pm} of 12 | {sh:.2f} | {dd:.1f} · {dd / 5:.1f} % | {lg} · {mg:.1f} | {100 * uw:.0f} % | "
                     f"{st} · {100 * st / len(xs):.1f} % | {len(q)} · {sum(z['pnl'] for z in q):+.1f} |")
    o += ["", "## Verdict by the rule", "", "| cell | 2026 Σ vs K5N | 2026 plus months vs K5N | 2025 Σ vs K5N | 2025 plus months vs K5N | 2026 Δ vs K5N by day, 95 % CI | 2026 Δ vs K0N | rule |",
          "|---|---|---|---|---|---|---|---|"]
    for nm in names[1:4]:
        s6, p6, v6 = res[("2026", nm)]
        s5, p5, _ = res[("2025", nm)]
        r6, q6, w6 = res[("2026", "K5N")]
        r5, q5, _ = res[("2025", "K5N")]
        lo, hi = boot(v6 - w6)
        ok = s6 >= r6 and p6 >= q6 and s5 > r5 and p5 >= q5
        o.append(f"| {nm} | {s6:+.1f} vs {r6:+.1f} ({s6 - r6:+.1f}) | {p6} vs {q6} | {s5:+.1f} vs {r5:+.1f} ({s5 - r5:+.1f}) | {p5} vs {q5} | {s6 - r6:+.1f} [{lo:+.1f}; {hi:+.1f}] | "
                 f"{s6 - res[('2026', 'K0N')][0]:+.1f} | {'pass' if ok else 'fail'} |")
    # what each cell adds back vs K5N
    o += ["", "## Trades a cell keeps that K5N cuts (h3 = 1, BTC heat ≥ T)", "", "| year | cell | n | Σ $ | wins n · Σ · avg | non-stop losses n · Σ · avg | stops n · Σ · avg | trails n · Σ |", "|---|---|---|---|---|---|---|---|"]
    for y in ("2025", "2026"):
        k5 = {key(x) for x in cells[(y, "K5N")]}
        for nm in names[1:4]:
            xs = [x for x in cells[(y, nm)] if key(x) not in k5]
            tr = [x for x in xs if x["kind"] == "trail"]
            o.append(f"| {y} | {nm} | {len(xs)} | {sum(x['pnl'] for x in xs):+.1f} | {C.nsa([x for x in xs if C.cls(x) == 'W'])} | {C.nsa([x for x in xs if C.cls(x) == 'L'])} | "
                     f"{C.nsa([x for x in xs if C.cls(x) == 'stop'])} | {C.ns(tr)} |")
    # month tables
    for nm in names:
        for y in ("2025", "2026"):
            o += ["", f"## {nm} {y}", ""]
            C.month_table(o, cells[(y, nm)], y, LAST[y][1])
    # side by side Σ by month
    o += ["", "## Σ $ by month, side by side", ""]
    for y in ("2025", "2026"):
        o += [f"### {y}", "", "| month | " + " | ".join(names) + " |", "|---|" + "---|" * len(names)]
        ms_ = sorted({x["m"] for x in cells[(y, "K0N")]})
        for m in ms_:
            o.append(f"| {m} | " + " | ".join(f"{sum(x['pnl'] for x in cells[(y, nm)] if x['m'] == m):+.1f}" for nm in names) + " |")
        o.append("")
    with open(outp, "w", encoding="utf-8") as f:
        f.write("\n".join(o) + "\n")
    print("\n".join(o[: 40]))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
