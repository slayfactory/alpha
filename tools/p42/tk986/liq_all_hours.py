#!/usr/bin/env python3
"""TK-985 audit, liquidation part: properties of ALL compact CHD liquidation hour files that stage TK-931 extracted (srv /data/tk931/liq/all/<YYYY-MM-DD_HH>.parquet).

  python3 liq_all_hours.py <liq all dir[,dir2]> <coverage.csv[,fresh.csv]> <out hours.csv> <out months.md>

Per hour file: rows, symbols, same-symbol consecutive print gaps by event_time (< 1000 ms / 1000-1100 ms / >= 1100 ms), receive lag (recv_ms - event_time) p50 / p95 / max,
event_time - trade_time p50 / max, share of prints whose event second lies in the file's own hour, objects count of the status API (coverage.csv `liquidations`) vs symbols in the file.
Aggregates by month: hours, prints, notional (quote), saturated share (gap < 1100 ms to the previous print of the same symbol), receive lag p50 of hour medians / p95 of hour p95 / max.
The hour of a file = RECEIVE hour (the vendor buckets by receive time): «late» = event second in an earlier hour.
"""
import csv
import datetime as dt
import glob
import os
import sys

import numpy as np
import pyarrow.parquet as pq


def main():
    d, cov, outh, outm = sys.argv[1:5]
    covmap = {}
    for cf in cov.split(","):
        for r in csv.DictReader(open(cf)):
            covmap[r["hour"]] = int(r["liquidations"] or 0)
    files = sorted({os.path.basename(f): f for dd in d.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values(), key=os.path.basename)
    rows = []
    for f in files:
        h = os.path.basename(f)[:-8].replace("_", " ")
        t = pq.read_table(f, columns=["sym", "event_time", "trade_time", "recv_ms", "notional"]).to_pydict()
        n = len(t["sym"])
        if n == 0:
            rows.append(dict(hour=h, rows=0, syms=0, status_objs=covmap.get(h, -1)))
            continue
        sym = np.array(t["sym"], dtype=object)
        E = np.array(t["event_time"], dtype=np.int64)
        T = np.array(t["trade_time"], dtype=np.int64)
        R = np.array(t["recv_ms"], dtype=np.int64)
        nt = np.array(t["notional"], dtype=np.float64)
        o = np.lexsort((E, sym))
        s2, e2 = sym[o], E[o]
        same = s2[1:] == s2[:-1]
        g = (e2[1:] - e2[:-1])[same]
        hs = dt.datetime.strptime(h, "%Y-%m-%d %H").replace(tzinfo=dt.timezone.utc).timestamp() * 1000
        late = (E < hs).mean()
        lag = R - E
        rows.append(dict(hour=h, rows=n, syms=len(set(t["sym"])), status_objs=covmap.get(h, -1), gaps=len(g), lt1000=int((g < 1000).sum()), g1000_1100=int(((g >= 1000) & (g < 1100)).sum()),
                         ge1100=int((g >= 1100).sum()), lag_p50=float(np.percentile(lag, 50)), lag_p95=float(np.percentile(lag, 95)), lag_max=float(lag.max()),
                         e_minus_t_p50=float(np.percentile(E - T, 50)), e_minus_t_max=float((E - T).max()), late_share=round(float(late), 4), notional=float(nt.sum()),
                         max_per_sec=int(np.bincount((E // 1000 - (E // 1000).min()).astype(np.int64)).max())))
    keys = ["hour", "rows", "syms", "status_objs", "gaps", "lt1000", "g1000_1100", "ge1100", "lag_p50", "lag_p95", "lag_max", "e_minus_t_p50", "e_minus_t_max", "late_share", "notional", "max_per_sec"]
    with open(outh, "w", newline="") as f:
        w = csv.DictWriter(f, keys)
        w.writeheader()
        w.writerows(rows)
    mon = {}
    for r in rows:
        if r["rows"]:
            mon.setdefault(r["hour"][:7], []).append(r)
    lines = ["| month | hours | prints | notional (M$ quote) | same-symbol gaps | gap < 1000 ms | gap 1000-1100 ms (saturated) | sat. share | receive lag p50 of hour medians (s) | p95 of hour p95 (s) | max (s) | hours with syms == status objects |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    tot = dict(h=0, n=0, g=0, l=0, s=0)
    for m in sorted(mon):
        rs = mon[m]
        g = sum(r["gaps"] for r in rs)
        l = sum(r["lt1000"] for r in rs)
        s = sum(r["g1000_1100"] for r in rs)
        eq = sum(1 for r in rs if r["syms"] == r["status_objs"])
        lines.append(f"| {m} | {len(rs)} | {sum(r['rows'] for r in rs)} | {sum(r['notional'] for r in rs) / 1e6:.1f} | {g} | {l} | {s} | {s / max(1, g):.3f} | {np.median([r['lag_p50'] for r in rs]) / 1000:.1f} | "
                     f"{np.percentile([r['lag_p95'] for r in rs], 95) / 1000:.1f} | {max(r['lag_max'] for r in rs) / 1000:.0f} | {eq}/{len(rs)} |")
        tot["h"] += len(rs); tot["n"] += sum(r["rows"] for r in rs); tot["g"] += g; tot["l"] += l; tot["s"] += s
    lines.append(f"| all | {tot['h']} | {tot['n']} | | {tot['g']} | {tot['l']} | {tot['s']} | {tot['s'] / max(1, tot['g']):.3f} | | | | |")
    empty = [r["hour"] for r in rows if not r["rows"]]
    lines += ["", f"Files read: {len(files)}; files with 0 rows: {len(empty)} {empty[:10]}"]
    open(outm, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
