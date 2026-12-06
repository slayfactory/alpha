#!/usr/bin/env python3
"""TK-914: microscope of three dead exit ideas on K0N / K5N, 2025 + 2026 — trade by trade, split by the spot / NATR / hour / coin axes.

  python3 micro.py <tk911 tickf.csv> <engine run root /data/tk914/run> <h3.csv> <out dir>

Ideas (Δ = cell − base per base trade, money = engine net × 5, 500 $ margin, lev 5, p = 3):
  timer  — no-touch timer tu 5 / 10 / 20 min (TK-882; engine cells <base>u05 / u10 / u20)
  h3     — no-progress exit, МПП_60s < 0,3 engine NATR → market exit at 60 s (TK-871 H3; tape replay h3tape.py)
  far    — far take «hold» X 10 / 20 NATR on 50 % of the lot, no return exit on it, 24 h (TK-865 H family, L-710; cells <base>h10 / h20)
Class of a base trade: stop (base kind stop) · win (pnl > 0) · loss (other). Outcome of a cell trade: kind of the cell row (far: takes = the far take was reached,
stop = the far part was stopped, exit = 24 h time). Axes (all known at the signal except sp2): grp = X no spot pair (not listed) / P perp-heavy (R < 0,192) / M /
S spot-heavy (R ≥ 0,257) / U (listed, no ratio) — the TK-911 frozen 24 h cuts; lvl = spot level within 25 bp (Y / N / — no spot); sp2 = which market broke L first
after the entry (post-entry, descriptive only); natr = engine NATR tercile, cuts frozen on K0N 2025; hour = signal hour GMT+4, 4-h blocks.
Writes <out>/rows.csv (every base trade × idea cell with Δ and the axes), <out>/subgroups.md, <out>/trades-<idea>.md.
"""
import csv
import datetime as dt
import os
import sys
from collections import defaultdict

import numpy as np

BASES = [("K0N", "cn"), ("K5N", "c5n")]
CELLS = {"timer": ["u05", "u10", "u20"], "h3": ["h3"], "far": ["h10", "h20"]}
MAIN = {"timer": "u10", "h3": "h3", "far": "h10"}
EPS = 0.005


def grp(r):
    if r["listed"] != "1":
        return "X"
    try:
        v = float(r["sp12_24h"])
    except ValueError:
        return "U"
    if v != v:
        return "U"
    return "P" if v < 0.192 else "S" if v >= 0.257 else "M"


def hour(r):
    h = (int(r["sig_abs"]) // 3_600_000 + 4) % 24
    return f"{h // 4 * 4:02d}–{h // 4 * 4 + 4:02d}"


def load_cell(run, w, cell):
    d = f"{run}/fwd/{cell}" if w == "fwd" else f"{run}/hist/{w}/{cell}"
    return {(x["sym"], int(x["sig_min"])): (float(x["net"]) * 5, x["kind"], float(x["funding"]) * 5) for x in csv.DictReader(open(f"{d}/short-trades.csv"))}


def main(tickf, run, h3p, out):
    os.makedirs(out, exist_ok=True)
    T = list(csv.DictReader(open(tickf)))
    H3 = {r["key"]: r for r in csv.DictReader(open(h3p))}
    nat = sorted(float(r["natr"]) for r in T if r["year"] == "2025" and r["cell"] == "cn")
    c1, c2 = nat[len(nat) // 3], nat[2 * len(nat) // 3]
    memo = {}
    rows = []
    miss = defaultdict(int)
    for r in T:
        b = "K0N" if r["cell"] == "cn" else "K5N"
        k = (r["sym"], int(r["sig_min"]))
        pnl = float(r["pnl"])
        cls = "stop" if r["kind"] == "stop" else "win" if pnl > 0 else "loss"
        nt = float(r["natr"])
        ax = dict(grp=grp(r), lvl="—" if r["sp25"] == "" else "Y" if r["sp25"] == "1" else "N", sp2=r["sp2"] or "—",
                  natr="low" if nt < c1 else "mid" if nt < c2 else "high", hour=hour(r))
        base = dict(year=r["year"], base=b, w=r["w"], sym=r["sym"], day=r["day"], sig_min=r["sig_min"], pnl=pnl, kind=r["kind"], cls=cls,
                    natr_pct=nt * 100, mpp=float(r["mfe_tr"]) * 100, mpu=float(r["mae_tr"]) * 100, mpp4n=float(r["mfe4"]) / nt if nt else float("nan"), **ax)
        for idea, cells in CELLS.items():
            for c in cells:
                if idea == "h3":
                    h = H3.get(f"{r['w']}|{r['cell']}|{r['sym']}|{r['sig_min']}")
                    if h is None:
                        miss["h3"] += 1
                        continue
                    key = (r["w"], r["cell"])
                    if key not in memo:
                        memo[key] = load_cell(run, r["w"], r["cell"])
                    fund = memo[key][k][2]
                    # fired: all lots closed by 60 s → no funding; the tape residual (engine − tape − funding, ≤ cents) kept
                    ck = "h3" if h["h3"] == "1" else r["kind"]
                    cp = float(h["h3_net"]) + (pnl - float(h["base_net"]) - fund) if h["h3"] == "1" else pnl
                else:
                    key = (r["w"], r["cell"] + c)
                    if key not in memo:
                        memo[key] = load_cell(run, r["w"], r["cell"] + c)
                    v = memo[key].get(k)
                    if v is None:  # slot effect (p = 3): the cell never took this base trade
                        miss[c] += 1
                        v = (0.0, "gone", 0.0)
                    cp, ck, _ = v
                rows.append(dict(base, idea=idea, cell=c, cpnl=cp, ckind=ck, d=cp - pnl))
    # slot effects: cell trades on owned days that the base does not have
    own = defaultdict(lambda: ["9999", "0000"])
    have = defaultdict(set)
    for r in T:
        o = own[(r["w"], r["cell"])]
        o[0], o[1] = min(o[0], r["day"]), max(o[1], r["day"])
    for (w, cb) in own:
        have[(w, cb)] = set(load_cell(run, w, cb))  # every trade of the base engine file (window overlaps excluded the same way)
    t0 = {r["w"]: r["t0"] for r in T}
    ext = defaultdict(lambda: [0, 0.0])
    for (w, cb), (lo, hi) in own.items():
        b = "K0N" if cb == "cn" else "K5N"
        y = "2025" if lo < "2025-12-12" else "2026"
        for idea, cells in CELLS.items():
            if idea == "h3":
                continue
            for c in cells:
                d = f"{run}/fwd/{cb + c}" if w == "fwd" else f"{run}/hist/{w}/{cb + c}"
                for x in csv.DictReader(open(f"{d}/short-trades.csv")):
                    day = (dt.date.fromisoformat(t0[w]) + dt.timedelta(days=int(x["entry_day"]))).isoformat()
                    if lo <= day <= hi and (x["sym"], int(x["sig_min"])) not in have[(w, cb)]:
                        e = ext[(idea, c, b, y)]
                        e[0] += 1
                        e[1] += float(x["net"]) * 5
    with open(f"{out}/extra.csv", "w") as f:
        f.write("idea,cell,base,year,n,usd\n")
        for k, v in sorted(ext.items()):
            f.write(",".join(k) + f",{v[0]},{v[1]:.2f}\n")
    print("extra cell trades (slot effects):", {k: (v[0], round(v[1], 1)) for k, v in sorted(ext.items())})
    cols = list(rows[0].keys())
    with open(f"{out}/rows.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, cols)
        wr.writeheader()
        wr.writerows(rows)
    print("rows", len(rows), "missing in cells", dict(miss), "natr cuts %", round(c1 * 100, 3), round(c2 * 100, 3))
    report(rows, out, c1, c2)


def f1(x):
    return f"{x:+.1f}"


def agg(rs):
    """Σ Δ and its parts over the trades the cell changed."""
    a = [r for r in rs if abs(r["d"]) > EPS]
    s = [r for r in a if r["cls"] == "stop"]
    wn = [r for r in a if r["cls"] == "win"]
    lo = [r for r in a if r["cls"] == "loss"]
    ds = sorted(r["d"] for r in a)
    tot = sum(ds)
    ft = [r for r in a if r["ckind"] == "takes" and r["kind"] != "takes"]
    ns_ = [r for r in a if r["ckind"] == "stop" and r["kind"] != "stop"]
    return dict(nft=len(ft), sft=sum(r["d"] for r in ft), nns=len(ns_), sns=sum(r["d"] for r in ns_), n=len(rs), na=len(a), tot=tot, ns=len(s), ss=sum(r["d"] for r in s), nw=len(wn), sw=sum(r["d"] for r in wn), nl=len(lo), sl=sum(r["d"] for r in lo),
                wot=tot - sum(ds[-3:]) if len(ds) >= 3 else float("nan"), wow=tot - sum(ds[:3]) if len(ds) >= 3 else float("nan"),
                top=ds[-3:][::-1], worst=ds[:3])


def report(rows, out, c1, c2):
    by = defaultdict(list)
    for r in rows:
        by[(r["idea"], r["cell"], r["base"], r["year"])].append(r)
    L = [f"# TK-914 subgroups (Δ = cell − base, $ at 500 $ margin, lev 5; NATR cuts {c1 * 100:.3f} / {c2 * 100:.3f} % frozen on K0N 2025)\n"]
    L.append("Columns per year: n trades · changed · ΣΔ $ · saved stops n·Σ · winners n·Σ · non-stop losses n·Σ · ΣΔ w/o top 3 · ΣΔ w/o worst 3.\n")
    cand = []
    for idea, cells in CELLS.items():
        for c in cells:
            L.append(f"\n## {idea} · {c}\n")
            for b, _ in BASES:
                L.append(f"\n### {b}\n\n| axis | value | 2025 n · ch · ΣΔ | stops n·Σ | wins n·Σ | losses n·Σ | w/o top3 · w/o worst3 | 2026 n · ch · ΣΔ | stops n·Σ | wins n·Σ | losses n·Σ | w/o top3 · w/o worst3 | both years > 0 |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
                for axis in ["all", "grp", "lvl", "sp2", "natr", "hour"]:
                    vals = ["all"] if axis == "all" else sorted({r[axis] for r in rows})
                    for v in vals:
                        cellr = []
                        for y in ("2025", "2026"):
                            rs = [r for r in by[(idea, c, b, y)] if axis == "all" or r[axis] == v]
                            cellr.append(agg(rs))
                        a, z = cellr
                        ok = a["tot"] > EPS and z["tot"] > EPS
                        rob = ok and a["wot"] > 0 and z["wot"] > 0
                        if ok and axis != "all":
                            cand.append((idea, c, b, axis, v, a, z, rob))
                        L.append(f"| {axis} | {v} | {a['n']} · {a['na']} · {f1(a['tot'])} | {a['ns']}·{f1(a['ss'])} | {a['nw']}·{f1(a['sw'])} | {a['nl']}·{f1(a['sl'])} | {f1(a['wot'])} · {f1(a['wow'])} | "
                                 f"{z['n']} · {z['na']} · {f1(z['tot'])} | {z['ns']}·{f1(z['ss'])} | {z['nw']}·{f1(z['sw'])} | {z['nl']}·{f1(z['sl'])} | {f1(z['wot'])} · {f1(z['wow'])} | {a['nft']}·{f1(a['sft'])} / {a['nns']}·{f1(a['sns'])} | {z['nft']}·{f1(z['sft'])} / {z['nns']}·{f1(z['sns'])} | {'**yes**' if rob else 'yes (rests on top 3)' if ok else ''} |")
                # coins with a change in both years
                cc = defaultdict(lambda: [0.0, 0.0, 0, 0])
                for y, i in (("2025", 0), ("2026", 1)):
                    for r in by[(idea, c, b, y)]:
                        if abs(r["d"]) > EPS:
                            cc[r["sym"]][i] += r["d"]
                            cc[r["sym"]][i + 2] += 1
                both = sorted(((s, v) for s, v in cc.items() if v[2] and v[3]), key=lambda x: -(x[1][0] + x[1][1]))
                pos = [s for s, v in both if v[0] > 0 and v[1] > 0]
                L.append(f"\nCoins changed in both years: {len(both)}; ΔΣ > 0 in both: {len(pos)} ({', '.join(f'{s} {cc[s][0]:+.0f}/{cc[s][1]:+.0f}' for s in pos[:12])})\n")
    L.append("\n## Subgroups with ΣΔ > 0 in both years (per base; «найдено на этих данных»)\n\n| idea · cell | base | axis = value | 2025 ΣΔ (ch) | 2026 ΣΔ (ch) | w/o top 3 2025 / 2026 | stops saved / winners cut 2025 | 2026 | robust |\n|---|---|---|---|---|---|---|---|---|")
    for idea, c, b, axis, v, a, z, rob in cand:
        L.append(f"| {idea} · {c} | {b} | {axis} = {v} | {f1(a['tot'])} ({a['na']}) | {f1(z['tot'])} ({z['na']}) | {f1(a['wot'])} / {f1(z['wot'])} | {a['ns']}·{f1(a['ss'])} / {a['nw']}·{f1(a['sw'])} | {z['ns']}·{f1(z['ss'])} / {z['nw']}·{f1(z['sw'])} | {'yes' if rob else 'no'} |")
    open(f"{out}/subgroups.md", "w").write("\n".join(L) + "\n")
    for idea in CELLS:
        c = MAIN[idea]
        M = [f"# TK-914 {idea} · cell {c}: every changed trade (Δ = cell − base $, 500 $ margin, lev 5; МПП / МПУ = max favourable / adverse inside the base trade, % of entry; МПП4 = 4 h, NATR)\n"]
        for b, _ in BASES:
            for y in ("2025", "2026"):
                rs = sorted((r for r in by[(idea, c, b, y)] if abs(r["d"]) > EPS), key=lambda r: (r["cls"], -r["d"]))
                M.append(f"\n## {b} {y} — {len(rs)} changed, ΣΔ {sum(r['d'] for r in rs):+.1f} $\n\n| class | coin | date | base $ | exit | cell $ | cell exit | Δ $ | МПП % | МПУ % | МПП4 NATR | grp | lvl | sp2 | NATR % | hour |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
                for r in rs:
                    M.append(f"| {r['cls']} | {r['sym'][:-4]} | {r['day'][5:]} | {r['pnl']:+.1f} | {r['kind']} | {r['cpnl']:+.1f} | {r['ckind']} | {r['d']:+.1f} | {r['mpp']:.2f} | {r['mpu']:.2f} | {r['mpp4n']:.1f} | {r['grp']} | {r['lvl']} | {r['sp2']} | {r['natr_pct']:.2f} | {r['hour']} |")
        open(f"{out}/trades-{idea}.md", "w").write("\n".join(M) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
