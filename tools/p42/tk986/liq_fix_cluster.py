#!/usr/bin/env python3
"""TK-986 critic round 1 items 10-13: cluster rates by coin class, the two cluster definitions, and the false-end rate of the quiet rule (counts only, no price outcome).

  python3 liq_fix_cluster.py <liq all dir[,dir2,...]> <out md> <out json>        (srv, system python3, numpy + pyarrow)

Per BLOCK of consecutive hour files (files are bucketed by receive hour; a block is concatenated and sorted by event time E), per symbol:
  CHAIN cluster (stage 1b, liq_clusters.py): a run = maximal chain of prints with gaps <= 30 s; a cluster when some print k has E[k] - E[k-2] <= 60 s inside the run; detection = that print.
  SLIDING start (PS-1354 wording «>= 3 prints in 60 s»): print k with E[k] - E[k-2] <= 60 s whose predecessor k-1 does NOT satisfy it (gaps are not restricted).
  Quiet rule, false end: prints in cluster state (from the detection print to the last print of the run); for a quiet length q the end is declared at E[k] + q when the next print of the symbol is later than E[k] + q;
  the end is FALSE when that next print comes within W = 30 / 60 s after E[k] + q. Samples whose horizon passes the end of the block are dropped.
Coin classes: BTCUSDT; TOP20 = the 20 symbols with the most prints over all files (BTC excluded); REST. Rates per symbol-hour of block coverage; minute share = share of symbol-minutes of the class inside a cluster state
(detection second ... last print + 30 s).
"""
import datetime as dt
import glob
import json
import os
import sys
from collections import defaultdict

import numpy as np
import pyarrow.parquet as pq

QS = (5, 10, 30, 60, 120)
WS = (30, 60)


def blocks(files):
    names = sorted(os.path.basename(f)[:-8] for f in files)
    byn = {os.path.basename(f)[:-8]: f for f in files}
    cur, last = [], None
    for n in names:
        h = dt.datetime.strptime(n, "%Y-%m-%d_%H")
        if last is not None and h - last != dt.timedelta(hours=1):
            yield cur
            cur = []
        cur.append((n, byn[n]))
        last = h
    if cur:
        yield cur


def main():
    d, outmd, outjs = sys.argv[1:4]
    files = sorted({os.path.basename(f): f for dd in d.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values(), key=os.path.basename)
    # pass 1: prints per symbol
    tot = defaultdict(int)
    for f in files:
        t = pq.read_table(f, columns=["sym"]).column("sym").to_pylist()
        for s in t:
            tot[s] += 1
    top20 = {s for s, _ in sorted(((s, n) for s, n in tot.items() if s != "BTCUSDT"), key=lambda x: -x[1])[:20]}
    cls = lambda s: "BTC" if s == "BTCUSDT" else ("TOP20" if s in top20 else "REST")  # noqa: E731
    acc = defaultdict(lambda: dict(sym_hours=0.0, clusters=0, sliding=0, prints=0, minutes_in=0.0, fe={(q, w): [0, 0] for q in QS for w in WS}))
    base = {}
    sym_seen = defaultdict(set)
    for blk in blocks(files):
        cols = ["sym", "event_time"]
        tabs = [pq.read_table(f, columns=cols).to_pydict() for _, f in blk]
        sym = np.array([s for t in tabs for s in t["sym"]], dtype=object)
        E = np.array([e for t in tabs for e in t["event_time"]], dtype=np.int64)
        if len(E) == 0:
            continue
        h0 = dt.datetime.strptime(blk[0][0], "%Y-%m-%d_%H").replace(tzinfo=dt.timezone.utc).timestamp() * 1000
        h1 = dt.datetime.strptime(blk[-1][0], "%Y-%m-%d_%H").replace(tzinfo=dt.timezone.utc).timestamp() * 1000 + 3_600_000
        nh = len(blk)
        month = blk[-1][0][:7]
        o = np.lexsort((E, sym)); sym, E = sym[o], E[o]
        bounds = np.flatnonzero(np.concatenate([[True], sym[1:] != sym[:-1], [True]]))
        for a, b in zip(bounds[:-1], bounds[1:]):
            s = sym[a]; e = E[a:b]; n = b - a
            c = cls(s)
            for key in ((c, month), (c, "all")):
                A = acc[key]; A["sym_hours"] += nh; A["prints"] += n
            sym_seen[c].add(s)
            if n < 3:
                continue
            gap = np.diff(e)
            runid = np.concatenate([[0], np.cumsum(gap > 30000)])
            qual = np.zeros(n, bool)
            qual[2:] = (e[2:] - e[:-2] <= 60000)
            sq = qual.copy(); sq[1:] &= ~qual[:-1]
            n_sliding = int(sq.sum())
            qs = np.flatnonzero(qual & (runid == np.concatenate([[0, 0], runid[:-2]])))
            if len(qs) == 0:
                for key in ((c, month), (c, "all")):
                    acc[key]["sliding"] += n_sliding
                continue
            starts = np.flatnonzero(np.concatenate([[True], gap > 30000])); ends = np.concatenate([starts[1:] - 1, [n - 1]])
            pos = np.searchsorted(qs, starts)
            ok = pos < len(qs)
            det = np.full(len(starts), -1, np.int64)
            det[ok] = qs[np.minimum(pos[ok], len(qs) - 1)]
            valid = (det >= 0) & (det <= ends)
            det_i = det[valid]; last_i = ends[valid]
            ncl = int(valid.sum())
            mins = float(((e[last_i] + 30000 - e[det_i]) / 60000.0).sum()) if ncl else 0.0
            for key in ((c, month), (c, "all")):
                A = acc[key]; A["clusters"] += ncl; A["sliding"] += n_sliding; A["minutes_in"] += mins
            if False:
                t0 = dt.datetime(2025, 10, 10, 20, 30, tzinfo=dt.timezone.utc).timestamp() * 1000
                t1 = t0 + 20 * 60000
                m = (e >= t0) & (e < t1)
                base[s] = dict(prints=int(m.sum()), chain_clusters=int(((e[det_i] >= t0) & (e[det_i] < t1)).sum()), sliding_starts=int((sq & m).sum()))
            if ncl == 0:
                continue
            instate = np.zeros(n + 1, np.int64)
            np.add.at(instate, det_i, 1); np.add.at(instate, last_i + 1, -1)
            ins = np.cumsum(instate)[:n] > 0
            k = np.flatnonzero(ins)
            nxt = np.full(n, np.inf)
            nxt[:-1] = np.diff(e)
            for key in ((c, month), (c, "all")):
                A = acc[key]
                for q in QS:
                    for w in WS:
                        hor = (q + w) * 1000
                        okk = k[(e[k] + hor <= h1)]
                        g = nxt[okk] / 1000.0
                        elig = g > q
                        A["fe"][(q, w)][0] += int(elig.sum()); A["fe"][(q, w)][1] += int((elig & (g <= q + w)).sum())
    out = {}
    lines = ["| class | month | symbols | prints per symbol-hour | chain clusters per symbol-hour | sliding starts per symbol-hour | share of symbol-minutes in a cluster state |", "|---|---|---|---|---|---|---|"]
    for (c, m) in sorted(acc, key=lambda x: (x[1] != "all", x[1], x[0])):
        if m not in ("all", "2025-11", "2026-09"):
            continue
        A = acc[(c, m)]
        sh = A["sym_hours"]
        lines.append(f"| {c} | {m} | {len(sym_seen[c])} | {A['prints'] / sh:.2f} | {A['clusters'] / sh:.3f} | {A['sliding'] / sh:.3f} | {A['minutes_in'] / (sh * 60):.4f} |")
        out[f"{c} {m}"] = dict(sym_hours=sh, prints=A["prints"], clusters=A["clusters"], sliding=A["sliding"], minutes_in=A["minutes_in"])
    lines += ["", "False-end rate of the quiet rule: share of ends declared at E + q (next print later than E + q) followed by a print within W s; n = ends declared.", "",
              "| class | month | q (s) | W = 30 s: false / n | W = 60 s: false / n |", "|---|---|---|---|---|"]
    for (c, m) in sorted(acc, key=lambda x: (x[1] != "all", x[1], x[0])):
        if m not in ("all", "2025-11", "2026-09"):
            continue
        for q in QS:
            a30, f30 = acc[(c, m)]["fe"][(q, 30)]
            a60, f60 = acc[(c, m)]["fe"][(q, 60)]
            lines.append(f"| {c} | {m} | {q} | {f30 / max(a30, 1):.3f} / {a30} | {f60 / max(a60, 1):.3f} / {a60} |")
            out[f"fe {c} {m} q{q}"] = dict(n=a30, f30=f30, f60=f60)
    lines += ["", "Baseline: see liq_fix_base.py"]
    open(outmd, "w").write("\n".join(lines) + "\n")
    out["baseline_2025-10-10"] = base
    json.dump(out, open(outjs, "w"), indent=1, default=str)
    print("\n".join(lines))


if __name__ == "__main__":
    main()
