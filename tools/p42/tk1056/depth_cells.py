#!/usr/bin/env python3
"""TK-1056 D0 descriptive cells (a description, not a trial): the depth distribution of the return after a break by month, quarter and coin group, from `depth_rows.csv`
(written by depth.py) and the stored TK-1048 causal coin-month scores (`mask48.csv`: natr30h and age, windows end before the 1st of the month).

Coin group of a trade = its (entry month, coin), first match from the top (TK-1040 / TK-1048 buckets, no new ranking built):
  Y = new: age at the month start < 60 d (negative = first bar later than the 1st) or no valid score (unscored);
  R = the riskiest fifth: NATR30h >= the 80th percentile of the valid in-pool coins of that month (TK-1048 N20), not Y;
  C = calm: the rest.
Real rows = the 615 first-come base setups (a row with a blank W = no break within 60 min of the fill: the denominator of every share). Twin rows = pseudo-levels on the same coin and month.
Depth = (L - price) / L in bps, positive = below the level, negative = back above it. S(d) = share of breaks whose max return in the window reached depth d (first print strictly above the anchor).
Intervals: 90 % band of a 7-calendar-day block bootstrap (1000 draws, seed 1056) in the pooled tables; the cell tables carry the naive Wilson 90 % (independent trades, too narrow for clustered days: a flag, not a bar).

  python depth_cells.py <depth_rows.csv> <mask48.csv> <out.md>          (stdlib + numpy; one process, a few seconds)
"""
import csv
import datetime as dt
import math
import sys

import numpy as np

ROWS, MASK, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
GRID = (-0.5, -0.2, 0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.75, 0.9)
ANCH = (-0.5, 0.0, 0.3, 0.5, 0.75)                           # anchors of the cell tables, % below the level (negative = above)
HBINS = ((-1e9, -100), (-100, -50), (-50, 0), (0, 25), (25, 50), (50, 75), (75, 100), (100, 1e9))     # bps below the level
NMIN = 10
Z90 = 1.645
rng = np.random.default_rng(1056)


def fl(x):
    return float(x) if x not in ("", None) else float("nan")


def load():
    R = []
    for r in csv.DictReader(open(ROWS, encoding="utf-8")):
        d = dict(kind=r["kind"], sym=r["sym"], ent=int(r["ent"]), b=r["b"], w=r["w"], base_kind=r["base_kind"], base_pnl=fl(r["base_pnl_pp"]))
        for k in ("natr", "rmax_dep", "rmax_dep_n", "tmax_s", "h1_dep", "h2_dep", "h3_dep", "th1_s", "th2_s", "th3_s"):
            d[k] = fl(r[k])
        d["tt"] = {g: fl(r[f"tt_{g:g}"]) for g in GRID}
        d["mo"] = dt.datetime.fromtimestamp(d["ent"] / 1000, dt.timezone.utc).strftime("%Y-%m")
        d["blk"] = d["ent"] // (7 * 86_400_000)
        R.append(d)
    return R


def groups(R):
    M = {}
    for r in csv.DictReader(open(MASK, encoding="utf-8")):
        M[(r["month"], r["sym"])] = (int(r["in_pool"]), fl(r["natr30h"]), int(r["age"]))
    q80 = {}
    for mo in {k[0] for k in M}:
        v = [x[1] for k, x in M.items() if k[0] == mo and x[0] == 1 and x[1] == x[1]]
        q80[mo] = float(np.percentile(v, 80)) if v else float("inf")
    miss = 0
    for r in R:
        m = M.get((r["mo"], r["sym"]))
        if m is None:
            r["g"] = "?"
            miss += 1
        elif m[1] != m[1] or m[2] < 60:
            r["g"] = "Y"
        elif m[1] >= q80[r["mo"]]:
            r["g"] = "R"
        else:
            r["g"] = "C"
    return miss


def qtr(mo):
    y, m = int(mo[:4]), int(mo[5:])
    return f"{y}-Q{(m - 1) // 3 + 1}"


def wil(k, n):
    if n == 0:
        return float("nan"), float("nan")
    p = k / n
    den = 1 + Z90 ** 2 / n
    c = (p + Z90 ** 2 / (2 * n)) / den
    h = Z90 * math.sqrt(p * (1 - p) / n + Z90 ** 2 / (4 * n * n)) / den
    return 100 * (c - h), 100 * (c + h)


def pc(x, q):
    x = [v for v in x if v == v]
    return float("nan") if not x else float(np.percentile(x, q))


def f0(x):
    return "—" if x != x else f"{x:.0f}"


def f1(x):
    return "—" if x != x else f"{x:.1f}"


def share(B, g, wil_ci=False):
    """share of the breaks that reached anchor g: 'p % (k/n)'"""
    d = [x["tt"][g] for x in B if x["tt"][g] == x["tt"][g]]
    if not d:
        return "—"
    k = sum(1 for v in d if v >= 0)
    s = f"{100 * k / len(d):.0f} % ({k}/{len(d)})"
    if wil_ci:
        lo, hi = wil(k, len(d))
        s += f" [{lo:.0f}, {hi:.0f}]"
    return s


def boot_share(B, g):
    """7-day block bootstrap 90 % band of the share that reached anchor g"""
    d = [(x["blk"], 1 if x["tt"][g] >= 0 else 0) for x in B if x["tt"][g] == x["tt"][g]]
    if len(d) < NMIN:
        return "—"
    blk = sorted({b for b, _ in d})
    idx = {b: i for i, b in enumerate(blk)}
    n = np.zeros(len(blk))
    k = np.zeros(len(blk))
    for b, v in d:
        n[idx[b]] += 1
        k[idx[b]] += v
    out = []
    for _ in range(1000):
        s = rng.integers(0, len(blk), len(blk))
        out.append(100 * k[s].sum() / n[s].sum())
    return f"{100 * k.sum() / n.sum():.0f} [{np.percentile(out, 5):.0f}, {np.percentile(out, 95):.0f}] ({int(k.sum())}/{int(n.sum())}, {len(blk)} blocks)"


def tq(B, g):
    t = [x["tt"][g] / 60.0 for x in B if x["tt"][g] == x["tt"][g] and x["tt"][g] >= 0]
    return f"{f1(pc(t, 25))} / {f1(pc(t, 50))} / {f1(pc(t, 75))}"


def hist(B, key):
    d = [100 * x[key] for x in B if x[key] == x[key]]
    out = []
    for lo, hi in HBINS:
        k = sum(1 for v in d if lo <= v < hi)
        out.append(f"{k} ({100 * k / len(d):.0f} %)" if d else "—")
    return out, len(d)


def blab(lo, hi):
    return f"above the level by > {-hi:g}" if lo < -1e8 else f"≥ {lo:g} below" if hi > 1e8 else (f"above by {-hi:g}–{-lo:g}" if hi <= 0 else f"{lo:g}–{hi:g} below")


def main():
    R = load()
    miss = groups(R)
    real = [x for x in R if x["kind"] == "real"]
    twin = [x for x in R if x["kind"] == "twin"]
    o = ["# TK-1056 D0 depth cells: where the return after a break lands, by month, quarter and coin group (a description of seen data; no trial, no engine cell)\n"]
    trades = {}
    for x in real:
        if x["b"] == "1.0":
            trades[(x["sym"], x["ent"])] = x
    o.append(f"Source: `depth_rows.csv` (depth.py, 615 first-come base setups of `x_e25_cn`, entries 01.08.2025–13.11.2026, no day after 13.11.2026 read) + stored causal scores `mask48.csv` (TK-1048 `score48.py --mask`). Setups found: {len(trades)}; setups without a (month, coin) score row: {miss}. Groups: Y = age < 60 d at the month start or unscored; R = NATR30h ≥ the 80th percentile of the month's valid pool coins (not Y); C = the rest. All numbers measured on seen data; bps = 1/100 of a percent of the level.\n")

    def sel(b, w, grp=None, mo=None, kind="real", per=None):
        src = real if kind == "real" else twin
        return [x for x in src if x["b"] == b and x["w"] == w and (grp is None or x["g"] == grp) and (mo is None or x["mo"] == mo) and (per is None or qtr(x["mo"]) == per)]

    def nsetups(grp=None, mo=None, per=None):
        return sum(1 for x in trades.values() if (grp is None or x["g"] == grp) and (mo is None or x["mo"] == mo) and (per is None or qtr(x["mo"]) == per))

    mos = sorted({x["mo"] for x in trades.values()})
    qs = sorted({qtr(m) for m in mos})
    # ---- A. counts
    o.append("## A. Counts: setups, breaks (a print ≤ L × (1 − 1.0 %) within 60 min of the fill) and the days they sit on\n")
    o.append("| group | setups | breaks | no break | share broken % | distinct coins | distinct days | 2025 setups | 2026 setups |\n|---|---|---|---|---|---|---|---|---|")
    for g in ("Y", "R", "C", None):
        S = [x for x in trades.values() if g is None or x["g"] == g]
        B = sel("1.0", "60", g)
        o.append(f"| {g or 'all'} | {len(S)} | {len(B)} | {len(S) - len(B)} | {100 * len(B) / max(len(S), 1):.0f} | {len({x['sym'] for x in S})} | {len({x['ent'] // 86_400_000 for x in S})} | {sum(1 for x in S if x['mo'] < '2026')} | {sum(1 for x in S if x['mo'] >= '2026')} |")
    o.append("")
    # ---- B. pooled by group, real vs twin
    o.append("## B. Pooled: how deep, how soon (b = 1.0 %, W = 60 min main). S(d) = share of breaks whose max return got to d; day-block 90 % band; times in minutes after the break print, p25 / p50 / p75 among the breaks that got there\n")
    hdr = "| group | breaks | " + " | ".join(f"S({int(100 * g)} bps{' above' if g < 0 else ' below' if g > 0 else ' = the level'})" for g in ANCH) + " |"
    o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
    for kind, B0 in (("real", None), ("twin", None)):
        for g in ("Y", "R", "C", None):
            B = sel("1.0", "60", g, kind=kind)
            o.append(f"| {kind} {g or 'all'} | {len(B)} | " + " | ".join(boot_share(B, a) for a in ANCH) + " |")
    o.append("\nTime to the first print above the anchor (minutes, p25 / p50 / p75; real, pooled and by group):\n")
    hdr = "| group | " + " | ".join(f"{int(100 * g)} bps{' above' if g < 0 else ' below' if g > 0 else ' (the level)'}" for g in ANCH) + " |"
    o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
    for g in ("Y", "R", "C", None):
        B = sel("1.0", "60", g)
        o.append(f"| real {g or 'all'} | " + " | ".join(tq(B, a) for a in ANCH) + " |")
    o.append("")
    # ---- C. landing histogram
    o.append("## C. Where the return lands (real, b = 1.0 %, W = 60): the first bounce peak H1 (zigzag turn 0.3 % from the break print) and the max return Rmax of the window, by bps from the level; count (share of the breaks with that peak)\n")
    for key, nm in (("h1_dep", "first bounce peak H1"), ("rmax_dep", "max return Rmax")):
        o.append(f"\n{nm}:\n")
        hdr = "| group | n | " + " | ".join(blab(lo, hi) for lo, hi in HBINS) + " |"
        o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
        for kind in ("real", "twin"):
            for g in ("Y", "R", "C", None):
                B = sel("1.0", "60", g, kind=kind)
                h, n = hist(B, key)
                o.append(f"| {kind} {g or 'all'} | {n} | " + " | ".join(h) + " |")
    o.append("\nH1 depth and time, real, p25 / p50 / p75 (bps below the level; minutes after the break print), and the NATR scale (Rmax depth in NATR of the 30 min before the break, p50):\n")
    o.append("| group | breaks | H1 depth bps | time to H1 min | Rmax depth bps | time to Rmax min | Rmax depth NATR p50 | NATR of the 30 min p50 % |\n|---|---|---|---|---|---|---|---|")
    for kind in ("real", "twin"):
        for g in ("Y", "R", "C", None):
            B = sel("1.0", "60", g, kind=kind)
            h1 = [100 * x["h1_dep"] for x in B]
            rm = [100 * x["rmax_dep"] for x in B]
            o.append(f"| {kind} {g or 'all'} | {len(B)} | {f0(pc(h1, 25))} / {f0(pc(h1, 50))} / {f0(pc(h1, 75))} | {tq_(B, 'th1_s')} | {f0(pc(rm, 25))} / {f0(pc(rm, 50))} / {f0(pc(rm, 75))} | {tq_(B, 'tmax_s')} | {f1(pc([x['rmax_dep_n'] for x in B], 50))} | {f1(pc([x['natr'] for x in B], 50))} |")
    # ---- D. by month
    o.append("\n## D. By month (entry month of the setup; all groups): setups, breaks, S at the anchors (naive Wilson 90 % in brackets, trades treated as independent), H1 and Rmax p50 in bps, real and twin\n")
    hdr = "| month | setups | breaks | " + " | ".join(f"S({int(100 * g)})" for g in ANCH) + " | H1 p50 bps | Rmax p50 bps | time to the level p50 min | twin breaks | twin S(0) | twin S(50) |"
    o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
    for mo in mos:
        B = sel("1.0", "60", mo=mo)
        T = sel("1.0", "60", mo=mo, kind="twin")
        t0 = [x["tt"][0.0] / 60.0 for x in B if x["tt"][0.0] == x["tt"][0.0] and x["tt"][0.0] >= 0]
        flag = " ⚑" if len(B) < NMIN else ""
        o.append(f"| {mo}{flag} | {nsetups(mo=mo)} | {len(B)} | " + " | ".join(share(B, a, True) if len(B) else "—" for a in ANCH) + f" | {f0(pc([100 * x['h1_dep'] for x in B], 50))} | {f0(pc([100 * x['rmax_dep'] for x in B], 50))} | {f1(pc(t0, 50))} | {len(T)} | {share(T, 0.0)} | {share(T, 0.5)} |")
    o.append("\n⚑ = fewer than 10 breaks: read as a count, not a share. Anchors in the header are in tenths-of-a-percent units of the grid: S(−50) = 50 bps above the level, S(0) = the level, S(30) / S(50) / S(75) = 30 / 50 / 75 bps below it.\n")
    # ---- D2. steadiness month to month (owner 14.12: stable metrics from month to month, not transfer to neighbours)
    o.append("## D2. Is the depth steady from month to month, or carried by one month? (months with ≥ 10 breaks only; value = the metric of that month's breaks; real, twin, and the real − twin gap)\n")
    o.append("| series | months | pooled | mean of months | sd | min (month) | max (month) | months > 10 pp below the pooled | leave-one-month-out range of the pooled |\n|---|---|---|---|---|---|---|---|---|")

    def vS(a):
        return lambda B: 100 * sum(1 for x in B if x["tt"][a] >= 0) / len(B)

    def vP(key):
        return lambda B: pc([100 * x[key] for x in B], 50)

    def vT(B):
        t = [x["tt"][0.0] / 60.0 for x in B if x["tt"][0.0] == x["tt"][0.0] and x["tt"][0.0] >= 0]
        return pc(t, 50)

    def series(name, f, grp=None, kind="real", thr=True):
        vals, all_B = [], sel("1.0", "60", grp, kind=kind)
        if not all_B:
            return
        for mo in mos:
            B = sel("1.0", "60", grp, mo, kind=kind)
            if len(B) >= NMIN:
                vals.append((mo, f(B), B))
        if len(vals) < 2:
            o.append(f"| {name} | {len(vals)} | {f1(f(all_B))} | — | — | — | — | — | — |")
            return
        v = [x[1] for x in vals]
        pooled = f(all_B)
        mn, mx = min(vals, key=lambda x: x[1]), max(vals, key=lambda x: x[1])
        lo = [f([x for m2, _, B2 in vals if m2 != m1 for x in B2] + [x for m2 in mos if m2 not in {a for a, _, _ in vals} for x in sel("1.0", "60", grp, m2, kind=kind)]) for m1, _, _ in vals]
        below = sum(1 for z in v if z < pooled - 10) if thr else None
        o.append(f"| {name} | {len(vals)} | {f1(pooled)} | {f1(float(np.mean(v)))} | {f1(float(np.std(v, ddof=1)))} | {f1(mn[1])} ({mn[0]}) | {f1(mx[1])} ({mx[0]}) | {below if below is not None else '—'} | {f1(min(lo))} – {f1(max(lo))} |")

    series("real S(50 above), %", vS(-0.5))
    series("real S(level), %", vS(0.0))
    series("real S(30 below), %", vS(0.3))
    series("real S(50 below), %", vS(0.5))
    series("real S(75 below), %", vS(0.75))
    series("real max-return depth p50, bps (negative = above L; the 10 pp rule does not apply)", vP("rmax_dep"), thr=False)
    series("real minutes to the level p50 (the 10 pp rule does not apply)", vT, thr=False)
    series("twin S(level), %", vS(0.0), kind="twin")
    for g in ("Y", "R", "C"):
        series(f"real S(level), group {g}, %", vS(0.0), g)
        series(f"real S(50 below), group {g}, %", vS(0.5), g)
    gap = []
    for mo in mos:
        B, T = sel("1.0", "60", mo=mo), sel("1.0", "60", mo=mo, kind="twin")
        if len(B) >= NMIN and len(T) >= NMIN:
            gap.append((mo, vS(0.0)(B) - vS(0.0)(T)))
    if gap:
        mn, mx = min(gap, key=lambda x: x[1]), max(gap, key=lambda x: x[1])
        o.append(f"| real S(level) − twin S(level), pp | {len(gap)} | {f1(vS(0.0)(sel('1.0', '60')) - vS(0.0)(sel('1.0', '60', kind='twin')))} | {f1(float(np.mean([g for _, g in gap])))} | {f1(float(np.std([g for _, g in gap], ddof=1)))} | {f1(mn[1])} ({mn[0]}) | {f1(mx[1])} ({mx[0]}) | — | — |")
    o.append("\nA month cell of fewer than 10 breaks is excluded from the series (counts in D). The 10 pp mark is a printed yardstick, not a pass line. These are steadiness numbers of a description of price paths, not of a P&L.\n")
    # ---- C2. reach is not a retest: touch-and-turn against run-through (critic FIX 1)
    o.append("## C2. Reach is not a retest (real, b = 1.0 %, W = 60): what the max return did at the level, by group and by period (counts of breaks; share of the group's breaks)\n")
    o.append("A «reach» = the max return got to the level (S(0)). Split by how far it ran: through = more than 50 bps above the level (a failed break); touch and turn = the max return within ± 50 bps of the level (100 bps window); stops below = the max return stayed more than 50 bps below the level; the in-between rows are the 0–50 bps ones.\n")
    o.append("| set | breaks | reach (≥ level) | of which through (> 50 bps above) | of which 0–50 bps above | touch and turn (± 50 bps) | below the level by > 50 bps | never reached the level (below, any depth) |\n|---|---|---|---|---|---|---|---|")

    def c2(nm, B):
        if not B:
            return
        dd = [100 * x["rmax_dep"] for x in B]
        n = len(dd)
        reach = sum(1 for v in dd if v <= 0)
        thr = sum(1 for v in dd if v < -50)
        up = sum(1 for v in dd if -50 <= v <= 0)
        tnt = sum(1 for v in dd if -50 <= v <= 50)
        deep = sum(1 for v in dd if v > 50)
        nb = sum(1 for v in dd if v > 0)
        o.append(f"| {nm} | {n} | {reach} ({100 * reach / n:.0f} %) | {thr} ({100 * thr / n:.0f} %; {100 * thr / max(reach, 1):.0f} % of the reaches) | {up} | {tnt} ({100 * tnt / n:.0f} %) | {deep} | {nb} ({100 * nb / n:.0f} %) |")
    c2("all", sel("1.0", "60"))
    for g in ("Y", "R", "C"):
        c2(f"group {g}", sel("1.0", "60", g))
    c2("2025-08 … 2026-07", [x for x in sel("1.0", "60") if x["mo"] <= "2026-07"])
    c2("2026-08 … 2026-11", [x for x in sel("1.0", "60") if x["mo"] >= "2026-08"])
    c2("twin all", sel("1.0", "60", kind="twin"))
    c2("2N break, real", sel("2N", "60"))
    o.append("")
    # ---- D3. the time step of the below-level share (critic FIX 3)
    o.append("## D3. The share of breaks that never get back to the level, by period (real, b = 1.0 %, W = 60) and a permutation scan of the step (found after the look: the split point was chosen on these data)\n")
    o.append("| month | breaks | never reached the level | share % |\n|---|---|---|---|")
    mm = []
    for mo in mos:
        B = sel("1.0", "60", mo=mo)
        k = sum(1 for x in B if x["tt"][0.0] < 0)
        mm.append((mo, k, len(B)))
        o.append(f"| {mo} | {len(B)} | {k} | {100 * k / max(len(B), 1):.0f} |")
    o.append("\n| period | breaks | never reached the level | share % |\n|---|---|---|---|")

    def per(nm, f):
        B = [x for x in sel("1.0", "60") if f(x)]
        k = sum(1 for x in B if x["tt"][0.0] < 0)
        o.append(f"| {nm} | {len(B)} | {k} | {100 * k / max(len(B), 1):.1f} |")
    for q in qs:
        per(q, lambda x, q=q: qtr(x["mo"]) == q)
    per("2025-08 … 2026-03 (first 8 months)", lambda x: x["mo"] <= "2026-03")
    per("2026-04 … 2026-11 (last 8 months)", lambda x: x["mo"] >= "2026-04")
    per("2025-08 … 2026-07 (first 12)", lambda x: x["mo"] <= "2026-07")
    per("2026-08 … 2026-11 (last 4)", lambda x: x["mo"] >= "2026-08")
    for g in ("Y", "R", "C"):
        B = sel("1.0", "60", g)
        k = sum(1 for x in B if x["tt"][0.0] < 0)
        o.append(f"| group {g} | {len(B)} | {k} | {100 * k / len(B):.1f} |")
    for nm, f in (("2N break: first 12 months", lambda x: x["mo"] <= "2026-07"), ("2N break: last 4 months", lambda x: x["mo"] >= "2026-08")):
        B = [x for x in sel("2N", "60") if f(x)]
        k = sum(1 for x in B if x["tt"][0.0] < 0)
        o.append(f"| {nm} | {len(B)} | {k} | {100 * k / max(len(B), 1):.1f} |")
    # permutation scan: statistic = max over k in 3..6 of |S(last k months) - S(earlier months)| on the share that never reached; the months are exchangeable units (model)
    arr = np.array([(k, n) for _, k, n in mm], dtype=float)

    def stat(a):
        best = 0.0
        for kk in (3, 4, 5, 6):
            late, early = a[-kk:], a[:-kk]
            d = late[:, 0].sum() / late[:, 1].sum() - early[:, 0].sum() / early[:, 1].sum()
            best = max(best, abs(d))
        return best
    obs = stat(arr)
    cnt = 0
    for _ in range(20000):
        if stat(arr[rng.permutation(len(arr))]) >= obs:
            cnt += 1
    lastk = [100 * (1 - k / n) for _, k, n in mm[-4:]]
    early = [100 * (1 - k / n) for _, k, n in mm[:-4] if n >= NMIN]
    o.append(f"\nPermutation scan (20 000 shuffles of the 16 month units, statistic = the largest absolute gap in the never-reached share between the last k = 3 … 6 months and the earlier ones; observed {100 * obs:.1f} pp): p = {cnt / 20000:.4f} (model: months exchangeable; the split point and k are chosen on the same data, so this is a size of the step, not a test passed). S(level) of the last four months {', '.join(f'{v:.0f}' for v in lastk)} % against the highest of the earlier twelve months with ≥ 10 breaks {max(early):.0f} %.\n")
    # ---- E. month x group
    o.append("## E. Month × coin group: breaks n, S(the level) %, S(50 bps below) % (a cell with fewer than 10 breaks shows the count only)\n")
    o.append("| month | Y n / S(0) / S(50) | R n / S(0) / S(50) | C n / S(0) / S(50) |\n|---|---|---|---|")
    for mo in mos:
        cells = []
        for g in ("Y", "R", "C"):
            B = sel("1.0", "60", g, mo)
            if len(B) < NMIN:
                cells.append(f"{len(B)} (n < {NMIN})")
            else:
                cells.append(f"{len(B)} / " + " / ".join(f"{100 * sum(1 for x in B if x['tt'][a] >= 0) / len(B):.0f}" for a in (0.0, 0.5)))
        o.append(f"| {mo} | " + " | ".join(cells) + " |")
    o.append("")
    # ---- F. by quarter x group
    o.append("## F. Quarter × coin group (2025-Q3 = Aug–Sep, 2026-Q4 = Oct–Nov 13: partial quarters): breaks n | S(the level) | S(50 bps below) | H1 p50 bps\n")
    o.append("| quarter | all | Y | R | C |\n|---|---|---|---|---|")
    for q in qs:
        cells = []
        for g in (None, "Y", "R", "C"):
            B = sel("1.0", "60", g, per=q)
            if len(B) < NMIN:
                cells.append(f"{len(B)} (n < {NMIN})")
            else:
                cells.append(f"{len(B)} | " + " | ".join(f"{100 * sum(1 for x in B if x['tt'][a] >= 0) / len(B):.0f} %" for a in (0.0, 0.5)) + f" | {f0(pc([100 * x['h1_dep'] for x in B], 50))}")
        o.append(f"| {q} | " + " | ".join(cells) + " |")
    # ---- G. side readings
    o.append("\n## G. Side readings (pooled by group; b = 0.3 % has anchors only above 30 bps; W = 15 min is the TK-1029 / `rrw` default; 2N = a break scaled by the coin's own 30-minute NATR): breaks, S at the anchors, H1 p50. H1 is a tick-noise bounce here (see the card), read S and Rmax instead\n")
    for b, w in (("1.0", "15"), ("0.3", "60"), ("2N", "60")):
        o.append(f"\nb = {b} {'(min(2 × NATR of the 30 min before the fill, 5 %): an anchor is defined only where it is above the break depth; the count shown is the defined set)' if b == '2N' else '%'}, W = {w} min:\n")
        anc = [a for a in ANCH if b == "2N" or a < float(b)]
        hdr = "| group | breaks | " + " | ".join(f"S({int(100 * a)})" for a in anc) + " | H1 p50 bps | Rmax p50 bps |"
        o.append(hdr + "\n|" + "---|" * (hdr.count("|") - 1))
        for kind in ("real", "twin"):
            for g in ("Y", "R", "C", None):
                B = sel(b, w, g, kind=kind)
                o.append(f"| {kind} {g or 'all'} | {len(B)} | " + " | ".join(share(B, a) for a in anc) + f" | {f0(pc([100 * x['h1_dep'] for x in B], 50))} | {f0(pc([100 * x['rmax_dep'] for x in B], 50))} |")
    # ---- H. by base class (hindsight bins are not used here): the base outcome kind by whether the level was reached
    o.append("\n## H. The base trade's own outcome against the depth the window reached (real, b = 1.0 %, W = 60; the trade's exit kind from the stored rows; pp = % of the deposit, position = deposit; a join of two descriptions, Rmax is hindsight)\n")
    o.append("| Rmax reached | breaks | stop | rt / be | trail | other | base Σ pp |\n|---|---|---|---|---|---|---|")
    B = sel("1.0", "60")
    for nm, f in (("the level or above (S(0))", lambda x: x["tt"][0.0] >= 0), ("below the level, ≥ 50 bps below (reached 50 not 0)", lambda x: x["tt"][0.0] < 0 and x["tt"][0.5] >= 0), ("never above 50 bps below", lambda x: x["tt"][0.5] < 0)):
        z = [x for x in B if f(x)]
        kc = {k: sum(1 for x in z if x["base_kind"] == k) for k in ("stop", "rt", "be", "trail")}
        oth = len(z) - sum(kc.values())
        o.append(f"| {nm} | {len(z)} | {kc['stop']} | {kc['rt'] + kc['be']} | {kc['trail']} | {oth} | {sum(x['base_pnl'] for x in z):+.2f} |")
    nb = [x for x in trades.values() if x["w"] == ""]
    o.append(f"| no break within 60 min | {len(nb)} | {sum(1 for x in nb if x['base_kind'] == 'stop')} | {sum(1 for x in nb if x['base_kind'] in ('rt', 'be'))} | {sum(1 for x in nb if x['base_kind'] == 'trail')} | {len(nb) - sum(1 for x in nb if x['base_kind'] in ('stop', 'rt', 'be', 'trail'))} | {sum(x['base_pnl'] for x in nb):+.2f} |")
    open(OUT, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print(f"wrote {OUT}: {len(trades)} setups, {len(real)} real rows, {len(twin)} twin rows, groups {({g: sum(1 for x in trades.values() if x['g'] == g) for g in 'YRC?'})}")


def tq_(B, key):
    t = [x[key] / 60.0 for x in B if x[key] == x[key]]
    return f"{f1(pc(t, 25))} / {f1(pc(t, 50))} / {f1(pc(t, 75))}"


if __name__ == "__main__":
    main()
