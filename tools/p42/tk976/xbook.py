#!/usr/bin/env python3
"""TK-976 handoff 10.12 step 4: book cross-check of the tape fill. For k sampled stop exits (≥ 100 bps, stop 100, triggered after T,
1 500 $ entry complete; seed 976) the CHFT L2 book (Binance USDT-M) at trigger + 4 ms: walk the exit side (bids for a long) for 1 500 / 10 000 $
→ book VWAP move vs the entry VWAP (bps), next to the tape VWAP move at 4 ms (stamp.py fill). Book rule as cap.py (previous hour + hour,
warm book without a snapshot: untouched deep levels missing → large-size book slippage overstated).
CHFT depth arrives in ≈ 50-ms batches (measured 10.12: median gap 52 ms near a trigger), so the book «at trigger + 4 ms» is the state before the
sweep; second row «next» = the book after the first depth batch at or after trigger + 4 ms (lag in ms recorded), with the tape walk
started at the same instant b (critic FIX 4: separates the tape-model bias from the extra drop during the batch lag).

  python3 xbook.py <table.npz> <pred.npz> <fill_dir> <raw_dir> <out.csv> <k>
"""
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk932"))
import cap  # noqa: E402
import chft  # noqa: E402
import fillrep as FR  # noqa: E402
import l2  # noqa: E402
import stamp as S  # noqa: E402
import ticks as TK  # noqa: E402

LAT = 4


def book2(sym, raw, at):
    """(book with every depth batch < at, hour paths, book after the first batch with event ms ≥ at; .t = that batch's ms)."""
    import datetime as dt
    H = cap.H
    bk = l2.Book()
    paths, loaded = [], []
    for h in (at // H * H - H, at // H * H):
        x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
        p = f"{raw}/binance_futures-{sym}-{x.date().isoformat()}-{x.hour:02d}.pq"
        st = "ok" if os.path.exists(p) else chft.fetch(sym, x.date().isoformat(), x.hour, "orderbook", p, mk="binance_futures")[0]
        paths.append((p, st))
        if st == "ok":
            loaded.append(l2.load(p))
    for d in loaded:
        bk.run(d, until=at)
    snap = (dict(bk.b), dict(bk.a))
    nxt = None
    if loaded:
        tl = loaded[-1]["t"]
        later = tl[tl >= at]
        if len(later):
            t1 = int(later.min())
            bk.run(loaded[-1], until=t1 + 1)
            nxt = l2.Book()
            nxt.b, nxt.a, nxt.t = dict(bk.b), dict(bk.a), t1
    first = l2.Book()
    first.b, first.a, first.gaps = snap[0], snap[1], bk.gaps
    return first, paths, nxt


def side_row(X, i, d, b):
    ba, bb = min(b.a), max(b.b)
    lv = (sorted(((p, q) for p, q in b.b.items() if p <= ba), reverse=True) if d == 1
          else sorted((p, q) for p, q in b.a.items() if p >= bb))
    best = lv[0][0]
    res = []
    for z, Q in ((1, 1_500.0), (2, 10_000.0)):
        vw, got = cap.walk(lv, Q)
        pe = X["ent"][i, z, 0] / 1e8
        ok = X["ent"][i, z, 2] == 1
        tape = X["out"][i, z, 1, 1, 0] if ok else np.nan
        book = d * (vw / pe - 1) * 1e4 if ok and got >= Q - 1e-6 else np.nan
        res += [round(float(tape), 2), round(float(book), 2)]
        if z == 2:
            res.append(round(got))
    lim = best * (1 - d * 10 / 1e4)
    dep = sum(p * q for p, q in lv if (p >= lim if d == 1 else p <= lim))
    pe1 = X["ent"][i, 1, 0] / 1e8
    return [best, round(d * (best / pe1 - 1) * 1e4, 2), round((ba / bb - 1) * 1e4, 2)] + res + [round(dep)]


def tape_at(sym, T, d, b, X, i):
    """tape walk of the exit (opposite-aggressor prints from ms b) for 1 500 / 10 000 $ vs the entry VWAP of that size, bps."""
    sp = TK.Ticks(sym, keep=2, qty=True).span(T - 2 * S.MIN, T + S.FILL_SPAN + S.MIN)
    res = []
    for z, Q in ((1, 1_500.0), (2, 10_000.0)):
        if sp is None or X["ent"][i, z, 2] != 1:
            res.append("")
            continue
        t, p, sd, _, q = sp
        vw = S._consume(t, p, sd, q, 0, b, -d, Q, T + S.FILL_SPAN, T)[0]
        res.append(round(float(d * (vw / X["ent"][i, z, 0] - 1) * 1e4), 2))
    return res


def main(tp, predp, fd, raw, outp, k):
    os.makedirs(raw, exist_ok=True)
    X = FR.load(tp, predp, fd)
    o = X["out"][:, 1, 1, 1]                                   # 1 500 $, stop 100, 4 ms
    cand = np.nonzero((np.abs(X["v"]) >= 100) & (X["ent"][:, 1, 2] == 1) & (o[:, 2] >= 0) & ~np.isnan(o[:, 0]))[0]
    rng = np.random.default_rng(976)
    pick = np.sort(rng.choice(cand, size=min(int(k), len(cand)), replace=False))
    with open(outp, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["coin", "T_ms", "pred_bps", "side", "trig_ms", "status", "gaps", "mode", "lag_ms", "best_exit", "best_vs_entry_bps", "spread_bps",
                    "tape_1500", "book_1500", "tape_10000", "book_10000", "book_got_10000", "depth_exit_10bps_usd",
                    "tape_at_b_1500", "tape_at_b_10000"])
        for i in pick:
            sym = str(X["coin"][i])
            T = int(X["t"][i]) * 60_000
            d = int(X["d"][i])
            tr = int(o[i, 2])
            at = T + tr + LAT
            bk, paths, nxt = book2(sym, raw, at)
            st = "/".join(x[1] for x in paths)
            row = [sym, T, round(X["v"][i], 1), d, tr, st, len(bk.gaps)]
            for mode, b in (("at", bk), ("next", nxt)):
                if b is None or not b.a or not b.b:
                    w.writerow(row + [mode])
                    continue
                same = []
                if mode == "next":
                    same = tape_at(sym, T, d, int(b.t), X, i)
                w.writerow(row + [mode, (b.t - at) if mode == "next" and b.t is not None else 0] + side_row(X, i, d, b) + same)
            f.flush()
            for p, _ in paths:
                if os.path.exists(p):
                    os.remove(p)
    print("done", len(pick), "of", len(cand))


if __name__ == "__main__":
    main(*sys.argv[1:7])
