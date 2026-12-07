#!/usr/bin/env python3
"""TK-956: the trimmed store against the full replay of the raw hours (kept with --keep-raw).

  python3 validate.py <rawdir> <outdir> <sym> <day> [step_ms=5000]

At every step the full book (tk930/l2.py over the raw orderbook hours) and the trimmed replay (book.py) are compared on every level within
±1,5 % of the full book's mid; also counted: frames where |mid − R| > 30 bps (the band guarantee does not hold there).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
import book  # noqa: E402
import l2  # noqa: E402
import pack  # noqa: E402
from extract import H, hname, ms  # noqa: E402


def main(raw, out, sym, day, step=5000):
    meta, c = pack.read(f"{out}/{sym}/{day}.t956")
    tick, qd, k0 = meta["tick"], meta["qd"], meta["k0"]
    d0 = ms(day)
    taus = list(range(d0 + 60_000, d0 + 24 * H, step))
    unv = meta["cov"]["unv"]
    gen = book.replay(c, taus)
    bk = l2.Book()
    n = bad = lev = skip = far = 0
    worst = []
    ai = 0
    at, alo, ahi = c["an_t"], c["an_lo"], c["an_hi"]
    for h in range(d0 - H, d0 + 24 * H, H):
        d_, hh = hname(h)
        p = f"{raw}/{sym}/{d_}-{hh:02d}-orderbook.pq"
        if not os.path.exists(p):
            bk = l2.Book()
            continue
        d = l2.load(p)
        for tau in [x for x in taus if h <= x < h + H] + [None]:
            if tau is None:
                bk.run(d)  # the rest of the hour (the warm-up hour has no frames)
                break
            bk.run(d, until=tau)
            _, tb, ta = next(gen)
            if any(u0 <= tau < u1 for u0, u1 in unv):
                skip += 1
                continue
            bb, ba = bk.best()
            if bb is None or ba is None:
                skip += 1
                continue
            m = (bb + ba) / 2
            lo, hi = m * 0.985, m * 1.015
            fb = {int(round(px / tick)) - k0: int(round(q * 10 ** qd)) for px, q in bk.b.items() if lo <= px <= hi}
            fa = {int(round(px / tick)) - k0: int(round(q * 10 ** qd)) for px, q in bk.a.items() if lo <= px <= hi}
            klo, khi = int(np.ceil(lo / tick)) - k0, int(np.floor(hi / tick)) - k0
            sb = {k: v for k, v in tb.items() if klo <= k <= khi}
            sa = {k: v for k, v in ta.items() if klo <= k <= khi}
            ai = int(np.searchsorted(at, tau, "left")) - 1
            if ai >= 0:
                R = (alo[ai] + ahi[ai]) / 2 + k0
                if abs(m / tick / R - 1) > 0.003:
                    far += 1
            n += 1
            lev += len(fb) + len(fa)
            if fb != sb or fa != sa:
                bad += 1
                diff = sum(1 for k in set(fb) | set(sb) if fb.get(k) != sb.get(k)) + sum(1 for k in set(fa) | set(sa) if fa.get(k) != sa.get(k))
                if len(worst) < 5:
                    worst.append((tau, diff, round(bb / tick) - k0, round(ba / tick) - k0, max(sb) if sb else None, min(sa) if sa else None,
                                  int((alo[ai] + ahi[ai]) / 2) if ai >= 0 else None, len(fb), len(sb), len(fa), len(sa)))
    print(f"{sym} {day}: frames {n} (skipped unverified/empty {skip}), levels compared {lev}, frames with any mismatch {bad}, "
          f"frames |mid−R|>30bps {far}, first mismatches {worst}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 5000)
