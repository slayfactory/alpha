#!/usr/bin/env python3
"""TK-915 (prereg PS-1190): wider take (ladder top t_high 7,5 / 10 / 15 NATR) ONLY on flagged trades — X (no spot pair), SL (spot level within 25 bp, TK-911 sp25), X ∪ SL.

  python3 far.py <tk912 code dir> <rows-2025.csv> <rows-2026.csv> <ratio.csv> <tk908 trades.csv> <tk911 joined.csv> <out dir>

Reuses the TK-912 engine cells t75 / t10 / t15 (t_high on all trades) and the TK-912 loader / stats (h19.py). Splice = base trades with every flagged trade replaced by its
wide-cell row (same signal key); any trade of the same coin entering while a replaced trade's longer hold is open is dropped (processed in entry order).
"""
import csv
import math
import os
import sys

import numpy as np

sys.path.insert(0, sys.argv[1])
import h19 as H  # noqa: E402

BASES = ["K0N", "K5N"]
YEARS = ["2025", "2026"]
TH = [("7,5", "t75"), ("10", "t10"), ("15", "t15")]
FLAGS = ["X", "SL", "X ∪ SL"]
NB = 2000


def flagf(name):
    if name == "X":
        return lambda r: r["g"] == "X"
    if name == "SL":
        return lambda r: r["sl"] == 1
    return lambda r: r["g"] == "X" or r["sl"] == 1


def splice(base, wk, pred, one=False):
    """base sorted by ent; wk = key -> wide row. one=True: p = 1 (an extended hold blocks every coin)."""
    out, busy, info = [], {}, dict(missing=0, dropped=0, dropped_pnl=0.0, repl=0, ext_coins=set())
    for r in base:
        c = "*" if one else r["sym"]
        if busy.get((r["w"], c), -1) >= r["ent"]:
            info["dropped"] += 1
            info["dropped_pnl"] += r["pnl"]
            continue
        if pred(r):
            n = wk.get(r["key"])
            if n is None:
                info["missing"] += 1
                out.append(r)
                continue
            out.append(dict(n, g=r["g"], sl=r["sl"], base_pnl=r["pnl"], base_kind=r["kind"], base_ext=r["ext"]))
            info["repl"] += 1
            if n["ext"] > r["ext"]:
                busy[(r["w"], c)] = max(busy.get((r["w"], c), -1), n["ext"])
                info["ext_coins"].add((r["w"], r["sym"]))
        else:
            out.append(r)
    return out, info


def maxconc(rows):
    ev = sorted([(r["ent"], 1) for r in rows] + [(r["ext"], -1) for r in rows])
    c = mx = 0
    for _, d in ev:
        c += d
        mx = max(mx, c)
    return mx


def boot(cell, base, year, rng):
    a, b = H.SPAN[year]
    d = H.daily(cell, a, b) - H.daily(base, a, b)
    n = len(d)
    L = math.ceil(n ** (1 / 3))
    k = math.ceil(n / L)
    st = rng.integers(0, n - L + 1, size=(NB, k))
    idx = (st[:, :, None] + np.arange(L)[None, None, :]).reshape(NB, -1)[:, :n]
    s = d[idx].sum(axis=1)
    return np.percentile(s, 5), np.percentile(s, 95)


def main():
    code, p25, p26, ratio, t908, joined, outd = sys.argv[1:8]
    rows, miss = H.load([p25, p26], ratio, t908)
    SLm = {}
    for r in csv.DictReader(open(joined)):
        SLm[(r["w"], r["cell"], r["sym"], int(r["sig_min"]))] = 1 if r["sp25"] == "1" else 0
    nosl = 0
    for (y, b, c), rs in rows.items():
        for r in rs:
            k = (r["w"], H.CELLN[b], r["sym"], r["sig"] // 60000)
            r["sl"] = SLm.get(k, 0)
            if c == "none" and k not in SLm:
                nosl += 1
        rs.sort(key=lambda r: (r["ent"], r["sym"]))
    os.makedirs(outd, exist_ok=True)
    f1, f0, fsh = H.f1, H.f0, H.fsh
    o, tl, mo = [], [], []
    o.append(f"# TK-915 wider take on flagged trades (PS-1190) — найдено на этих данных (both years partly seen)\n\nMissing joins: TK-912 {dict(miss) or 'none'}; base rows without a TK-911 joined row {nosl}.\n")
    o.append("## Flag sets (base trades: n · Σ $ · stops)\n\n| base · year | X | SL | X ∪ SL | rest |\n|---|---|---|---|---|")
    for b in BASES:
        for y in YEARS:
            base = rows[(y, b, "none")]
            cs = []
            for fl in FLAGS + ["rest"]:
                p = flagf("X ∪ SL") if fl == "rest" else flagf(fl)
                g = [r for r in base if (not p(r)) == (fl == "rest")]
                cs.append(f"{len(g)} · {f1(sum(r['pnl'] for r in g))} · {sum(r['kind'] == 'stop' for r in g)}")
            o.append(f"| {b} · {y} | " + " | ".join(cs) + " |")
    gl = []
    for b in BASES:
        for y in YEARS:
            base = rows[(y, b, "none")]
            c5, inf5 = splice(base, {r["key"]: r for r in rows[(y, b, "t5")]}, flagf("X ∪ SL"))
            same = len(c5) == len(base) and all(abs(a["pnl"] - z["pnl"]) < 1e-9 and a["kind"] == z["kind"] and a["ext"] == z["ext"] for a, z in zip(c5, base))
            gl.append(f"{b} {y} {'PASS' if same else 'FAIL'} (missing {inf5['missing']}, dropped {inf5['dropped']})")
    o.append("\nGate: X ∪ SL spliced from the t_high 5 cell = base trade by trade — " + "; ".join(gl) + ".\n")
    rng = np.random.default_rng(915)
    R = {}
    o.append("\n## Cells (rule PS-1190: ΔΣ > 0 in 2025 AND 2026, stops ≤ base + 2 each year)\n")
    for b in BASES:
        for y in YEARS:
            base = rows[(y, b, "none")]
            p1 = rows.get((y, b, "p"))
            if p1:
                p1 = sorted(p1, key=lambda r: (r["ent"], r["sym"]))
            s0 = H.stat(base, y)
            o.append(f"\n### {b} · {y}\n")
            o.append("| cell | trades | winrate % | Σ $ (% of 500 $) | ΔΣ [90 % day bootstrap] | Sharpe | dd $ (%) | longest gap d | stops n (Δ) | changed: better · worse | Δ w/o top 3 | placebo P | p = 1 Σ $ (approx) | splice: missing · dropped $ · max open |")
            o.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            p1b = f1(sum(r["pnl"] for r in p1)) if p1 else "–"
            o.append(f"| base | {s0['n']} | {s0['wr']:.1f} | {f1(s0['tot'])} ({f1(s0['tot'] / 5)} %) | – | {fsh(s0['sh'])} | {f0(s0['dd'])} ({f0(s0['dd'] / 5)} %) | {s0['gap']:.0f} | {s0['ns']} | – | – | – | {p1b} | – |")
            for th, suf in TH:
                wc = rows.get((y, b, suf))
                wk = {r["key"]: r for r in wc}
                for fl in FLAGS:
                    pred = flagf(fl)
                    cell, info = splice(base, wk, pred)
                    s = H.stat(cell, y)
                    d = s["tot"] - s0["tot"]
                    lo, hi = boot(cell, base, y, rng)
                    ch = [r for r in cell if "base_pnl" in r and abs(r["pnl"] - r["base_pnl"]) > 1e-9]
                    ch.sort(key=lambda r: r["pnl"] - r["base_pnl"], reverse=True)
                    up = [r for r in ch if r["pnl"] > r["base_pnl"]]
                    dn = [r for r in ch if r["pnl"] < r["base_pnl"]]
                    top3 = sum(r["pnl"] - r["base_pnl"] for r in ch[:3])
                    # placebo: same t_high on a random set of the same size
                    nfl = sum(pred(r) for r in base)
                    keys = np.array([i for i in range(len(base))])
                    rd = []
                    for _ in range(NB):
                        pick = set(rng.choice(keys, nfl, replace=False).tolist())
                        ids = {id(base[i]) for i in pick}
                        c2, _ = splice(base, wk, lambda r, ids=ids: id(r) in ids)
                        rd.append(sum(r["pnl"] for r in c2) - s0["tot"])
                    pl = float(np.mean(np.array(rd) >= d))
                    p1s = "–"
                    if p1:
                        c1, _ = splice(p1, wk, pred, one=True)
                        p1s = f1(sum(r["pnl"] for r in c1))
                    wks = {r["key"] for r in base}
                    adds = [r for r in wc if r["key"] not in wks and (r["w"], r["sym"]) in info["ext_coins"]]
                    nm = f"{fl} t_high {th}"
                    R[(b, y, nm)] = dict(d=d, ds=s["ns"] - s0["ns"], s=s)
                    o.append(f"| {nm} | {s['n']} | {s['wr']:.1f} | {f1(s['tot'])} ({f1(s['tot'] / 5)} %) | **{f1(d)}** [{f1(lo)}; {f1(hi)}] | {fsh(s['sh'])} | {f0(s['dd'])} ({f0(s['dd'] / 5)} %) | "
                             f"{s['gap']:.0f} | {s['ns']} ({s['ns'] - s0['ns']:+d}) | {len(up)} · {f1(sum(r['pnl'] - r['base_pnl'] for r in up))} / {len(dn)} · {f1(sum(r['pnl'] - r['base_pnl'] for r in dn))} | "
                             f"{f1(d - top3)} | {pl:.3f} | {p1s} | {info['missing']} · {info['dropped']} tr {f1(info['dropped_pnl'])} · {maxconc(cell)} (adds not made {len(adds)} · {f1(sum(r['pnl'] for r in adds))}) |")
                    # trade list
                    tl.append(f"\n### {b} · {y} · {nm}: {len(ch)} flagged trades changed, Δ {f1(d)} $ (top 3 {f1(top3)}, without them {f1(d - top3)})\n")
                    tl.append("| # | coin | entry date | flag | $ before | $ after | Δ $ | exit before → after | stop |\n|---|---|---|---|---|---|---|---|---|")
                    for i, r in enumerate(ch, 1):
                        st = "stop" if r["kind"] == "stop" else ("was stop" if r["base_kind"] == "stop" else "")
                        tl.append(f"| {i} | {r['sym'].replace('USDT', '')} | {H.ddmm(r['ent'])} | {'X' if r['g'] == 'X' else 'SL'} | {f1(r['base_pnl'])} | {f1(r['pnl'])} | {f1(r['pnl'] - r['base_pnl'])} | {r['base_kind']} → {r['kind']} | {st} |")
                    R[(b, y, nm)]["cell"] = cell
                    R[(b, y, nm)]["top"] = ch[:3]
    # verdict table
    o.append("\n## Verdict (PS-1190)\n\n| cell | K0N 2025 ΔΣ · Δstops | K0N 2026 | K5N 2025 | K5N 2026 | holds K0N / K5N |\n|---|---|---|---|---|---|")
    for th, _ in TH:
        for fl in FLAGS:
            nm = f"{fl} t_high {th}"
            parts, ok = [], []
            for b in BASES:
                okb = True
                for y in YEARS:
                    x = R[(b, y, nm)]
                    parts.append(f"{f1(x['d'])} · {x['ds']:+d}")
                    okb = okb and x["d"] > 0 and x["ds"] <= 2
                ok.append("yes" if okb else "no")
            o.append(f"| {nm} | " + " | ".join(parts) + f" | {ok[0]} / {ok[1]} |")
    # top 3 per cell
    o.append("\n## What the Δ rests on (top 3 changed trades per cell)\n")
    for k, x in R.items():
        o.append(f"- {k[0]} · {k[1]} · {k[2]}: " + "; ".join(f"{H.ddmm(r['ent'])} {r['sym'].replace('USDT', '')} {f1(r['base_pnl'])} → {f1(r['pnl'])} ({r['base_kind']} → {r['kind']})" for r in x["top"]))
    # months
    for b in BASES:
        for y in YEARS:
            base = rows[(y, b, "none")]
            mo.append(f"\n### {b} · {y} — Σ $ by month (base: trades · winrate % · Σ $ · % of 500 $ · stops; cells: Σ $ · stops)\n")
            names = [f"{fl} t_high {th}" for th, _ in TH for fl in FLAGS]
            mo.append("| month | base | " + " | ".join(names) + " |\n|---|---|" + "---|" * len(names))
            yy = int(y)
            for m in range(1, 13):
                lo = f"{y}-{m:02d}-01"
                if lo > H.SPAN[y][1]:
                    break
                import datetime as dt
                hi = min((dt.date(yy + (m == 12), m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat(), H.SPAN[y][1])
                bs = H.stat([r for r in base if lo <= r["day"] <= hi], y, lo, hi)
                cs = []
                for nm in names:
                    cr = [r for r in R[(b, y, nm)]["cell"] if lo <= r["day"] <= hi]
                    cs.append(f"{f1(sum(r['pnl'] for r in cr))} · {sum(r['kind'] == 'stop' for r in cr)}")
                mo.append(f"| {lo[:7]} | {bs['n']} · {bs['wr']:.0f} · {f1(bs['tot'])} · {f1(bs['tot'] / 5)} · {bs['ns']} | " + " | ".join(cs) + " |")
    open(f"{outd}/far.md", "w").write("\n".join(o) + "\n")
    open(f"{outd}/trades.md", "w").write("# TK-915 changed flagged trades, every cell (K0N / K5N × 2025 / 2026) — найдено на этих данных\n" + "\n".join(tl) + "\n")
    open(f"{outd}/months.md", "w").write("# TK-915 months, every cell\n" + "\n".join(mo) + "\n")
    print("done")


if __name__ == "__main__":
    main()
