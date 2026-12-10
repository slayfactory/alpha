#!/usr/bin/env python3
"""TK-986 liquidation part: counts of liquidation clusters (one fixed definition, no price outcome) in the compact hour files, per month, coin and BTC.

  python3 liq_clusters.py <liq all dir[,dir2]> <out md> <out csv>

Definition (stage 1b, critic round 15-16): per symbol, prints sorted by EVENT time E; a run = maximal chain of prints with gaps <= 30 s; the run is a CLUSTER when some print i has
E[i] - E[i-2] <= 60 s (>= 3 prints in 60 s); detection second = floor(E[i] / 1000) of the first such print (causal: needs the 3rd print); end anchor = E[last print] + 30 s.
(The second clause of the critic's text, the coin's 95th percentile of non-zero 60-s notional over the prior 7 days, is NOT used here: sampled hours have no 7-day history.)
Hours are joined only when consecutive files exist (a run touching a missing hour is flagged edge and kept; the count is a LOWER bound there). Files are bucketed by RECEIVE hour: late prints
(E in an earlier hour) sit in the next file, so each block of consecutive files is concatenated and sorted by E.
Outputs per month: hours, symbols seen, clusters, clusters per hour, symbols with >= 1 cluster, clusters of BTCUSDT, time from detection to the last print p25 / p50 / p75 / share < 5 s / share >= 300 s (the end anchor is last print + 30 s),
prints before detection (lead = detection - first print of the run, s), share of clusters in the top 3 days of the month.
"""
import csv
import datetime as dt
import glob
import os
import sys

import numpy as np
import pyarrow.parquet as pq


def blocks(files):
    names = sorted(os.path.basename(f)[:-8] for f in files)
    byn = {os.path.basename(f)[:-8]: f for f in files}
    cur, last = [], None
    for n in names:
        h = dt.datetime.strptime(n, "%Y-%m-%d_%H")
        if last is not None and h - last != dt.timedelta(hours=1):
            yield cur
            cur = []
        cur.append(byn[n])
        last = h
    if cur:
        yield cur


def runs_of(E, N):
    """E sorted ms, N notional -> list of (first_idx, last_idx, detect_idx or -1)."""
    out = []
    i0 = 0
    n = len(E)
    for i in range(1, n + 1):
        if i == n or E[i] - E[i - 1] > 30000:
            det = -1
            for k in range(i0 + 2, i):
                if E[k] - E[k - 2] <= 60000:
                    det = k
                    break
            out.append((i0, i - 1, det))
            i0 = i
    return out


def main():
    d, outmd, outcsv = sys.argv[1:4]
    files = sorted({os.path.basename(f): f for dd in d.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values())
    rows = []
    for blk in blocks(files):
        sym, E, N = [], [], []
        for f in blk:
            t = pq.read_table(f, columns=["sym", "event_time", "notional"]).to_pydict()
            sym += t["sym"]; E += t["event_time"]; N += t["notional"]
        sym = np.array(sym, dtype=object); E = np.array(E, dtype=np.int64); N = np.array(N)
        o = np.lexsort((E, sym))
        sym, E, N = sym[o], E[o], N[o]
        edges = np.flatnonzero(np.r_[True, sym[1:] != sym[:-1], True])
        t_first = int(E.min()) // 3_600_000 * 3_600_000
        t_last = (int(E.max()) // 3_600_000 + 1) * 3_600_000
        for a, b in zip(edges[:-1], edges[1:]):
            s = sym[a]
            for i0, i1, det in runs_of(E[a:b], N[a:b]):
                if det < 0:
                    continue
                e0, ed, e1 = int(E[a + i0]), int(E[a + det]), int(E[a + i1])
                rows.append(dict(sym=s, first=e0, detect=ed // 1000 * 1000, last=e1, end=e1 + 30000, prints=i1 - i0 + 1, notional=float(N[a + i0:a + i1 + 1].sum()),
                                 edge=int(e0 - 30000 < t_first or e1 + 30000 > t_last)))
    with open(outcsv, "w", newline="") as f:
        w = csv.DictWriter(f, list(rows[0]))
        w.writeheader(); w.writerows(rows)
    hours_by_m = {}
    for f in files:
        hours_by_m[os.path.basename(f)[:7]] = hours_by_m.get(os.path.basename(f)[:7], 0) + 1
    by = {}
    for r in rows:
        m = dt.datetime.fromtimestamp(r["detect"] / 1000, dt.timezone.utc).strftime("%Y-%m")
        by.setdefault(m, []).append(r)
    L = ["| month | hours read | clusters | per hour | coins with >= 1 | BTCUSDT clusters | detect -> last print p25 / p50 / p75 (s) | share < 5 s | share >= 300 s | detect - first print p50 (s) | prints per cluster p50 | top-3-day share |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for m in sorted(by):
        rs = by[m]
        dur = np.array([(r["last"] - r["detect"]) / 1000 for r in rs])
        lead = np.array([(r["detect"] - r["first"]) / 1000 for r in rs])
        pr = np.array([r["prints"] for r in rs])
        days = {}
        for r in rs:
            k = r["detect"] // 86_400_000
            days[k] = days.get(k, 0) + 1
        top3 = sum(sorted(days.values(), reverse=True)[:3]) / len(rs)
        h = hours_by_m.get(m, 0)
        L.append(f"| {m} | {h} | {len(rs)} | {len(rs) / max(h, 1):.1f} | {len({r['sym'] for r in rs})} | {sum(r['sym'] == 'BTCUSDT' for r in rs)} | "
                 f"{np.percentile(dur, 25):.0f} / {np.percentile(dur, 50):.0f} / {np.percentile(dur, 75):.0f} | {(dur < 5).mean():.2f} | {(dur >= 300).mean():.2f} | {np.percentile(lead, 50):.0f} | {np.percentile(pr, 50):.0f} | {top3:.2f} |")
    L.append("")
    L.append(f"clusters total {len(rows)}; edge-flagged (touch the first / last read hour) {sum(r['edge'] for r in rows)}; the end anchor (last print + 30 s) is 30 s after the last print column.")
    open(outmd, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main()
