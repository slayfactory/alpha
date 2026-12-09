#!/usr/bin/env python3
"""TK-973 capacity: slippage of a taker entry of size Q walking the CHFT L2 book state just before the break print.

  python3 book.py <npz dir> <raw dir> <out.csv> <SYM:def:k,...>     k events per (coin, definition) sampled with seed 973 (tick era: exact break ms)
Per event: best price on the taker side, slippage in bps of the VWAP vs best for Q = 0,1 / 0,25 / 0,5 / 1 / 1,5 / 3 M$, depth $ within 5 / 10 / 30 bps,
book health (snapshot seen, chain gaps before t). Hour files are downloaded on demand and deleted after use.
"""
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk932"))
import chft  # noqa: E402
import l2  # noqa: E402

H = 3_600_000


class Replay:
    """The book of one coin at ms t from CHFT hour files (diffs carry absolute level quantities): the previous hour and the hour of t are
    replayed in order up to t (exclusive). BTC hour files carry no snapshot (checked 09.12: event_type only «update»), so the book is warm —
    every level touched in the last 1–2 h is present; untouched deep levels are missing (slippage of large sizes is overstated, not understated)."""

    def __init__(self, mk, sym, raw, t):
        import datetime as dt
        self.book = l2.Book()
        self.paths, self.status = [], []
        for h in (t // H * H - H, t // H * H):
            x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
            p = f"{raw}/{mk}-{sym}-{x.date().isoformat()}-{x.hour:02d}.pq"
            st = "ok"
            if not os.path.exists(p):
                st, _ = chft.fetch(sym, x.date().isoformat(), x.hour, "orderbook", p, mk=mk)
            self.paths.append(p)
            self.status.append(st)
        self.snaps = self.book.snaps
        self.gaps = self.book.gaps

    def at(self, t):
        for p, st in zip(self.paths, self.status):
            if st == "ok":
                self.book.run(l2.load(p), until=t)
        return self.book

    def cleanup(self):
        for p in self.paths:
            if os.path.exists(p):
                os.remove(p)


QS = [100_000, 250_000, 500_000, 1_000_000, 1_500_000, 3_000_000]
BANDS = [5, 10, 30]


def walk(levels, q_usd):
    """levels: [(px, qty)] from the best outward → (vwap, filled $)."""
    got, cost, qty = 0.0, 0.0, 0.0
    for px, q in levels:
        v = px * q
        take = min(v, q_usd - got)
        cost += take
        qty += take / px
        got += take
        if got >= q_usd - 1e-6:
            break
    return (cost / qty if qty else float("nan")), got


def main(npz_dir, raw, out, spec):
    rng = np.random.default_rng(973)
    os.makedirs(raw, exist_ok=True)
    fo = open(out, "w", newline="")
    w = csv.writer(fo)
    w.writerow(["sym", "def", "dir", "t_ms", "entry", "best", "best_vs_entry_bps", "crossed", "gaps"] + [f"slip_{q}" for q in QS]
               + [f"fill_{q}" for q in QS] + [f"depth_{b}bps" for b in BANDS])
    for item in spec.split(","):
        sym, dn, k = item.split(":")
        z = np.load(f"{npz_dir}/{sym}.npz")
        di = list(z["defs"]).index(dn)
        ev = z["ev"]
        idx = np.nonzero((ev[:, 0] == di) & (ev[:, 2] == 1))[0]
        k = int(k)
        pick = np.sort(rng.choice(idx, size=min(k, len(idx)), replace=False)) if k < len(idx) else idx
        for i in pick:
            _, dr, _, te, e, _, _ = ev[i]
            te = int(te)
            rp = Replay("binance_futures", sym, raw, te)
            bk = rp.at(te)
            if not bk.a or not bk.b:
                w.writerow([sym, dn, int(dr), te, e / 1e8, "", "", len(bk.snaps), len(bk.gaps)] + [""] * (2 * len(QS) + len(BANDS)))
                rp.cleanup()
                continue
            px0 = e / 1e8      # levels on the wrong side of the break print are stale (a lost removal) → dropped and counted
            side = sorted((p, q) for p, q in bk.a.items() if p >= px0) if dr == 1 else sorted(((p, q) for p, q in bk.b.items() if p <= px0), reverse=True)
            crossed = (sum(1 for p in bk.a if p < px0) if dr == 1 else sum(1 for p in bk.b if p > px0))
            if not side:
                rp.cleanup()
                continue
            best = side[0][0]
            slips, fills = [], []
            for q in QS:
                vw, got = walk(side, q)
                slips.append(round((vw / best - 1) * 1e4 * dr, 3))
                fills.append(round(got))
            depth = []
            for bps in BANDS:
                lim = best * (1 + dr * bps / 1e4)
                depth.append(round(sum(p * q for p, q in side if (p <= lim if dr == 1 else p >= lim))))
            w.writerow([sym, dn, int(dr), te, e / 1e8, best, round((best / (e / 1e8) - 1) * 1e4 * dr, 2), crossed,
                        sum(1 for g in bk.gaps if g < te)] + slips + fills + depth)
            fo.flush()
            rp.cleanup()
    fo.close()


if __name__ == "__main__":
    main(*sys.argv[1:5])
