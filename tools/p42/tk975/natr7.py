#!/usr/bin/env python3
"""TK-975: owner's 7 volatility buckets (10.12) by NATR(30) on 1-minute bars, on the stored pool-map trades (all coins, 2024 / 2025 /
2026), descriptive.

NATR(30) at the entry minute m = simple mean (not Wilder) of the true range of the 30 closed 1-m bars m−30 … m−1,
TR_k = max(h_k, c_{k−1}) − min(l_k, c_{k−1}), divided by the close of bar m−1, in %. All 31 bars must exist.
Edges: env NATR_EDGES (six inner edges, %); default = the first cut of 10.12 (0,06 / 0,09 / 0,12 / 0,18 / 0,27 / 0,42); second cut
0,10 / 0,20 / 0,30 / 0,45 / 0,65 / 1,00 (owner 10.12). Bucket = np.digitize (left-closed: a value equal to an edge goes up). Hot = move toward the zone over the 15 min before the touch minute ≥ 118,3 bps (critic's `pre15`).
Share of coin-minutes per bucket: every minute of the year window with a defined NATR, over the pool-map population (2024 all archive
USDT symbols; 2025 / 2026 c539).

  python3 natr7.py run <pool_dir> <c539> <out.md>
"""
import datetime as dt
import glob
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pools as PL  # noqa: E402
import tk975 as T  # noqa: E402

EDGES = tuple(float(x) for x in os.environ.get("NATR_EDGES", "0.06,0.09,0.12,0.18,0.27,0.42").split(","))
_W = ("мертвец", "полумертвец", "среднячок", "бодряк", "быстрый", "турбо", "скорость света")
NAMES = tuple([f"{_W[0]} < {EDGES[0]:.2f} %"] + [f"{_W[i]} {EDGES[i - 1]:.2f}–{EDGES[i]:.2f} %" for i in range(1, 6)]
              + [f"{_W[6]} ≥ {EDGES[5]:.2f} %"])
HOT = 118.3
D = T.D
YW = {"2024": (dt.date(2024, 1, 1), dt.date(2024, 12, 11)), "2025": (dt.date(2025, 1, 1), dt.date(2025, 12, 12)),
      "2026": (dt.date(2025, 12, 13), dt.date(2026, 12, 6))}


def natr30(h, l, c, ok):
    """-> natr[m] in % from bars m−30 … m−1 (nan if any of m−31 … m−1 missing)."""
    n = len(c)
    cp = np.r_[np.nan, c[:-1]].astype(np.float64)
    tr = np.maximum(h, cp) - np.minimum(l, cp)
    good = ok & np.r_[False, ok[:-1]] & np.isfinite(tr)
    tr = np.where(good, tr, 0.0)
    cs = np.r_[0.0, np.cumsum(tr)]
    cg = np.r_[0, np.cumsum(good)]
    out = np.full(n, np.nan)
    m = np.arange(30, n)
    s, g = cs[m] - cs[m - 30], cg[m] - cg[m - 30]
    ref = c[m - 1].astype(np.float64)
    v = (g == 30) & (ref > 0)
    out[m[v]] = s[v] / 30 / ref[v] * 100
    return out


def hist(natr, m0, years):
    res = {}
    for y in years:
        a, b = T.aday(YW[y][0]) * D - m0, (T.aday(YW[y][1]) + 1) * D - m0
        x = natr[max(a, 0):max(b, 0)]
        x = x[np.isfinite(x)]
        res[y] = np.bincount(np.digitize(x, EDGES), minlength=7).tolist()
    return res


def pre15_from_sp(o, m, d, sp):
    """bar rows store sp = (zq − d·o[m−1]) / |zq| · 1e4 → zq → (zq − d·o[m−15]) / |zq| · 1e4."""
    if m < 15 or o[m - 1] <= 0 or o[m - 15] <= 0:
        return np.nan
    zq = o[m - 1] / (1 - sp / 1e4) if d == 1 else -o[m - 1] / (1 + sp / 1e4)
    return float((zq - d * o[m - 15]) / abs(zq) * 1e4)


def at(arr, m):
    return float(arr[m]) if 0 <= m < len(arr) else np.nan


def job_m42(arg):
    """2025 / 2026 coin: NATR per trade + pre15 (2025 bar rows from sp, 2026 tick rows by matching the bar event) + minute histogram."""
    sym, tr25, tr26 = arg
    f = f"{T.M42}/{sym}.m42"
    if not os.path.exists(f):
        return sym, None, [(np.nan, np.nan)] * len(tr25), [(np.nan, np.nan)] * len(tr26)
    b, days, _ = T.B.read_store(f)
    a0, a1 = T.aday(dt.date(2024, 12, 1)), T.aday(T.EV1)
    n = (a1 - a0 + 1) * D
    o, h, l, c = (np.zeros(n) for _ in range(4))
    ok = np.zeros(n, bool)
    for dd, off, ln in days:
        if a0 <= dd <= a1:
            x = T.B.decode_day(b[off:off + ln])
            k = (dd - a0) * D
            o[k:k + D], h[k:k + D], l[k:k + D], c[k:k + D] = x[0], x[1], x[2], x[3]
            ok[k:k + D] = True
    ok &= (h > 0) & (c > 0)
    m0 = a0 * D
    na = natr30(h, l, c, ok)
    hi = hist(na, m0, ("2025", "2026"))
    p25 = []
    for d, ms, sp in tr25:
        m = int(ms // 60_000 - m0)
        p25.append((at(na, m), pre15_from_sp(o, m, d, sp)))
    p26 = []
    if tr26:
        m_lo, m_hi = T.aday(T.EV0) * D - m0, (T.aday(T.EV1) + 1) * D - m0
        ev = T.x_events(o, h, l, ok, m_lo, m_hi, PL.W, PL.AGE)[PL.Z]
        by = {1: [], -1: []}
        for m, d, px, _ in ev:
            by[d].append((m, px))
        for d, te in tr26:
            tm = int(te // 60_000 - m0)
            cand = [e for e in by[d] if e[0] <= tm and tm - e[0] <= 2]
            pr = np.nan
            if cand:
                m, px = max(cand)
                lq = float(d * px)
                zq = lq - abs(lq) * PL.Z / 1e4
                if m >= 15 and ok[m - 15]:
                    pr = float((zq - d * o[m - 15]) / abs(zq) * 1e4)
            p26.append((at(na, tm), pr))
    return sym, hi, p25, p26


def job_k24(arg):
    sym, tr24 = arg
    m0, o, h, l, c, qv, ok = PL.load_k24(sym)
    ok = ok & (c > 0)
    na = natr30(h, l, c, ok)
    out = []
    for d, ms, sp in tr24:
        m = int(ms // 60_000 - m0)
        out.append((at(na, m), pre15_from_sp(o, m, d, sp)))
    return sym, hist(na, m0, ("2024",)), out


def cmd_run(pool, c539, out):
    os.chdir(pool)
    cs = set(s.strip() for s in open(c539) if s.strip())
    R = PL.load_rows("/data/tk-975/d/bars", "/data/tk-975/v2b/ev", "bars", "ticks", c539)
    sp25 = {}
    for f in sorted(glob.glob("/data/tk-975/d/bars/*.npy")):
        sym = os.path.basename(f)[:-4]
        a = np.load(f)
        if sym not in cs or not len(a):
            continue
        a = a[(a[:, 0] == 0) & (a[:, 2] < PL.Y1_MS)]
        for r in a:
            sp25[(sym, int(r[1]), int(r[2]))] = float(r[6])
    for f in sorted(glob.glob("bars/*.npy")):
        sym = os.path.basename(f)[:-4]
        if sym in cs:
            for r in np.load(f):
                sp25[(sym, int(r[0]), int(r[1]))] = float(r[5])
    R["2024"], sp24 = [], {}
    for f in sorted(glob.glob("bars24/*.npy")):
        sym = os.path.basename(f)[:-4]
        for r in np.load(f):
            R["2024"].append((sym, int(r[0]), int(r[1]), int(r[2]), int(r[3]), float(r[4]), int(r[6])))
            sp24[(sym, int(r[0]), int(r[1]))] = float(r[5])
    by = {}
    for y in ("2024", "2025", "2026"):
        for i, r in enumerate(R[y]):
            by.setdefault((y, r[0]), []).append(i)
    jobs25 = [(s, [(R["2025"][i][1], R["2025"][i][2], sp25[(s, R["2025"][i][1], R["2025"][i][2])]) for i in by.get(("2025", s), [])],
               [(R["2026"][i][1], R["2026"][i][2]) for i in by.get(("2026", s), [])]) for s in sorted(cs)]
    jobs24 = [(s, [(R["2024"][i][1], R["2024"][i][2], sp24[(s, R["2024"][i][1], R["2024"][i][2])]) for i in by.get(("2024", s), [])])
              for s in PL.k24_syms()]
    NA = {y: np.full(len(R[y]), np.nan) for y in R}
    PRE = {y: np.full(len(R[y]), np.nan) for y in R}
    H = {y: np.zeros(7, np.int64) for y in ("2024", "2025", "2026")}
    with Pool(3) as p:
        for sym, hi, p25, p26 in p.imap_unordered(job_m42, jobs25, chunksize=4):
            if hi:
                for y, v in hi.items():
                    H[y] += np.array(v)
            for y, pp in (("2025", p25), ("2026", p26)):
                for i, (a_, b_) in zip(by.get((y, sym), []), pp):
                    NA[y][i], PRE[y][i] = a_, b_
        for sym, hi, p24 in p.imap_unordered(job_k24, jobs24, chunksize=4):
            H["2024"] += np.array(hi["2024"])
            for i, (a_, b_) in zip(by.get(("2024", sym), []), p24):
                NA["2024"][i], PRE["2024"][i] = a_, b_
    json.dump({"hist": {y: v.tolist() for y, v in H.items()}, "natr": {y: v.tolist() for y, v in NA.items()},
               "pre15": {y: v.tolist() for y, v in PRE.items()}}, open(out[:-3] + ".json", "w"))
    YS = ("2024", "2025", "2026")
    B = {}
    for y in YS:
        bk = np.where(np.isfinite(NA[y]), np.digitize(np.nan_to_num(NA[y]), EDGES), 7)
        for i, b_ in enumerate(bk):
            B.setdefault((y, int(b_)), []).append(i)
    nm = lambda b_: NAMES[b_] if b_ < 7 else "no NATR (bars missing)"  # noqa: E731
    P = ["# Owner's 7 volatility buckets by NATR(30) of 1-m bars at the entry minute — stored pool-map trades (descriptive)\n",
         "NATR(30) = simple mean of the true range of the 30 closed 1-m bars before the entry minute / close of the last one, %. "
         "Hot = 15-min run toward the zone ≥ 118,3 bps. $ at 500 $ per trade, net VIP 3. Population: 2024 all archive USDT symbols "
         "(trades 01.01–11.12), 2025 c539 (01.01–12.12), 2026 c539 (13.12.2025–06.12.2026; ticks).\n",
         "## Share of all coin-minutes in each bucket (and the mean number of coins in it at a minute)\n",
         "| bucket | 2024 | 2025 | 2026 |\n|---|---|---|---|"]
    mins = {y: (T.aday(YW[y][1]) - T.aday(YW[y][0]) + 1) * D for y in YS}
    for b_ in range(7):
        P.append(f"| {NAMES[b_]} | " + " | ".join(
            f"{100 * H[y][b_] / H[y].sum():.2f} % · {H[y][b_] / mins[y]:.1f}" for y in YS) + " |")
    P.append("| all coin-minutes with NATR · coins at a minute | " + " | ".join(f"{H[y].sum():,} · {H[y].sum() / mins[y]:.0f}" for y in YS) + " |\n")
    head = ("| bucket | n | net VIP 3 bps [95 %] | win | R:R | stops n · $ | small losses n · $ | Sharpe | max days to a new high | months + | "
            "max minuses / stops in a row |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for y in YS:
        P.append(f"## {y}\n\n{head}\n{PL.fmt_row('all', PL.stats(R[y], 'all'))}")
        for b_ in range(8):
            P.append(PL.fmt_row(nm(b_), PL.stats([R[y][i] for i in B.get((y, b_), [])], "")))
        P.append("")

    def nn(rows):
        if not rows:
            return "—"
        nt = PL.DD.net_of(np.array([r[4] for r in rows]), np.array([r[5] for r in rows]), "VIP3")
        return f"{nt.mean():+.1f} ({len(rows)})"
    P.append("## Net bps (n) by year, all trades of the bucket\n")
    P.append("| bucket | 2024 | 2025 | 2026 | 2025 + 2026 | all three |\n|---|---|---|---|---|---|")
    for b_ in range(8):
        per = [[R[y][i] for i in B.get((y, b_), [])] for y in YS]
        P.append(f"| {nm(b_)} | {nn(per[0])} | {nn(per[1])} | {nn(per[2])} | {nn(per[1] + per[2])} | {nn(per[0] + per[1] + per[2])} |")
    P.append("\n## Bucket × entry: hot (15-min run ≥ 118,3 bps) / rest — net bps (n)\n")
    P.append("| bucket | 2024 hot | 2024 rest | 2025 hot | 2025 rest | 2026 hot | 2026 rest | all three hot | all three rest |\n"
             "|---|---|---|---|---|---|---|---|---|")
    for b_ in range(8):
        cells, ah, ar = [], [], []
        for y in YS:
            idx = B.get((y, b_), [])
            hh = [R[y][i] for i in idx if PRE[y][i] >= HOT]
            rr = [R[y][i] for i in idx if not PRE[y][i] >= HOT]
            ah += hh
            ar += rr
            cells += [nn(hh), nn(rr)]
        P.append(f"| {nm(b_)} | " + " | ".join(cells) + f" | {nn(ah)} | {nn(ar)} |")
    miss = {y: int(np.isnan(PRE[y]).sum()) for y in YS}
    h24 = [i for i, r in enumerate(R["2024"]) if r[6] <= 100 and PRE["2024"][i] >= HOT]
    P.append(f"\npre15 missing (counted as rest): {miss}; NATR missing: { {y: int(np.isnan(NA[y]).sum()) for y in YS} }. "
             f"Check: 2024 ranks ≤ 100 hot n {len(h24)} (critic 148), net {nn([R['2024'][i] for i in h24])} (critic +35,7).")
    open(out, "w").write("\n".join(P) + "\n")
    print("ALLDONE", flush=True)


if __name__ == "__main__":
    c, a = sys.argv[1], sys.argv[2:]
    {"run": lambda: cmd_run(*a)}[c]()
