#!/usr/bin/env python3
"""TK-973 capacity: slippage of a taker entry of size Q walking the CHFT L2 book state just before the break print,
after the sweep (+5 / +250 ms) and at the stop of the cell T 30 / S 50 / H 60 (exit side).

  python3 book.py <npz dir> <raw dir> <out.csv> <SYM:def:k,...>     k events per (coin, definition) sampled with seed 973 (tick era: exact break ms)
Per event: best price on the taker side, slippage in bps of the VWAP vs best for Q = 0,1 / 0,25 / 0,5 / 1 / 1,5 / 3 M$, depth $ within 5 / 10 / 30 bps,
book health (snapshot seen, chain gaps before t). Hour files are downloaded on demand and deleted after use.
"""
import csv
import gc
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
        """book state at ms t (exclusive); calls must come with non-decreasing t (l2.Book.run resumes where it stopped)."""
        if not hasattr(self, "data"):
            self.data = [l2.load(p) for p, st in zip(self.paths, self.status) if st == "ok"]
        for d in self.data:
            self.book.run(d, until=t)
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


def side_levels(bk, dr):
    """taker side of direction dr (+1 buys asks, −1 sells bids), stale crossed levels dropped → [(px, qty)] best first, spread bps."""
    if not bk.a or not bk.b:
        return None, float("nan"), 0
    bb, ba = max(bk.b), min(bk.a)
    if dr == 1:
        side = sorted((p, q) for p, q in bk.a.items() if p > bb)
        crossed = sum(1 for p in bk.a if p <= bb)
    else:
        side = sorted(((p, q) for p, q in bk.b.items() if p < ba), reverse=True)
        crossed = sum(1 for p in bk.b if p >= ba)
    if not side:
        return None, float("nan"), crossed
    sp = (ba / bb - 1) * 1e4           # raw book spread (negative = stale crossed levels present)
    return side, sp, crossed


STAMPS = [("pre", -1), ("p5", 5), ("p250", 250)]   # book just before the break print, after the sweep (+5 / +250 ms) — critic F5
CELL = (30, 50, 60)


def main(npz_dir, raw, out, spec):
    rng = np.random.default_rng(973)
    os.makedirs(raw, exist_ok=True)
    fo = open(out, "w", newline="")
    w = csv.writer(fo)
    w.writerow(["sym", "def", "dir", "stamp", "t_ms", "e5", "best", "best_vs_e5_bps", "spread_bps", "crossed", "gaps"]
               + [f"slip_{q}" for q in QS] + [f"fill_{q}" for q in QS] + [f"depth_{b}bps" for b in BANDS])
    for item in spec.split(","):
        sym, dn, k = item.split(":")
        z = np.load(f"{npz_dir}/{sym}.npz")
        di = list(z["defs"]).index(dn)
        tick_rows = np.nonzero(z["has_tick"])[0]
        ci = [tuple(c) for c in z["cells"]].index(CELL)
        idx = np.nonzero((z["ev_def"] == di) & (z["ev_era"] == 1))[0]
        k = int(k)
        pick = np.sort(rng.choice(idx, size=min(k, len(idx)), replace=False)) if k < len(idx) else idx
        for i in pick:
            dr, t_b, e5 = int(z["ev_dir"][i]), int(z["ev_t_b"][i]), float(z["ev_e5"][i]) / 1e8
            r = int(np.searchsorted(tick_rows, i))
            stamps = [(nm, t_b + dt_, dr) for nm, dt_ in STAMPS]
            if r < len(tick_rows) and tick_rows[r] == i and z["main_kind"][r, ci] == 2:      # the stop of the cell T 30 / S 50 / H 60:
                stamps.append(("stop", t_b + int(z["main_off"][r, ci]) * 1000, -dr))       # exit side, second resolution
            rp = Replay("binance_futures", sym, raw, t_b)
            for nm, t, side_dr in stamps:
                if t // H > t_b // H:        # the stop may fall in a later hour: not replayed (counted as empty)
                    w.writerow([sym, dn, dr, nm, t, e5] + [""] * (5 + 2 * len(QS) + len(BANDS)))
                    continue
                bk = rp.at(t)
                side, sp, crossed = side_levels(bk, side_dr)
                if side is None:
                    w.writerow([sym, dn, dr, nm, t, e5, "", "", "", crossed, len(bk.gaps)] + [""] * (2 * len(QS) + len(BANDS)))
                    continue
                best = side[0][0]
                slips, fills = [], []
                for q in QS:
                    vw, got = walk(side, q)
                    slips.append(round((vw / best - 1) * 1e4 * side_dr, 3))
                    fills.append(round(got))
                depth = []
                for bps in BANDS:
                    lim = best * (1 + side_dr * bps / 1e4)
                    depth.append(round(sum(p * q for p, q in side if (p <= lim if side_dr == 1 else p >= lim))))
                w.writerow([sym, dn, dr, nm, t, e5, best, round((best / e5 - 1) * 1e4 * dr, 2), round(sp, 3), crossed,
                            sum(1 for g in bk.gaps if g < t)] + slips + fills + depth)
            fo.flush()
            rp.cleanup()
            rp.data = None          # the hour lists are GBs: free before the next event loads its own (OOM at 8 GB on 09.12)
            del rp
            gc.collect()
    fo.close()


if __name__ == "__main__":
    main(*sys.argv[1:5])
