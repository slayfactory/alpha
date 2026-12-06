#!/usr/bin/env python3
"""TK-912 (H19 leverage coin, prereg PS-1189): cells (a) alone, (b) + each bank lever, (c) × all lever combinations; months tables and the trade-by-trade microscope.

  python3 h19.py <out dir>/rows-2025.csv <out dir>/rows-2026.csv <out dir>/ratio.csv /data/tk908/trades.csv <out dir>

Groups by R = spot $ / futures $ over 24 h (TK-911 frozen cuts): P < 0,191973 ≤ M < 0,256855 ≤ S; X = no listed spot pair; U = listed, R undefined.
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; Sharpe = mean / std (ddof 1) of the daily P&L by entry day over the year × √365; dd and the longest gap
on the closed-trade curve sorted by exit (TK-903 `stats` / `gap`). Years: 2025 = 01.01–31.12.2025, 2026 = 01.01–04.12.2026.
"""
import collections
import csv
import datetime as dt
import itertools
import math
import os
import sys

import numpy as np

C1, C2 = 0.191973, 0.256855
SPAN = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
DAY = 86400000
CN = {"K0N": 0.8922, "K5N": 0.8986}       # score-neutral factor, frozen (TK-903 2026 A1; TK-904 used the same on 2025)
P5F = {"K0N": 1.0042, "K5N": 1.0000}     # P5 budget factor, frozen (TK-905 2026 A1)
BASES = ["K0N", "K5N"]
CELLN = {"K0N": "cn", "K5N": "c5n"}
ATOMS = ["S1", "R30", "w2 30", "l2s 2", "O3 skip", "O3 ×1,5", "P5"]
H19 = ["none", "a1 skip S", "a2 ×1,5 P", "a5 skip S + ×1,5 P"]


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def ddmm(t):
    d = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)
    return d.strftime("%d.%m")


# ---------------------------------------------------------------- load

def load(paths, ratio, t908):
    R = {}
    for r in csv.DictReader(open(ratio)):
        k = (r["w"], r["sym"], int(r["sig"]))
        v = float(r["sp12_24h"]) if r["sp12_24h"] != "" else None
        g = "X" if r["listed"] == "0" else "U" if v is None else "P" if v < C1 else "M" if v < C2 else "S"
        R[k] = (g, v)
    X = {}
    for r in csv.DictReader(open(t908)):
        X[(r["w"], r["cell"], r["sym"], int(r["sig_min"]))] = r
    rows = collections.defaultdict(list)  # (year, base, cell) -> rows
    miss = collections.Counter()
    for p in paths:
        for r in csv.DictReader(open(p)):
            x = dict(year=r["year"], base=r["base"], cell=r["cell"], w=r["w"], sym=r["sym"], sig=int(r["sig"]), sig_abs=int(r["sig_abs"]), ent=int(r["ent"]), ext=int(r["ext"]),
                     day=r["day"], kind=r["kind"], pnl=float(r["pnl"]), s1=r["s1"] == "1", rep=r["rep"] == "1", oiup=r["oiup"] == "1", oidn=r["oidn"] == "1",
                     size=float(r["size"]), p5=float(r["p5"]))
            x["key"] = (x["w"], x["sym"], x["sig"])
            g = R.get(x["key"])
            if g is None:
                miss[(x["year"], x["cell"])] += 1
                g = ("U", None)
            x["g"], x["R"] = g
            if x["cell"] == "none":
                t = X.get((x["w"], CELLN[x["base"]], x["sym"], x["sig"] // 60000))
                x["mfe"] = float(t["mfe_tr"]) if t else float("nan")
                x["mae"] = float(t["mae_tr"]) if t else float("nan")
                x["mfe4"] = float(t["mfe4"]) if t else float("nan")
                x["natr"] = float(t["natr"]) if t else float("nan")
                if t is None:
                    miss[("tk908", x["year"], x["base"])] += 1
            rows[(x["year"], x["base"], x["cell"])].append(x)
    return rows, miss


# ---------------------------------------------------------------- stats

def daily(rows, a, b):
    n = (ms(b) - ms(a)) // DAY + 1
    v = np.zeros(n)
    for r in rows:
        k = (ms(r["day"]) - ms(a)) // DAY
        if 0 <= k < n:
            v[k] += r["pnl"]
    return v


def stat(rows, year, a=None, b=None):
    a, b = a or SPAN[year][0], b or SPAN[year][1]
    v = daily(rows, a, b)
    sd = v.std(ddof=1) if len(v) > 1 else 0
    sh = v.mean() / sd * math.sqrt(365) if sd > 0 else float("nan")
    cum = peak = dd = 0.0
    last = ms(a)
    gap = 0
    for r in sorted(rows, key=lambda r: r["ext"]):
        cum += r["pnl"]
        if cum > peak:
            gap = max(gap, r["ext"] - last)
            peak, last = cum, r["ext"]
        dd = max(dd, peak - cum)
    gap = max(gap, ms(b) + DAY - last) / DAY
    wins = [r for r in rows if r["pnl"] > 0]
    stops = [r for r in rows if r["kind"] == "stop"]
    return dict(n=len(rows), tot=sum(r["pnl"] for r in rows), sh=sh, dd=dd, gap=gap, nw=len(wins), wr=len(wins) / len(rows) * 100 if rows else 0.0,
                ns=len(stops), ss=sum(r["pnl"] for r in stops))


def f1(x):
    return f"{x:+.1f}".replace(".", ",").replace("-", "−")


def f0(x):
    return f"{x:.1f}".replace(".", ",")


def fsh(x):
    return "–" if x != x else f"{x:.2f}".replace(".", ",").replace("-", "−")


# ---------------------------------------------------------------- cells

def scaled(rows, fac=None, skip=None):
    out = []
    for r in rows:
        if skip and skip(r):
            continue
        out.append(dict(r, pnl=r["pnl"] * fac(r)) if fac else r)
    return out


def wide(base, wcell, conc_out):
    """Base trades with every P trade replaced by its row from the wide cell; non-P trades of the same coin entering while the longer P hold is open are dropped."""
    wk = {r["key"]: r for r in wcell}
    out, missing, repl = [], 0, {}
    for r in base:
        if r["g"] == "P":
            n = wk.get(r["key"])
            if n is None:
                missing += 1
                out.append(r)
            else:
                out.append(dict(n, g=r["g"], R=r["R"], mfe=r.get("mfe"), mae=r.get("mae"), mfe4=r.get("mfe4"), natr=r.get("natr"), base_pnl=r["pnl"], base_kind=r["kind"]))
                if n["ext"] > r["ext"]:
                    repl.setdefault((r["w"], r["sym"]), []).append((r["ext"], n["ext"]))
        else:
            out.append(r)
    keep, blocked = [], []
    for r in out:
        if r["g"] != "P" and any(a < r["ent"] <= b for a, b in repl.get((r["w"], r["sym"]), [])):
            blocked.append(r)
        else:
            keep.append(r)
    ev = sorted([(r["ent"], 1) for r in keep] + [(r["ext"], -1) for r in keep])
    c = mx = 0
    for _, d in ev:
        c += d
        mx = max(mx, c)
    conc_out.update(missing=missing, blocked=len(blocked), blocked_pnl=sum(r["pnl"] for r in blocked), maxconc=mx)
    return keep


def h19cell(name, rows, bfac=1.0):
    if name == "none":
        return rows
    if name == "a1 skip S":
        return scaled(rows, skip=lambda r: r["g"] == "S")
    if name == "a2 ×1,5 P":
        return scaled(rows, fac=lambda r: 1.5 if r["g"] == "P" else 1.0)
    if name == "a3 ×1,5 P budget-neutral":
        return scaled(rows, fac=lambda r: (1.5 if r["g"] == "P" else 1.0) * bfac)
    if name == "a4 ×1,5 P ∪ X":
        return scaled(rows, fac=lambda r: 1.5 if r["g"] in ("P", "X") else 1.0)
    if name == "a5 skip S + ×1,5 P":
        return scaled(rows, fac=lambda r: 1.5 if r["g"] == "P" else 1.0, skip=lambda r: r["g"] == "S")
    raise KeyError(name)


def levered(rows_by_cell, b, subset, extra=None):
    """Lever subset applied: engine cell by w2 30 / l2s; sizes multiply; skips unite. extra = score raw / score neutral (registry rows of (b))."""
    w, l = "w2 30" in subset, "l2s 2" in subset
    cell = "wl" if w and l else "w" if w else "l" if l else "none"
    rows = rows_by_cell.get(cell)
    if rows is None:
        return None

    def fac(r):
        f = 1.0
        if "S1" in subset and r["s1"]:
            f *= 1.5
        if "R30" in subset and r["rep"]:
            f *= 1.5
        if "O3 ×1,5" in subset and r["oiup"]:
            f *= 1.5
        if "P5" in subset:
            f *= r["p5"] * P5F[b]
        if extra == "score raw":
            f *= r["size"]
        if extra == "score neutral":
            f *= r["size"] * CN[b]
        return f
    return scaled(rows, fac=fac, skip=(lambda r: r["oidn"]) if "O3 skip" in subset else None)


# ---------------------------------------------------------------- report pieces

HEAD = ("| cell | trades | winrate % | Σ $ (% of 500 $) | ΔΣ vs base | Sharpe | dd $ (%) | longest gap d | stops n · Σ $ | ΔΣ 08–12.2025 (unseen part) | p = 1 Σ $ |\n"
        "|---|---|---|---|---|---|---|---|---|---|---|")


def row_line(nm, rows, ref, year, p1=None):
    s, s0 = stat(rows, year), stat(ref, year)
    d = "–" if rows is ref else f1(s["tot"] - s0["tot"])
    un = "–"
    if year == "2025" and rows is not ref:
        u = [r for r in rows if r["day"] >= "2025-08-01"]
        u0 = [r for r in ref if r["day"] >= "2025-08-01"]
        un = f1(sum(r["pnl"] for r in u) - sum(r["pnl"] for r in u0))
    p1s = f1(sum(r["pnl"] for r in p1)) if p1 is not None else "–"
    return (f"| {nm} | {s['n']} | {s['wr']:.1f} | {f1(s['tot'])} ({f1(s['tot'] / 5)} %) | {d} | {fsh(s['sh'])} | {f0(s['dd'])} ({f0(s['dd'] / 5)} %) | {s['gap']:.0f} | "
            f"{s['ns']} · {f1(s['ss'])} | {un} | {p1s} |")


def months(rows, year):
    a, b = SPAN[year]
    out = ["| month | trades | winrate % | Σ $ | % of 500 $ | Sharpe by day | stops |", "|---|---|---|---|---|---|---|"]
    y = int(year)
    for m in range(1, 13):
        lo = f"{year}-{m:02d}-01"
        if lo > b:
            break
        hi = (dt.date(y + (m == 12), m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat()
        hi = min(hi, b)
        rs = [r for r in rows if lo <= r["day"] <= hi]
        s = stat(rs, year, lo, hi)
        out.append(f"| {lo[:7]} | {s['n']} | {s['wr']:.0f} | {f1(s['tot'])} | {f1(s['tot'] / 5)} | {fsh(s['sh'])} | {s['ns']} |")
    s = stat(rows, year)
    out.append(f"| **year** | {s['n']} | {s['wr']:.0f} | {f1(s['tot'])} | {f1(s['tot'] / 5)} | {fsh(s['sh'])} | {s['ns']} |")
    return out


def bucket(x):
    a = abs(x)
    for lo, hi in ((0, 2), (2, 5), (5, 10), (10, 20), (20, 40), (40, 80)):
        if a <= hi:
            return f"{'+' if x > 0 else '−'}{lo}…{hi}"
    return f"{'+' if x > 0 else '−'}> 80"


def microscope(rows, title):
    o = [f"#### {title}", ""]
    if not rows:
        return o + ["no trades", ""]
    rs = sorted(rows, key=lambda r: r["ent"])
    tot = sum(r["pnl"] for r in rs)
    srt = sorted(r["pnl"] for r in rs)
    top3 = sum(srt[-3:]) if len(srt) >= 3 else sum(srt)
    worst3 = sum(srt[:3]) if len(srt) >= 3 else sum(srt)
    wins = [r for r in rs if r["pnl"] > 0]
    loss = [r for r in rs if r["pnl"] <= 0 and r["kind"] != "stop"]
    stops = [r for r in rs if r["kind"] == "stop"]
    o.append(f"- {len(rs)} trades, Σ {f1(tot)} $; without the top 3 {f1(tot - top3)} $; without the worst 3 {f1(tot - worst3)} $; "
             f"wins {len(wins)} · {f1(sum(r['pnl'] for r in wins))} $, non-stop losses {len(loss)} · {f1(sum(r['pnl'] for r in loss))} $, stops {len(stops)} · {f1(sum(r['pnl'] for r in stops))} $.")
    bc = collections.defaultdict(lambda: [0, 0.0])
    for r in rs:
        bc[r["sym"]][0] += 1
        bc[r["sym"]][1] += r["pnl"]
    top = sorted(bc.items(), key=lambda kv: -kv[1][1])[:5]
    o.append("- Coins (top 5 by Σ; share of the group Σ): " + "; ".join(f"{s} {n} tr {f1(v)} $ ({v / tot * 100:.0f} %)" if tot > 0 else f"{s} {n} tr {f1(v)} $" for s, (n, v) in top)
             + f"; worst: " + "; ".join(f"{s} {n} tr {f1(v)} $" for s, (n, v) in sorted(bc.items(), key=lambda kv: kv[1][1])[:3]) + f"; {len(bc)} coins.")
    bk = collections.defaultdict(lambda: [0, 0.0])
    for r in rs:
        bk[bucket(r["pnl"])][0] += 1
        bk[bucket(r["pnl"])][1] += r["pnl"]
    order = [f"+{a}…{b}" for a, b in ((40, 80), (20, 40), (10, 20), (5, 10), (2, 5), (0, 2))] + ["+> 80"]
    order = ["+> 80"] + order[:-1] + [f"−{a}…{b}" for a, b in ((0, 2), (2, 5), (5, 10), (10, 20), (20, 40), (40, 80))] + ["−> 80"]
    o.append("- $ buckets (n · Σ $): " + "; ".join(f"{k} {bk[k][0]} · {f1(bk[k][1])}" for k in order if k in bk) + ".")
    o.append("- Stops one by one: " + ("; ".join(f"{ddmm(r['ent'])} {r['sym']} {f1(r['pnl'])} $" for r in stops) if stops else "none") + ".")
    o += ["", "| # | date (entry, UTC) | coin | R spot/fut | $ | exit | stop | МПП % (NATR) | МПУ % (NATR) | МПП 4 h NATR |", "|---|---|---|---|---|---|---|---|---|---|"]
    for i, r in enumerate(rs, 1):
        nt = r.get("natr") or float("nan")
        rr = "–" if r["R"] is None else f"{r['R']:.3f}"
        mf = "–" if r.get("mfe") != r.get("mfe") or r.get("mfe") is None else f"{r['mfe'] * 100:.2f} ({r['mfe'] / nt:.1f})"
        ma = "–" if r.get("mae") != r.get("mae") or r.get("mae") is None else f"{r['mae'] * 100:.2f} ({r['mae'] / nt:.1f})"
        m4 = "–" if r.get("mfe4") != r.get("mfe4") or r.get("mfe4") is None else f"{r['mfe4'] / nt:.1f}"
        o.append(f"| {i} | {dt.datetime.fromtimestamp(r['ent'] / 1000, dt.timezone.utc).strftime('%d.%m %H:%M')} | {r['sym']} | {rr} | {f1(r['pnl'])} | {r['kind']} | "
                 f"{'yes' if r['kind'] == 'stop' else ''} | {mf} | {ma} | {m4} |")
    return o + [""]


# ---------------------------------------------------------------- main

def main():
    p25, p26, ratio, t908, outd = sys.argv[1:6]
    rows, miss = load([p25, p26], ratio, t908)
    os.makedirs(outd, exist_ok=True)
    o, mic, mon = [], [], []
    o.append("Missing joins: " + ", ".join(f"{k} {v}" for k, v in sorted(miss.items(), key=str)) + " (ratio key missing → U; tk908 = no МПП / МПУ)." if miss else "Missing joins: none.")
    # group counts
    o.append("\n### H19 groups (TK-911 frozen cuts R < 0,191973 P / < 0,256855 M / ≥ S; X no spot pair; U undefined)\n")
    o.append("| year | base | P n · Σ $ · stops | M | S | X | U |\n|---|---|---|---|---|---|---|")
    for y in SPAN:
        for b in BASES:
            rs = rows[(y, b, "none")]
            cells = []
            for g in "PMSXU":
                gs = [r for r in rs if r["g"] == g]
                cells.append(f"{len(gs)} · {f1(sum(r['pnl'] for r in gs))} · {sum(r['kind'] == 'stop' for r in gs)}")
            o.append(f"| {y} | {b} | " + " | ".join(cells) + " |")
    # gate: registry rows
    o.append("\n### Gate: the base and the bank levers alone reproduce the registry (В-259 / TK-903 2026, TK-904 2025)\n")
    o.append("| year | base | lever | trades | Σ $ | Sharpe | dd $ | gap d |\n|---|---|---|---|---|---|---|---|")
    regs = [("none", []), ("S1 ×1,5", ["S1"]), ("R30 ×1,5", ["R30"]), ("w2 30", ["w2 30"]), ("l2s 2,0 %", ["l2s 2"]), ("O3 skip", ["O3 skip"]), ("O3 ×1,5", ["O3 ×1,5"]),
            ("O3 both", ["O3 skip", "O3 ×1,5"]), ("P5", ["P5"])]
    for y in SPAN:
        for b in BASES:
            rc = {c: rows[(y, b, c)] for c in ("none", "w", "l", "wl") if rows.get((y, b, c))}
            for nm, sub in regs + [("score neutral", "sn"), ("score raw", "sr")]:
                rr = levered(rc, b, sub, extra={"sn": "score neutral", "sr": "score raw"}[sub]) if isinstance(sub, str) else levered(rc, b, sub)
                if rr is None:
                    continue
                s = stat(rr, y)
                o.append(f"| {y} | {b} | {nm} | {s['n']} | {f1(s['tot'])} | {fsh(s['sh'])} | {f0(s['dd'])} | {s['gap']:.0f} |")
    # (a)
    o.append("\n## (a) H19 alone (no other lever)\n")
    acells = ["a1 skip S", "a2 ×1,5 P", "a3 ×1,5 P budget-neutral", "a4 ×1,5 P ∪ X", "a5 skip S + ×1,5 P"]
    WIDE = [("a6 wider take P t_high 7,5", "t75"), ("a7 wider take P t_high 10", "t10"), ("a8 wider take P t_high 15", "t15")]
    A = {}
    for b in BASES:
        b25 = rows[("2025", b, "none")]
        bfac = 1.0 / np.mean([1.5 if r["g"] == "P" else 1.0 for r in b25])
        for y in SPAN:
            base = rows[(y, b, "none")]
            p1 = rows.get((y, b, "p"))
            o.append(f"\n### {b} · {y}\n")
            o.append(HEAD)
            o.append(row_line("base (none)", base, base, y, p1))
            A[(b, y, "base")] = base
            for c in acells:
                rs = h19cell(c, base, bfac)
                A[(b, y, c)] = rs
                o.append(row_line(c, rs, base, y, h19cell(c, p1, bfac) if p1 else None))
            for nm, suf in WIDE:
                wc = rows.get((y, b, suf))
                if not wc:
                    o.append(f"| {nm} | not run |")
                    continue
                info = {}
                rs = wide(base, wc, info)
                A[(b, y, nm)] = rs
                o.append(row_line(nm + f" (P keys missing {info['missing']}, blocked {info['blocked']} · {f1(info['blocked_pnl'])} $, max open {info['maxconc']})", rs, base, y))
            for nm, suf in WIDE:
                wc = rows.get((y, b, suf))
                if wc:
                    o.append(row_line(f"reference: t_high {nm.split()[-1]} on ALL trades (engine)", wc, base, y))
            o.append(f"\nBudget factor a3 (1 / mean size over the 2025 trades): {bfac:.4f}.")
            # skip-S stop enrichment (п. 46)
            cut = [r for r in base if r["g"] == "S"]
            ns, nst = sum(r["kind"] == "stop" for r in cut), sum(r["kind"] == "stop" for r in base)
            nonstop = [r for r in cut if r["kind"] != "stop"]
            o.append(f"Skip S cuts {len(cut)} of {len(base)} trades ({len(cut) / len(base) * 100:.1f} %) and {ns} of {nst} stops ({ns / max(nst, 1) * 100:.1f} %; enrichment "
                     f"{(ns / max(nst, 1)) / max(len(cut) / len(base), 1e-9):.2f}×); removed non-stop trades {len(nonstop)} · {f1(sum(r['pnl'] for r in nonstop))} $, removed stops {f1(sum(r['pnl'] for r in cut if r['kind'] == 'stop'))} $.")
            # wide take: the P trades that changed
            for nm, suf in WIDE:
                rs = A.get((b, y, nm))
                if rs is None:
                    continue
                ch = [r for r in rs if "base_pnl" in r and abs(r["pnl"] - r["base_pnl"]) > 1e-9]
                ch.sort(key=lambda r: r["pnl"] - r["base_pnl"])
                up = [r for r in ch if r["pnl"] > r["base_pnl"]]
                dn = [r for r in ch if r["pnl"] < r["base_pnl"]]
                o.append(f"{nm}: {len(ch)} P trades changed — better {len(up)} · {f1(sum(r['pnl'] - r['base_pnl'] for r in up))} $, worse {len(dn)} · {f1(sum(r['pnl'] - r['base_pnl'] for r in dn))} $; "
                         "best: " + "; ".join(f"{ddmm(r['ent'])} {r['sym']} {f1(r['base_pnl'])} → {f1(r['pnl'])} ({r['base_kind']} → {r['kind']})" for r in ch[::-1][:3])
                         + "; worst: " + "; ".join(f"{ddmm(r['ent'])} {r['sym']} {f1(r['base_pnl'])} → {f1(r['pnl'])} ({r['base_kind']} → {r['kind']})" for r in ch[:3]) + ".")
    # placebo (п. 9: a size boost of a profitable group gains by construction): random groups of the same size, 10 000 draws
    o.append("\n### (a) placebo: the same number of trades drawn at random (10 000 draws, seed 912) — P(random ΔΣ ≥ actual)\n")
    o.append("| base · year | ×1,5 on P: actual ΔΣ · P | skip S: actual ΔΣ · P | Σ $ / n: P · M · S · X |\n|---|---|---|---|")
    rng = np.random.default_rng(912)
    for b in BASES:
        for y in SPAN:
            base = rows[(y, b, "none")]
            pn = np.array([r["pnl"] for r in base])
            isP = np.array([r["g"] == "P" for r in base])
            isS = np.array([r["g"] == "S" for r in base])
            aP, aS = 0.5 * pn[isP].sum(), -pn[isS].sum()
            rp = np.array([0.5 * pn[rng.choice(len(pn), isP.sum(), replace=False)].sum() for _ in range(10000)])
            rs_ = np.array([-pn[rng.choice(len(pn), isS.sum(), replace=False)].sum() for _ in range(10000)])
            per = " · ".join(f"{g} {f1(sum(r['pnl'] for r in base if r['g'] == g))} / {sum(r['g'] == g for r in base)}" for g in "PMSX")
            o.append(f"| {b} · {y} | {f1(aP)} · {(rp >= aP).mean():.3f} | {f1(aS)} · {(rs_ >= aS).mean():.3f} | {per} |")
    # run length (owner's mechanism): trades reaching ≥ 10 NATR within 4 h (count of the group), stops per group
    o.append("\n### Owner's mechanism «больше стоп значит шанс на импульс»: trades of the group whose 4-h МПП reaches ≥ 5 / ≥ 10 NATR (counts), stops\n")
    o.append("| base · year | P | M | S | X |\n|---|---|---|---|---|")
    for b in BASES:
        for y in SPAN:
            base = rows[(y, b, "none")]
            cells = []
            for g in "PMSX":
                gs = [r for r in base if r["g"] == g and r.get("mfe4") == r.get("mfe4")]
                n5 = sum(r["mfe4"] / r["natr"] >= 5 for r in gs)
                n10 = sum(r["mfe4"] / r["natr"] >= 10 for r in gs)
                st = sum(r["kind"] == "stop" for r in gs)
                cells.append(f"{len(gs)} tr: ≥ 5 NATR {n5} ({n5 / max(len(gs), 1) * 100:.0f} %), ≥ 10 NATR {n10} ({n10 / max(len(gs), 1) * 100:.0f} %), stops {st} ({st / max(len(gs), 1) * 100:.0f} %)")
            o.append(f"| {b} · {y} | " + " | ".join(cells) + " |")
    # verdict (a)
    o.append("\n### (a) rule PS-1189: ΔΣ > 0 in 2025 AND 2026, dd of each year ≤ 1,2 × base\n")
    o.append("| cell | K0N 2025 ΔΣ · dd/base | K0N 2026 | K5N 2025 | K5N 2026 | holds K0N / K5N |\n|---|---|---|---|---|---|")
    for c in acells + [nm for nm, _ in WIDE]:
        parts, ok = [], []
        for b in BASES:
            okb = True
            for y in SPAN:
                if (b, y, c) not in A:
                    parts.append("–")
                    okb = False
                    continue
                s, s0 = stat(A[(b, y, c)], y), stat(A[(b, y, "base")], y)
                d = s["tot"] - s0["tot"]
                parts.append(f"{f1(d)} · {s['dd'] / s0['dd']:.2f}")
                okb = okb and d > 0 and s["dd"] <= 1.2 * s0["dd"] + 1e-9
            ok.append("yes" if okb else "no")
        o.append(f"| {c} | " + " | ".join(parts) + f" | {' / '.join(ok)} |")
    # compact months (card): base full + Σ of the H19 cells + the P / S groups
    cm = []
    for b in BASES:
        for y in SPAN:
            a, e = SPAN[y]
            cm += [f"### {b} · {y}", "", "| month | base trades · winrate % · Σ $ · % of 500 $ · Sharpe · stops | a1 skip S Σ $ | a2 ×1,5 P Σ $ | a5 Σ $ | group P n · Σ $ | group S n · Σ $ |",
                   "|---|---|---|---|---|---|---|"]
            for m in range(1, 13):
                lo = f"{y}-{m:02d}-01"
                if lo > e:
                    break
                hi = min((dt.date(int(y) + (m == 12), m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat(), e)
                sel = lambda rs: [r for r in rs if lo <= r["day"] <= hi]  # noqa: E731
                bs = sel(A[(b, y, "base")])
                s = stat(bs, y, lo, hi)
                gp = [r for r in bs if r["g"] == "P"]
                gs = [r for r in bs if r["g"] == "S"]
                cm.append(f"| {lo[:7]} | {s['n']} · {s['wr']:.0f} · {f1(s['tot'])} · {f1(s['tot'] / 5)} · {fsh(s['sh'])} · {s['ns']} | "
                          + " | ".join(f1(sum(r["pnl"] for r in sel(A[(b, y, c)]))) for c in ("a1 skip S", "a2 ×1,5 P", "a5 skip S + ×1,5 P"))
                          + f" | {len(gp)} · {f1(sum(r['pnl'] for r in gp))} | {len(gs)} · {f1(sum(r['pnl'] for r in gs))} |")
            cm.append("")
    open(f"{outd}/months-compact.md", "w").write("\n".join(cm) + "\n")
    # months
    for b in BASES:
        for y in SPAN:
            for c in ["base"] + acells + [nm for nm, _ in WIDE]:
                if (b, y, c) in A:
                    mon += [f"### {b} · {y} · {c}", ""] + months(A[(b, y, c)], y) + [""]
    # microscope
    for y in SPAN:
        for b in BASES:
            for g, gn in (("P", "P perp-heavy"), ("M", "M middle"), ("S", "S spot-heavy"), ("X", "X no spot pair"), ("U", "U spot data undefined")):
                mic += microscope([r for r in rows[(y, b, "none")] if r["g"] == g], f"{b} · {y} · {gn}")
    # (b)
    o.append("\n## (b) H19 + each bank lever (sizes multiply, skips unite)\n")
    LEV = [("S1 ×1,5", ["S1"], None), ("R30 ×1,5", ["R30"], None), ("w2 30", ["w2 30"], None), ("l2s 2,0 %", ["l2s 2"], None), ("O3 skip", ["O3 skip"], None),
           ("O3 ×1,5", ["O3 ×1,5"], None), ("O3 both", ["O3 skip", "O3 ×1,5"], None), ("score neutral", [], "score neutral"), ("score raw", [], "score raw"), ("P5", ["P5"], None)]
    for b in BASES:
        o.append(f"\n### {b}\n")
        o.append("| lever | Σ 2025 / 2026 alone | + a1 skip S: Σ 2025 / 2026 (Δ vs lever) | + a2 ×1,5 P | + a5 skip S + ×1,5 P | H19 adds in both years (a1 / a2 / a5) |\n|---|---|---|---|---|---|")
        for nm, sub, ex in [("none", [], None)] + LEV:
            cells, adds = [], []
            alone = {}
            for y in SPAN:
                rc = {c: rows[(y, b, c)] for c in ("none", "w", "l", "wl") if rows.get((y, b, c))}
                alone[y] = levered(rc, b, sub, ex)
            if any(v is None for v in alone.values()):
                o.append(f"| {nm} | not run |")
                continue
            sa = {y: sum(r["pnl"] for r in alone[y]) for y in SPAN}
            for hc in H19[1:]:
                sh = {y: sum(r["pnl"] for r in h19cell(hc, alone[y])) for y in SPAN}
                cells.append(f"{f1(sh['2025'])} / {f1(sh['2026'])} ({f1(sh['2025'] - sa['2025'])} / {f1(sh['2026'] - sa['2026'])})")
                adds.append("yes" if all(sh[y] > sa[y] for y in SPAN) else "no")
            o.append(f"| {nm} | {f1(sa['2025'])} / {f1(sa['2026'])} | " + " | ".join(cells) + f" | {' / '.join(adds)} |")
    # (c)
    o.append("\n## (c) H19 × all 128 combinations of the 7 atomic levers {" + ", ".join(ATOMS) + "}\n")
    for b in BASES:
        res = []
        for k in range(len(ATOMS) + 1):
            for sub in itertools.combinations(ATOMS, k):
                for hc in H19:
                    sy = {}
                    for y in SPAN:
                        rc = {c: rows[(y, b, c)] for c in ("none", "w", "l", "wl") if rows.get((y, b, c))}
                        lv = levered(rc, b, list(sub))
                        if lv is None:
                            break
                        sy[y] = h19cell(hc, lv)
                    if len(sy) == 2:
                        res.append((sub, hc, sy))
        by = {(r[0], r[1]): r[2] for r in res}
        o.append(f"\n### {b}: {len(res)} rows\n")
        o.append("| H19 cell | subsets where H19 raises Σ: 2025 / 2026 / both (of n) | ΔΣ sum over subsets 2025 / 2026 |\n|---|---|---|")
        subs = sorted({r[0] for r in res}, key=lambda s: (len(s), s))
        for hc in H19[1:]:
            n = u25 = u26 = both = 0
            d25 = d26 = 0.0
            for s in subs:
                if (s, hc) not in by or (s, "none") not in by:
                    continue
                n += 1
                a = {y: sum(r["pnl"] for r in by[(s, hc)][y]) - sum(r["pnl"] for r in by[(s, "none")][y]) for y in SPAN}
                u25 += a["2025"] > 0
                u26 += a["2026"] > 0
                both += a["2025"] > 0 and a["2026"] > 0
                d25 += a["2025"]
                d26 += a["2026"]
            o.append(f"| {hc} | {u25} / {u26} / {both} (of {n}) | {f1(d25)} / {f1(d26)} |")
        o.append("\nTop 8 by worst-year Σ (min of 2025, 2026) — found on these data:\n")
        o.append("| levers | H19 | Σ 2025 · Sharpe · dd | Σ 2026 · Sharpe · dd | min Σ | same levers without H19: Σ 2025 / 2026 |\n|---|---|---|---|---|---|")
        rk = sorted(res, key=lambda r: -min(sum(x["pnl"] for x in r[2][y]) for y in SPAN))
        for sub, hc, sy in rk[:8]:
            st = {y: stat(sy[y], y) for y in SPAN}
            nh = by.get((sub, "none"))
            nhs = f"{f1(sum(r['pnl'] for r in nh['2025']))} / {f1(sum(r['pnl'] for r in nh['2026']))}" if nh else "–"
            o.append(f"| {' + '.join(sub) or 'none'} | {hc} | {f1(st['2025']['tot'])} · {fsh(st['2025']['sh'])} · {f0(st['2025']['dd'])} | "
                     f"{f1(st['2026']['tot'])} · {fsh(st['2026']['sh'])} · {f0(st['2026']['dd'])} | {f1(min(st[y]['tot'] for y in SPAN))} | {nhs} |")
        best_none = max((r for r in res if r[1] == "none"), key=lambda r: min(sum(x["pnl"] for x in r[2][y]) for y in SPAN))
        st = {y: stat(best_none[2][y], y) for y in SPAN}
        o.append(f"\nBest without H19: {' + '.join(best_none[0]) or 'none'} — Σ {f1(st['2025']['tot'])} / {f1(st['2026']['tot'])}, Sharpe {fsh(st['2025']['sh'])} / {fsh(st['2026']['sh'])}, "
                 f"dd {f0(st['2025']['dd'])} / {f0(st['2026']['dd'])}.")
    open(f"{outd}/h19.md", "w").write("\n".join(o) + "\n")
    open(f"{outd}/months.md", "w").write("\n".join(mon) + "\n")
    open(f"{outd}/trades.md", "w").write("\n".join(mic) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    main()
