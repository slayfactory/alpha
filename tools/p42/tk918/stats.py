#!/usr/bin/env python3
"""TK-918 stage 1 (В-261): far take with a drawdown fix — the cell table, the rule, months, the microscope of the top cells.

  python3 stats.py <engine run root (/data/tk918/run)> <out dir> [<hclose.pkl of TK-914 ver>]

Money = engine net × 3 (п. 42: 1 500 $ position), % of the 500 $ margin. A trade belongs to the window that owns its entry day (UTC);
the daily P&L, halves and months go by the exit day (UTC). Forward rows ending «forced» after D are dropped (TK-863 convention).
Rule (prereg TK-918): per base × cell, in each year ΔΣ > 0 in each half AND the max dd of the year ≤ 1,2 × the base's.
Wins = trades with $ > 0 that are not stops; non-stop losses = $ ≤ 0 not stops; stops = kind stop (fixes the TK-914 stats.py:54 double count).
Far hit = the cell trade has more takes than the base trade (the far take of ≥ 1 lot filled); new stop = cell kind stop, base kind not stop.
"""
import csv
import datetime as dt
import math
import os
import pickle
import sys
from collections import defaultdict

import numpy as np

DAY = 86_400_000
K = 3.0  # $ per engine net unit (1 500 $ position)
MARGIN = 500.0
W25 = [("y%02d" % m, t0, f"2025-{m:02d}-01", (dt.date(2025, m % 12 + 1, 1) - dt.timedelta(days=1) if m < 12 else dt.date(2025, 12, 31)).isoformat())
       for m, t0 in zip(range(1, 13), ["2024-12-12", "2025-01-12", "2025-02-09", "2025-03-12", "2025-04-11", "2025-05-12", "2025-06-11", "2025-07-12",
                                       "2025-08-12", "2025-09-11", "2025-10-12", "2025-11-11"])]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24")]  # = tools/p42/tk863/t60_report.py WIN
FWD = ("fwd", "2026-11-05", "2026-11-25", "2026-12-31")
FWD_D = "2026-12-03"
BASES = [("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n")]
VERDICT_BASES = ("K0", "K5N")
CELLS = [f"f{fp}s{s}t{t}" for fp in (30, 50) for s in (15, 20, 25) for t in ("06", "24")]
YEARS = {"2025": ("2025-01-01", "2025-12-31", "2025-06-30", ("H1", "H2")), "2026": ("2026-01-01", None, "2026-06-30", ("A1", "A2"))}
RNG = np.random.default_rng(918)
NB = 4000


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def dstr(x):
    return dt.datetime.fromtimestamp(x / 1000, dt.timezone.utc).strftime("%Y-%m-%d")


def load(run, cell):
    """{year: {key: row}} for one engine cell over all windows."""
    out = {"2025": {}, "2026": {}}
    for y, wins in (("2025", W25), ("2026", W26 + [FWD])):
        for w, t0, lo, hi in wins:
            d = f"{run}/fwd/{cell}" if w == "fwd" else f"{run}/hist/{w}/{cell}"
            b = ms(t0)
            for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                ent = b + int(r["entry_ms"])
                day = dstr(ent)
                if not lo <= day <= hi:
                    continue
                if w == "fwd" and day > FWD_D and r["kind"] == "forced":
                    continue
                k = (w, r["sym"], int(r["sig_ms"]))
                out[y][k] = dict(w=w, sym=r["sym"], sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), kind=r["kind"], takes=int(r["takes"]),
                                 usd=float(r["net"]) * K)
    return out


def span(y, rows_list):
    lo, hi = YEARS[y][0], YEARS[y][1]
    d0 = ms(lo) // DAY
    d1 = max(x["ext"] for rows in rows_list for x in rows) // DAY
    if hi:
        d1 = max(d1, ms(hi) // DAY)
    return d0, d1


def daily(rows, d0, d1):
    v = np.zeros(d1 - d0 + 1)
    for x in rows:
        v[x["ext"] // DAY - d0] += x["usd"]
    return v


def curve(v):
    eq = np.cumsum(v)
    peak = np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:]
    dd = float((peak - eq).max())
    hi, last, gaps = 0.0, -1, []
    for i, e in enumerate(eq):
        if e > hi + 1e-9:
            gaps.append(i - last)
            hi, last = e, i
    tail = len(eq) - 1 - last
    g = gaps + [tail]
    sh = float(v.mean() / v.std(ddof=1) * math.sqrt(365)) if v.std() > 0 else 0.0
    return dict(dd=dd, gmax=max(g), gmean=float(np.mean(g)), gp90=float(np.percentile(g, 90)), tail=tail, sh=sh, tot=float(v.sum()))


def classes(rows):
    w = [x["usd"] for x in rows if x["kind"] != "stop" and x["usd"] > 0]
    lo = [x["usd"] for x in rows if x["kind"] != "stop" and x["usd"] <= 0]
    st = [x["usd"] for x in rows if x["kind"] == "stop"]
    return (len(w), sum(w)), (len(lo), sum(lo)), (len(st), sum(st))


def boot(v, q):
    n = len(v)
    b = math.ceil(n ** (1 / 3))
    st = RNG.integers(0, n - b + 1, (NB, math.ceil(n / b)))
    idx = (st[:, :, None] + np.arange(b)).reshape(NB, -1)[:, :n]
    s = v[idx].sum(axis=1)
    return [float(x) for x in np.percentile(s, q)]


def p1(rows):
    free, tot, n = -1, 0.0, 0
    for x in sorted(rows, key=lambda x: x["ent"]):
        if x["ent"] >= free:
            free, tot, n = x["ext"], tot + x["usd"], n + 1
    return n, tot


def half(y, x):
    return YEARS[y][3][0] if dstr(x["ext"]) <= YEARS[y][2] else YEARS[y][3][1]


def pairs(B, C):
    """per base trade key: (base row or None, cell row or None)."""
    return [(B.get(k), C.get(k)) for k in sorted(set(B) | set(C))]


def alt_index(pkl):
    if not pkl or not os.path.exists(pkl):
        return None
    cl = pickle.load(open(pkl, "rb"))
    syms = sorted(cl)
    allh = sorted({h for s in syms for h in cl[s]})
    h0, H = allh[0], allh[-1] - allh[0] + 1
    M = np.full((len(syms), H), np.nan, np.float32)
    for i, s in enumerate(syms):
        for h, v in cl[s].items():
            M[i, h - h0] = v
    memo = {}

    def f24(sig_abs):
        h = sig_abs // 3_600_000 + 1
        if h not in memo:
            i, j = h - h0, h + 24 - h0
            if i < 0 or j >= H:
                memo[h] = float("nan")
            else:
                r = M[:, j] / M[:, i] - 1
                r = r[np.isfinite(r)]
                memo[h] = float(np.median(r)) if len(r) > 50 else float("nan")
        return memo[h]
    return f24


def main(run, out, pkl=None):
    os.makedirs(out, exist_ok=True)
    f24 = alt_index(pkl)
    data = {}
    for b, cb in BASES:
        data[(b, "base")] = load(run, cb)
        for c in CELLS:
            data[(b, c)] = load(run, cb + c)
    res = {}
    T = ["# TK-918 stage 1 — far take with a drawdown fix, all cells (money = engine net × 3, 1 500 $ position; % of 500 $ margin)\n",
         "| base | year | cell | n | Σ $ | ΔΣ $ | ΔΣ 95 % [lo; hi] | ΔΣ 99,8 % [lo; hi] | halves Δ | Sharpe | dd $ (% margin) | dd / base | re-high max / mean / p90 / tail d | wins n·Σ | losses n·Σ | stops n·Σ | far hits · new stops · reach % | months Δ + / − | p = 1 Δ (model) | rule |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    MON = ["# TK-918 — months (exit month): base Σ $ and Δ $ of every cell\n"]
    for b, cb in BASES:
        for y in ("2025", "2026"):
            B = data[(b, "base")][y]
            allrows = [list(B.values())] + [list(data[(b, c)][y].values()) for c in CELLS]
            d0, d1 = span(y, allrows)
            vb = daily(B.values(), d0, d1)
            mb = curve(vb)
            hb = defaultdict(float)
            monb = defaultdict(float)
            for x in B.values():
                hb[half(y, x)] += x["usd"]
                monb[dstr(x["ext"])[:7]] += x["usd"]
            wb_, lb_, sb_ = classes(B.values())
            pb = p1(B.values())
            res[(b, y, "base")] = dict(m=mb, n=len(B), mon=monb)
            T.append(f"| {b} | {y} | base | {len(B)} | {mb['tot']:+.1f} | – | – | – | {' / '.join(f'{h} {hb[h]:+.0f}' for h in YEARS[y][3])} | {mb['sh']:.2f} | "
                     f"{mb['dd']:.1f} ({mb['dd'] / MARGIN * 100:.0f} %) | 1,00 | {mb['gmax']} / {mb['gmean']:.1f} / {mb['gp90']:.0f} / {mb['tail']} | "
                     f"{wb_[0]}·{wb_[1]:+.0f} | {lb_[0]}·{lb_[1]:+.0f} | {sb_[0]}·{sb_[1]:+.0f} | – | – | p = 1: n {pb[0]}, Σ {pb[1]:+.0f} | – |")
            months = sorted(set(monb) | {dstr(x["ext"])[:7] for rows in allrows for x in rows})
            MON.append(f"\n## {b} {y}\n\n| cell | " + " | ".join(m[2:] for m in months) + " | + / − |\n|---|" + "---|" * (len(months) + 1))
            MON.append("| base Σ | " + " | ".join(f"{monb.get(m, 0):+.0f}" for m in months) + " | – |")
            for c in CELLS:
                C = data[(b, c)][y]
                vc = daily(C.values(), d0, d1)
                mc = curve(vc)
                dv = vc - vb
                ci = boot(dv, [2.5, 97.5, 0.1, 99.9])
                hc = defaultdict(float)
                monc = defaultdict(float)
                for x in C.values():
                    hc[half(y, x)] += x["usd"]
                    monc[dstr(x["ext"])[:7]] += x["usd"]
                hd = {h: hc[h] - hb[h] for h in YEARS[y][3]}
                hits = ns = 0
                for xb, xc in pairs(B, C):
                    if xb and xc:
                        hits += xc["takes"] > xb["takes"]
                        ns += xc["kind"] == "stop" and xb["kind"] != "stop"
                md = {m: monc.get(m, 0) - monb.get(m, 0) for m in months}
                mp = sum(1 for v in md.values() if v > 0.005)
                mn = sum(1 for v in md.values() if v < -0.005)
                w_, l_, s_ = classes(C.values())
                pc = p1(C.values())
                ddr = mc["dd"] / mb["dd"]
                ok = all(v > 0 for v in hd.values()) and ddr <= 1.2 + 1e-9
                res[(b, y, c)] = dict(m=mc, d=mc["tot"] - mb["tot"], hd=hd, ci=ci, ddr=ddr, ok=ok, mon=md, hits=hits, ns=ns)
                T.append(f"| {b} | {y} | {c} | {len(C)} | {mc['tot']:+.1f} | {mc['tot'] - mb['tot']:+.1f} | [{ci[0]:+.0f}; {ci[1]:+.0f}] | [{ci[2]:+.0f}; {ci[3]:+.0f}] | "
                         f"{' / '.join(f'{h} {v:+.0f}' for h, v in hd.items())} | {mc['sh']:.2f} | {mc['dd']:.1f} ({mc['dd'] / MARGIN * 100:.0f} %) | {ddr:.2f} | "
                         f"{mc['gmax']} / {mc['gmean']:.1f} / {mc['gp90']:.0f} / {mc['tail']} | {w_[0]}·{w_[1]:+.0f} | {l_[0]}·{l_[1]:+.0f} | {s_[0]}·{s_[1]:+.0f} | "
                         f"{hits} · {ns} · {100 * hits / max(hits + ns, 1):.1f} | {mp} / {mn} | {pc[1] - pb[1]:+.0f} (n {pc[0]} vs {pb[0]}) | {'pass' if ok else 'fail'} |")
                MON.append(f"| {c} | " + " | ".join(f"{md[m]:+.0f}" for m in months) + f" | {mp} / {mn} |")
    # verdict table
    V = ["# TK-918 stage 1 — the rule per cell (both years: ΔΣ > 0 in each half AND dd ≤ 1,2 × base)\n",
         "| cell | " + " | ".join(f"{b} 2025 · 2026" for b, _ in BASES) + " | pass on K0 and K5N |", "|---|" + "---|" * (len(BASES) + 1)]
    passed = []
    for c in CELLS:
        cells = []
        okb = {}
        for b, _ in BASES:
            r25, r26 = res[(b, "2025", c)], res[(b, "2026", c)]
            okb[b] = r25["ok"] and r26["ok"]
            cells.append(f"{r25['d']:+.0f} ({r25['ddr']:.2f}) · {r26['d']:+.0f} ({r26['ddr']:.2f}) {'**pass**' if okb[b] else 'fail'}")
        both = all(okb[b] for b in VERDICT_BASES)
        if both:
            passed.append(c)
        V.append(f"| {c} | " + " | ".join(cells) + f" | {'**yes**' if both else 'no'} |")
    V.append("\nCell: ΔΣ $ (dd / base dd) per year. Passed on K0 and K5N: " + (", ".join(passed) if passed else "none"))
    # microscope: top cell per base = the passing cell with the best min-year ΔΣ; if none passes, the cell with the lowest worst-year dd ratio
    MI = ["# TK-918 — microscope of the top cell per base\n"]
    tops = {}
    for b, cb in BASES:
        ok = [c for c in CELLS if res[(b, "2025", c)]["ok"] and res[(b, "2026", c)]["ok"]]
        if ok:
            top = max(ok, key=lambda c: min(res[(b, "2025", c)]["d"], res[(b, "2026", c)]["d"]))
            why = "passing cell with the best worse-year ΔΣ"
        else:
            top = min(CELLS, key=lambda c: max(res[(b, "2025", c)]["ddr"], res[(b, "2026", c)]["ddr"]))
            why = "no cell passes — the cell with the lowest worse-year dd ratio"
        tops[b] = top
        MI.append(f"\n## {b} · {top} ({why})\n")
        TL = [f"# TK-918 — {b} · {top}: every changed trade (far hits, new stops, other changes), money net × 3\n",
              "| year | coin | entry (UTC) | base $ | base exit | cell $ | cell exit | Δ $ | far hit | new stop | f24 alt % |", "|---|---|---|---|---|---|---|---|---|---|---|"]
        for y in ("2025", "2026"):
            B, C = data[(b, "base")][y], data[(b, top)][y]
            rows = []
            for xb, xc in pairs(B, C):
                d = (xc["usd"] if xc else 0) - (xb["usd"] if xb else 0)
                x = xb or xc
                rows.append(dict(sym=x["sym"], ent=x["ent"], sig=x["sig"], d=d, b=xb, c=xc,
                                 hit=bool(xb and xc and xc["takes"] > xb["takes"]), ns=bool(xb and xc and xc["kind"] == "stop" and xb["kind"] != "stop"),
                                 f=f24(x["sig"]) if f24 else float("nan")))
            ds = sorted((r["d"] for r in rows), reverse=True)
            tot = sum(ds)
            coin = defaultdict(float)
            for r in rows:
                coin[r["sym"]] += r["d"]
            tc = sorted(coin.items(), key=lambda kv: -kv[1])
            hit = [r for r in rows if r["hit"]]
            nst = [r for r in rows if r["ns"]]
            ah = np.mean([r["d"] for r in hit]) if hit else 0
            an = np.mean([r["d"] for r in nst]) if nst else 0
            be = -an / (ah - an) if hit and nst and ah > an else float("nan")
            r_ = res[(b, y, top)]
            MI.append(f"### {y}: ΔΣ {tot:+.1f} $ [{r_['ci'][0]:+.0f}; {r_['ci'][1]:+.0f}], dd {r_['m']['dd']:.1f} vs base {res[(b, y, 'base')]['m']['dd']:.1f}, "
                      f"Sharpe {r_['m']['sh']:.2f} vs {res[(b, y, 'base')]['m']['sh']:.2f}\n")
            MI.append(f"- w/o top 3 / top 10 trades: {tot - sum(ds[:3]):+.1f} / {tot - sum(ds[:10]):+.1f}; w/o worst 10: {tot - sum(ds[-10:]):+.1f}")
            MI.append(f"- top 5 coins: " + ", ".join(f"{s[:-4]} {v:+.0f}" for s, v in tc[:5]) + f" (share of ΔΣ {100 * sum(v for _, v in tc[:5]) / tot if tot else float('nan'):.0f} %); "
                      f"w/o top 5 coins {tot - sum(v for _, v in tc[:5]):+.1f}; worst 3 coins: " + ", ".join(f"{s[:-4]} {v:+.0f}" for s, v in tc[-3:]))
            MI.append(f"- far hits {len(hit)}·{sum(r['d'] for r in hit):+.1f} (mean Δ {ah:+.1f}) · new stops {len(nst)}·{sum(r['d'] for r in nst):+.1f} (mean Δ {an:+.1f}) · "
                      f"reach {100 * len(hit) / max(len(hit) + len(nst), 1):.1f} % vs break-even {100 * be:.1f} %")
            other = [r for r in rows if not r["hit"] and not r["ns"]]
            MI.append(f"- other changed trades {sum(1 for r in other if abs(r['d']) > 0.005)}·{sum(r['d'] for r in other):+.1f} (time exits / stop changes without a far take / vanished / extra)")
            if f24:
                fv = [r["f"] for r in rows if r["f"] == r["f"]]
                q1, q2 = np.percentile(fv, [100 / 3, 200 / 3])
                g = defaultdict(lambda: [0, 0.0])
                for r in rows:
                    k = "nan" if r["f"] != r["f"] else "down" if r["f"] < q1 else "up" if r["f"] >= q2 else "mid"
                    g[k][0] += 1
                    g[k][1] += r["d"]
                MI.append(f"- alt market 24 h after the signal (median of all contracts), terciles cut {100 * q1:+.2f} / {100 * q2:+.2f} %: "
                          + ", ".join(f"{k} {g[k][0]}·{g[k][1]:+.0f}" for k in ("down", "mid", "up", "nan") if g[k][0]))
            MI.append("- months Δ: " + ", ".join(f"{m[2:]} {v:+.0f}" for m, v in sorted(r_["mon"].items())) + "\n")
            for r in sorted(rows, key=lambda r: r["ent"]):
                if abs(r["d"]) <= 0.005:
                    continue
                xb, xc = r["b"], r["c"]
                TL.append(f"| {y} | {r['sym'][:-4]} | {dt.datetime.fromtimestamp(r['ent'] / 1000, dt.timezone.utc).strftime('%m-%d %H:%M')} | "
                          f"{xb['usd'] if xb else 0:+.1f} | {xb['kind'] if xb else 'extra'} | {xc['usd'] if xc else 0:+.1f} | {xc['kind'] if xc else 'gone'} | {r['d']:+.1f} | "
                          f"{'yes' if r['hit'] else ''} | {'yes' if r['ns'] else ''} | {100 * r['f']:+.2f} |")
        open(f"{out}/trades-{b}-{top}.md", "w").write("\n".join(TL) + "\n")
    open(f"{out}/cells.md", "w").write("\n".join(T) + "\n")
    open(f"{out}/rule.md", "w").write("\n".join(V) + "\n")
    open(f"{out}/months.md", "w").write("\n".join(MON) + "\n")
    open(f"{out}/micro.md", "w").write("\n".join(MI) + "\n")
    print("\n".join(V))
    print("tops", tops)


if __name__ == "__main__":
    main(*sys.argv[1:4])
