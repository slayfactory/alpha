#!/usr/bin/env python3
"""TK-885 copy of TK-883 lva_compare.py + scenario `mixb` = archive D-1 + collector WITH the backfill rows for D (the bot after the TK-885 data fix; `mix` = the bot before).
TK-883: the hot-hour feature (TK-874 / TK-878 definition) from the collector shards (what the paper bot has live) vs from the Binance archive zips of the same days.
  n60 = prints in [sig - 60 min, sig), nc24 = prints in [sig - 24 h, sig), l685_n = n60 / (nc24 / 24), h3 = l685_n >= 1.25 (skip). No print in 24 h -> undefined (the engine lets the candidate pass).
Scenarios for a signal on day D (window = the day D-1 tail + the day D head):  arch = archive both days;  col = collector both days (worst case: the zip of D-1 not yet published);  mix = archive D-1 + collector D (best case).
Evaluation points: (a) every real candidate of a TK-878 forward ftab on the signal days (sig_ms from the table) — the archive numbers are gated against the table's own n60 / nc24;
(b) a dense grid: every minute start of every signal day x every coin (population: archive nc24 >= NC24_MIN, the engine's base filter, and the near-threshold part).
Cause of the differences: multiset diff of print times per coin-day (archive minus collector), the missing rows grouped into gaps.
  python3 lva_compare.py <work dir (lva_extract.py output)> <archive tree aggtrades/> <ftab_fwd.csv> <T0 of that table> <days comma list> <out.json>
"""
import csv
import datetime
import json
import os
import sys
import zipfile

import numpy as np
import pandas as pd

DAY, HOUR, MIN = 86_400_000, 3_600_000, 60_000
HOT, NC24_MIN = 1.25, 190_000


def dms(d):
    return int(datetime.datetime.fromisoformat(d).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)


def prev_day(d):
    return (datetime.date.fromisoformat(d) - datetime.timedelta(days=1)).isoformat()


def arch_day(tree, s, d):
    p = os.path.join(tree, s, f"{s}-aggTrades-{d}.zip")
    if not os.path.exists(p):
        return None
    with zipfile.ZipFile(p) as z, z.open(z.namelist()[0]) as fh:
        t = pd.read_csv(fh, usecols=["transact_time"], dtype={"transact_time": np.int64})["transact_time"].to_numpy()
    return np.sort(t)


def col_day(work, s, d):
    p = os.path.join(work, d, f"{s}.npy")
    if not os.path.exists(p):
        return np.zeros(0, dtype=np.int64) if os.path.isdir(os.path.join(work, d)) else None
    return np.sort(np.load(p).astype(np.int64)) + dms(d)


def bf_day(work, s, d):
    p = os.path.join(work, d, f"{s}.bf.npy")
    return np.load(p).astype(np.int64) + dms(d) if os.path.exists(p) else np.zeros(0, dtype=np.int64)


def counts(T, sig):
    """-> (n60, n24) of the sorted array T at sig (vector)."""
    e = np.searchsorted(T, sig, "left")
    return (e - np.searchsorted(T, sig - HOUR, "left")).astype(np.int64), (e - np.searchsorted(T, sig - DAY, "left")).astype(np.int64)


def ratio(n60, n24):
    with np.errstate(divide="ignore", invalid="ignore"):
        r = n60 / (n24 / 24.0)
    return np.where(n24 > 0, r, np.nan)


def gaps(miss):
    """Sorted missing times -> list of (start, end, n) groups split where the next missing row is > 2 s after the previous."""
    if len(miss) == 0:
        return []
    cut = np.nonzero(np.diff(miss) > 2000)[0] + 1
    return [(int(g[0]), int(g[-1]), len(g)) for g in np.split(miss, cut)]


def main(work, tree, ftab, t0, days, out):
    days = days.split(",")
    syms = open(os.path.join(os.path.dirname(os.path.abspath(work)), "syms.txt")).read().strip().split(",") if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(work)), "syms.txt")) else None
    syms = syms or sorted(f[:-4] for d in days for f in os.listdir(os.path.join(work, d)) if f.endswith(".npy"))
    syms = sorted(set(syms))
    b0 = dms(t0)
    sigs = {}
    for r in csv.DictReader(open(ftab)):
        a = b0 + int(r["sig_ms"])
        d = datetime.datetime.fromtimestamp(a / 1000, datetime.timezone.utc).strftime("%Y-%m-%d")
        if d in days:
            sigs.setdefault(r["sym"], []).append((a, d, float(r["n60"]) if r.get("n60") else None, float(r["nc24"]) if r.get("nc24") else None, r))
    rows = []      # per real signal
    grid = {"n": 0, "rel": 0, "hot_arch": 0, "near": 0, "d24_col_max": 0, "d24_col_rel_max": 0.0, "d60_col_max": 0, "d60_col_rel_max": 0.0, "d24_mix_max": 0, "d60_mix_max": 0}
    for tag in ("col", "mix", "cb", "mixb"):
        for k in ("flip", "miss_skip", "extra_skip", "near_flip", "coins_flip"):
            grid[f"{k}_{tag}"] = 0
    flip_coin = {"col": {}, "mix": {}, "cb": {}, "mixb": {}}
    grid_pts = []
    diff = []      # per coin-day multiset diffs
    day_tot = {d: {"arch": 0, "col": 0, "missing": 0, "extra": 0, "coins": 0, "coins_missing": 0, "boundary_missing": 0, "midday_missing": 0, "bf_rows": 0, "bf_fills": 0} for d in [prev_day(days[0])] + days}
    gap_list = []
    for s in syms:
        A, C, CB = {}, {}, {}
        for d in [prev_day(days[0])] + days:
            A[d] = arch_day(tree, s, d)
            C[d] = col_day(work, s, d)
            CB[d] = C[d]
        # cause: multiset diff per coin-day
        for d in [prev_day(days[0])] + days:
            if A[d] is None or C[d] is None:
                continue
            ua, ca = np.unique(A[d], return_counts=True)
            uc, cc = np.unique(C[d], return_counts=True)
            bf = bf_day(work, s, d)
            ub, cbf = np.unique(bf, return_counts=True)
            u = np.union1d(np.union1d(ua, uc), ub)
            xa = np.zeros(len(u), dtype=np.int64)
            xc = np.zeros(len(u), dtype=np.int64)
            xb = np.zeros(len(u), dtype=np.int64)
            xa[np.searchsorted(u, ua)] = ca
            xc[np.searchsorted(u, uc)] = cc
            xb[np.searchsorted(u, ub)] = cbf
            dm, de = np.maximum(xa - xc, 0), np.maximum(xc - xa, 0)
            miss = np.repeat(u, dm)
            fill = np.minimum(dm, xb)      # backfill rows that fill a row missing in the collector (an archive row not in the websocket stream)
            CB[d] = np.sort(np.concatenate([C[d], np.repeat(u, fill)]))
            if d in day_tot:
                t = day_tot[d]
                t["bf_rows"] += len(bf); t["bf_fills"] += int(fill.sum())
                t["arch"] += len(A[d]); t["col"] += len(C[d]); t["missing"] += int(dm.sum()); t["extra"] += int(de.sum()); t["coins"] += 1
                t["coins_missing"] += int(dm.sum() > 0)
                d1 = dms(d) + DAY
                bm = int(((miss >= d1 - 12_000) | (miss < dms(d) + 12_000)).sum())
                t["boundary_missing"] += bm
                t["midday_missing"] += int(dm.sum()) - bm
                for g in gaps(miss[(miss < d1 - 12_000) & (miss >= dms(d) + 12_000)]):
                    gap_list.append((g[2], s, d, g[0], g[1]))
        for D in days:
            P = prev_day(D)
            if any(x is None for x in (A[D], A[P], C[D], C[P])):
                continue
            sc = {"arch": np.concatenate([A[P], A[D]]), "col": np.concatenate([C[P], C[D]]), "mix": np.concatenate([A[P], C[D]]), "cb": np.concatenate([CB[P], CB[D]]), "mixb": np.concatenate([A[P], CB[D]])}
            d0 = dms(D)
            pts = d0 + np.arange(1440, dtype=np.int64) * MIN
            res = {k: counts(v, pts) for k, v in sc.items()}
            rr_ = {k: ratio(*[x.astype(float) for x in v]) for k, v in res.items()}
            ha = rr_["arch"] >= HOT
            rel = res["arch"][1] >= NC24_MIN
            grid["n"] += len(pts)
            grid["rel"] += int(rel.sum())
            grid["hot_arch"] += int((ha & rel).sum())
            near = rel & (np.abs(rr_["arch"] - HOT) <= 0.05)
            grid["near"] += int(near.sum())
            for tag in ("col", "mix", "cb", "mixb"):
                hx = rr_[tag] >= HOT
                fl = (ha != hx) & rel
                grid[f"flip_{tag}"] += int(fl.sum())
                grid[f"miss_skip_{tag}"] += int((ha & ~hx & rel).sum())      # the archive says hot (skip), the live source does not: a trade the rule would skip is taken
                grid[f"extra_skip_{tag}"] += int((~ha & hx & rel).sum())     # the live source says hot, the archive not: a trade is skipped that the rule would take
                grid[f"near_flip_{tag}"] += int((fl & near).sum())
                if fl.any():
                    flip_coin[tag][s] = flip_coin[tag].get(s, 0) + int(fl.sum())
            for tag in ("col", "mix"):
                dd24 = np.abs(res[tag][1] - res["arch"][1])[rel]
                dd60 = np.abs(res[tag][0] - res["arch"][0])[rel]
                if len(dd24):
                    grid[f"d24_{tag}_max"] = max(grid[f"d24_{tag}_max"], int(dd24.max()))
                    grid[f"d60_{tag}_max"] = max(grid[f"d60_{tag}_max"], int(dd60.max()))
                if tag == "col" and len(dd24):
                    grid["d24_col_rel_max"] = max(grid["d24_col_rel_max"], float((dd24 / res["arch"][1][rel]).max()))
                    nz = res["arch"][0][rel] > 0
                    if nz.any():
                        grid["d60_col_rel_max"] = max(grid["d60_col_rel_max"], float((dd60[nz] / res["arch"][0][rel][nz]).max()))
            if sum(1 for _ in sigs.get(s, [])):
                for a, d, tn60, tnc24, r in sigs[s]:
                    if d != D:
                        continue
                    o = {}
                    for k, v in sc.items():
                        n60, n24 = counts(v, np.array([a], dtype=np.int64))
                        o[k] = (int(n60[0]), int(n24[0]))
                    rr = {k: (o[k][0] / (o[k][1] / 24) if o[k][1] else float("nan")) for k in o}
                    rows.append({"sym": s, "day": D, "sig_ms": a, "tab_n60": tn60, "tab_nc24": tnc24, **{f"{k}_n60": o[k][0] for k in o}, **{f"{k}_nc24": o[k][1] for k in o},
                                 **{f"{k}_l": round(rr[k], 4) for k in rr}, **{f"{k}_h3": int(rr[k] >= HOT) for k in rr}, "table_h3": r.get("h3")})
    gap_list.sort(reverse=True)
    res = {"days": days, "coins": len(syms), "grid": grid, "signals": rows, "day_totals": day_tot, "flip_coins": {t: dict(sorted(v.items(), key=lambda kv: -kv[1])[:15]) for t, v in flip_coin.items()}, "top_gaps": [{"n": g[0], "sym": g[1], "day": g[2], "from_ms": g[3], "to_ms": g[4]} for g in gap_list[:25]], "gap_groups": len(gap_list)}
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps({"grid": grid, "n_signals": len(rows), "day_totals": day_tot}, indent=1))


if __name__ == "__main__":
    main(*sys.argv[1:7])
