#!/usr/bin/env python3
"""TK-976 capacity: the CHFT L2 book (Binance USDT-M) at T − 2 s for sampled stamps (PREV |rate| ≥ 50 bps, tick era, seed 976).

  python3 cap.py <table.npz> <raw_dir> <out.csv> <k>
Per stamp, on the taker side of the receiver entry (long → asks): best, spread bps, $ within 5 / 10 / 30 bps, slippage bps of the VWAP vs best
for 1,5 / 10 / 50 / 250 k$; also the exit side (bids for a long) at T + 16 s. Book replay = previous hour + the hour of t (tk973 book.py rule:
no snapshot → warm book; untouched deep levels missing → large-size slippage overstated). Hour files are deleted after use.
"""
import csv
import datetime as dt
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk932"))
import chft  # noqa: E402
import l2  # noqa: E402
import stamp as S  # noqa: E402

H = 3_600_000
QS = [1_500, 10_000, 50_000, 250_000]
BANDS = [5, 10, 30]


def walk(levels, q_usd):
    got = cost = qty = 0.0
    for px, q in levels:
        take = min(px * q, q_usd - got)
        cost += take
        qty += take / px
        got += take
        if got >= q_usd - 1e-6:
            break
    return (cost / qty if qty else float("nan")), got


def book_at(sym, raw, t):
    bk = l2.Book()
    paths = []
    for h in (t // H * H - H, t // H * H):
        x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
        p = f"{raw}/binance_futures-{sym}-{x.date().isoformat()}-{x.hour:02d}.pq"
        st = "ok"
        if not os.path.exists(p):
            st, _ = chft.fetch(sym, x.date().isoformat(), x.hour, "orderbook", p, mk="binance_futures")
        paths.append((p, st))
    for p, st in paths:
        if st == "ok":
            bk.run(l2.load(p), until=t)
    return bk, paths


def side_stats(levels, dr):
    best = levels[0][0]
    row = [best]
    for q in QS:
        vw, got = walk(levels, q)
        row.append(round((vw / best - 1) * 1e4 * dr, 3) if got >= q - 1e-6 else "")
    for b in BANDS:
        lim = best * (1 + dr * b / 1e4)
        row.append(round(sum(p * q for p, q in levels if (p <= lim if dr == 1 else p >= lim))))
    return row


def main(tp, raw, out, k):
    os.makedirs(raw, exist_ok=True)
    syms, s, t, r, kk, iv, _ = S.load_table(tp)
    pr = S.prev_rate(s, r)
    a0, a1 = S.aday(S.TICK0) * S.D, (S.aday(S.TICK1) + 1) * S.D
    idx = np.nonzero((t >= a0) & (t < a1) & (np.abs(pr) >= 50e4))[0]
    rng = np.random.default_rng(976)
    pick = np.sort(rng.choice(idx, size=min(int(k), len(idx)), replace=False))
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "utc", "prev_bps", "ivh", "status", "gaps", "spread_bps"]
                   + [f"in_{x}" for x in ["best"] + [f"slip_{q}" for q in QS] + [f"depth_{b}" for b in BANDS]]
                   + [f"out_{x}" for x in ["best"] + [f"slip_{q}" for q in QS] + [f"depth_{b}" for b in BANDS]])
        for i in pick:
            sym = str(syms[s[i]])
            T = int(t[i]) * 60_000
            dr = 1 if pr[i] < 0 else -1
            utc = dt.datetime.fromtimestamp(T / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M")
            row = [sym, utc, round(pr[i] / 1e4, 1), int(iv[i])]
            bk, paths = book_at(sym, raw, T - 2_000)
            st = "/".join(x[1] for x in paths)
            if not bk.a or not bk.b:
                w.writerow(row + [st, len(bk.gaps), ""])
                for p, _ in paths:
                    if os.path.exists(p):
                        os.remove(p)
                continue
            ba, bb = min(bk.a), max(bk.b)
            spread = (ba / bb - 1) * 1e4
            asks = sorted((p, q) for p, q in bk.a.items() if p >= bb)
            bids = sorted(((p, q) for p, q in bk.b.items() if p <= ba), reverse=True)
            ins = side_stats(asks if dr == 1 else bids, dr)
            # exit side at T + 16 s (same hour files cover it unless the stamp is the hour start → book continues into hour T)
            bk2, paths2 = book_at(sym, raw, T + 16_000)
            if bk2.a and bk2.b:
                ba2, bb2 = min(bk2.a), max(bk2.b)
                outs = side_stats(sorted(((p, q) for p, q in bk2.b.items() if p <= ba2), reverse=True) if dr == 1
                                  else sorted((p, q) for p, q in bk2.a.items() if p >= bb2), -dr)
            else:
                outs = [""] * (1 + len(QS) + len(BANDS))
            w.writerow(row + [st, len(bk.gaps), round(spread, 2)] + ins + outs)
            f.flush()
            for p, _ in paths + paths2:
                if os.path.exists(p):
                    os.remove(p)
    print("done", len(pick))


if __name__ == "__main__":
    main(*sys.argv[1:5])
