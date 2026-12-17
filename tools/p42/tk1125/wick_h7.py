#!/usr/bin/env python3
"""TK-1125 H7 (turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`, H7): the order is SIZED, and a fill COUNTS, only as a share of the notional PRINTED THROUGH the level.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимиток может быть сколько угодно много» · «помнишь что главное турбо скорость везде всегда?»

Paired on the FILLS of the v2 headline row (setting 3 of `v3-exit-return` fills: ladder A 40 / 55 / 80 sigma, 1-s range >= 1.5 sigma, exit = maker at the live Kalman centre, no clock; 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms): the same touch, the same exit, only the SIZE changes. A net in bps is
the same for any size (fees and P&L are proportional), so $ = net bps x size / 1e4; no impact is modelled.
P = the notional printed at or through the limit price within 1 s of the touch (`wick_h3.through`: the touch print included, a long counts prints <= the price, a short >= it). That is the most a resting order could have been filled by in that second; the queue is not modelled, so a share ALPHA of it stands for our place.
Rules (fixed before any H7 money was seen, the same for every coin, nothing fitted on money; ALPHA 10 % is the headline, 25 % a sensitivity):
  v2r  RECOUNT: the order is 500 $ as in v2; the fill counts ALPHA x P (at most 500 $), a fill under MINSIZE = 50 $ does not count ($0).
  h7   SIZED: before the touch the order size is S = min(SMAX, ALPHA x median P of the coin's OWN earlier fills closed by the window start D) with SMAX = 4 x 500 = 2 000 $; S < MINSIZE -> the coin is off in the window (no order); fewer than 5 earlier fills of the coin -> S = 500 $
       (the v2 size, the general approach). The fill then counts min(S, ALPHA x P of THIS touch): the order cannot be filled by more than printed. Sizes come from tape data before the decision only; P of the touch itself is only the fill model.
Output: h7-fills.csv.gz, one row per v2 headline fill with P, and per ALPHA the order size, the counted size of v2r and of h7. Usage: python wick_h7.py run <v3 kb dir> <out dir> [nproc]  (aggregation: wick_h7_agg.py)."""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import wick_h3 as h3
import wick_only as wo
from coin_fit import WARM, POS, MINKNOWN

HEAD = 3
ALPHAS = (0.10, 0.25)
SMAX = 4.0 * POS
MINSIZE = 0.1 * POS
TAGS = ("a10", "a25")


def order_size(p_hist, alpha):
    """The order size before a touch from the coin's earlier through-prints `p_hist` (>= MINKNOWN, else the v2 size); 0 = no order."""
    if len(p_hist) < MINKNOWN:
        return POS
    s = min(SMAX, alpha * float(np.median(p_hist)))
    return s if s >= MINSIZE else 0.0


def counted(size, alpha, P):
    """The size a fill counts: the order cannot be filled by more than alpha x P; under MINSIZE it does not count."""
    c = min(size, alpha * P)
    return c if c >= MINSIZE else 0.0


def coin_job(job):
    sym, coin, fills, wins = job
    tape = wo.Tape(sym)
    out, hist = [], []
    for _, w in wins.iterrows():
        D, wend = float(w["D"]), float(w["wend"])
        ff = fills[fills.D == D].sort_values("t_in")
        if ff.empty:
            continue
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if len(t) < 100:
            continue
        p = pe8.astype(np.float64) / 1e8
        ph = [q for q_t, q in hist if q_t <= D]
        sizes = [order_size(ph, a) for a in ALPHAS]
        new = []
        for r in ff.itertuples(index=False):
            i_in = int(np.searchsorted(t, float(r.t_in), side="left"))
            P = h3.through(t, p, nv, i_in, float(r.sd), float(r.p_in)) if i_in < len(t) else 0.0
            row = dict(coin=coin, sym=sym, D=D, k=int(r.k), vid=int(r.vid), rung=int(r.rung), d_sig=float(r.d_sig), sd=float(r.sd), t_in=float(r.t_in), p_in=float(r.p_in), t_out=float(r.t_out), p_out=float(r.p_out), how=int(r.how),
                       level=float(r.level), centre=float(r.centre), net=float(r.net), P=P, n_hist=len(ph))
            for tag, a, S in zip(TAGS, ALPHAS, sizes):
                row[f"S_{tag}"] = S
                row[f"v2r_{tag}"] = counted(POS, a, P)
                row[f"h7_{tag}"] = counted(S, a, P) if S > 0 else 0.0
            out.append(row)
            new.append((float(r.t_out), P))
        hist.extend(new)
    return sym, out, tape.fallback


def main():
    kb, outd = sys.argv[2], sys.argv[3]
    nproc = int(sys.argv[4]) if len(sys.argv) > 4 else 3
    os.makedirs(outd, exist_ok=True)
    f = pd.read_csv(f"{kb}/fills.csv.gz")
    f = f[f.setting == HEAD].copy()
    w = pd.read_csv(f"{kb}/windows.csv.gz")
    w = w[w.status == 0].sort_values(["coin", "D"])
    jobs = [(g.sym.iloc[0], int(coin), g, w[w.coin == coin]) for coin, g in f.groupby("coin")]
    jobs.sort(key=lambda j: -len(j[2]))
    t0 = time.time()
    rows, fb = [], 0
    with mp.Pool(nproc) as pool:
        for sym, o, fl in pool.imap_unordered(coin_job, jobs):
            rows.extend(o)
            fb += fl
            print(f"{sym} {len(o)} fills  {time.time() - t0:.0f} s", flush=True)
    df = pd.DataFrame(rows).sort_values(["coin", "t_in"])
    df.to_csv(f"{outd}/h7-fills.csv.gz", index=False)
    print(f"WALL run {time.time() - t0:.0f} s; fills {len(df)} of {len(f)} stored; tape fallbacks {fb}")


if __name__ == "__main__":
    if sys.argv[1] == "run":
        main()
    else:
        import wick_h7_agg
        wick_h7_agg.main(sys.argv[2:])
