#!/usr/bin/env python3
"""TK-1125 H5, second form: a VIRTUAL LIMIT that fires only when the last second moved more than the coin's own running quantile (turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`, H5:
«a virtual limit that fires only when the last second moved more than the coin's own running quantile»).

Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» ·
«свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно».

Paired on the FILLS of the v2 headline row (setting 3 of `wick-only-v3/kb/fills.csv.gz`, as `wick_h4.py`): the touch of a ladder rung is the TRIGGER of the virtual limit, checked AT the touch (not for a stretch of time as the v3 trigger was).
At the touch print i (time t, side sd) the coin's own state is read from its tape before the touch:
  m   = the move of the last second toward the rung: sd x (P(t - 1 s) - p[i]) (price units; P(x) = the last print at or before x); > 0 = the price came down (a long) / up (a short) into the level.
  Q_q = the q-quantile of the coin's own 1-s moves |P(x) - P(x - 1 s)| over the 30 min before the touch (sampled every second at x = t - 1 s, t - 2 s ... t - 1800 s; the 'running quantile').
  The virtual limit FIRES when m > Q_q (q in {0.90, 0.99}); then the order goes out and executes as a TAKER at the first print 4 ms after the touch (3.5 bps), fillability as `wick_h3.through` (500 $ printed at or through the entry price in 1 s);
  when it does not fire the touch is not taken ($0). The exit stays the v2 exit of the fill (the maker at the live Kalman centre). Not a registered trial: 2 quantiles = 2 trials.
Usage: python wick_h5q.py run <v3 kb dir (fills.csv.gz, windows.csv.gz)> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import wick_only as wo
import wick_h3 as h3
from coin_fit import WARM, POS, MK, TK

HEAD = 3
QS = (0.90, 0.99)
HIST_S = 1800                                          # seconds of the coin's own tape the running quantile is read from


def last_print(t, p, x):
    """The last print at or before each time in x (the first print for a time before the tape)."""
    j = np.searchsorted(t, x, side="right") - 1
    return p[np.clip(j, 0, len(p) - 1)]


def move_state(t, p, t_in, i_in, sd):
    """-> (m, [Q_q for q in QS], n samples): the move of the last second toward the rung and the coin's own running quantiles, from prints before the touch."""
    m = sd * (float(last_print(t, p, np.array([t_in - 1000.0]))[0]) - float(p[i_in]))
    x = t_in - 1000.0 * np.arange(1, HIST_S + 1)
    x = x[x - 1000.0 >= t[0]]                          # samples whose second starts inside the tape slice
    if len(x) < 60:
        return m, [np.inf] * len(QS), len(x)
    mv = np.abs(last_print(t, p, x) - last_print(t, p, x - 1000.0))
    return m, [float(np.quantile(mv, q)) for q in QS], len(x)


def sim_fill(t, p, nv, f):
    """One v2 fill -> per quantile (fired, entered, net bps, entry time, entry price) + (m, Q list, n samples)."""
    sd, p_in, t_in, p_out, t_out, fee_out = f["sd"], f["p_in"], f["t_in"], f["p_out"], f["t_out"], f["fee_out"]
    i_in = int(np.searchsorted(t, t_in, side="left"))
    i_out = int(np.searchsorted(t, t_out, side="left"))
    R = len(QS)
    fired = np.zeros(R, bool)
    ent = np.zeros(R, bool)
    net = np.zeros(R)
    te = np.full(R, np.nan)
    pe = np.full(R, np.nan)
    if i_in >= len(t) or i_out <= i_in:
        return fired, ent, net, te, pe, np.nan, [np.nan] * R, 0
    m, Qs, ns = move_state(t, p, t_in, i_in, sd)
    i_e = int(np.searchsorted(t, t_in + wo.LAT, side="left"))
    for r in range(R):
        if not m > Qs[r]:
            continue
        fired[r] = True
        if i_e >= i_out:
            continue
        p_e = float(p[i_e])
        if h3.through(t, p, nv, i_e, sd, p_e) < POS:
            continue
        ent[r] = True
        te[r], pe[r] = float(t[i_e]), p_e
        net[r] = sd * (p_out - p_e) / p_e * 1e4 - TK - fee_out
    return fired, ent, net, te, pe, m, Qs, ns


def coin_job(job):
    sym, coin, fills, wins = job
    tape = wo.Tape(sym)
    out = []
    for _, w in wins.iterrows():
        D, wend = float(w["D"]), float(w["wend"])
        ff = fills[fills.D == D].sort_values("t_in")
        if ff.empty:
            continue
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if len(t) < 100:
            continue
        p = pe8.astype(np.float64) / 1e8
        for r in ff.itertuples(index=False):
            f = dict(sd=float(r.sd), p_in=float(r.p_in), t_in=float(r.t_in), p_out=float(r.p_out), t_out=float(r.t_out))
            gross = f["sd"] * (f["p_out"] - f["p_in"]) / f["p_in"] * 1e4 - MK
            f["fee_out"] = MK if abs(gross - MK - float(r.net)) < abs(gross - TK - float(r.net)) else TK
            fired, ent, net, te, pe, m, Qs, ns = sim_fill(t, p, nv, f)
            row = dict(coin=coin, sym=sym, D=D, k=int(r.k), vid=int(r.vid), rung=int(r.rung), d_sig=float(r.d_sig), sd=f["sd"], t_in=f["t_in"], p_in=f["p_in"], level=float(r.level), centre=float(r.centre),
                       t_out_v2=f["t_out"], p_out_v2=f["p_out"], net_v2=float(r.net), fee_out_v2=f["fee_out"], m_last_s=m, n_hist=ns)
            for q in range(len(QS)):
                row[f"fired{q}"] = bool(fired[q])
                row[f"ent{q}"] = bool(ent[q])
                row[f"n{q}"] = float(net[q])
                row[f"t_e{q}"] = float(te[q])
                row[f"p_e{q}"] = float(pe[q])
                row[f"Q{q}"] = Qs[q]
            out.append(row)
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
    df = pd.DataFrame(rows)
    df.to_csv(f"{outd}/h5q-fills.csv.gz", index=False)
    print(f"WALL runq {time.time() - t0:.0f} s; fills {len(df)}; fired {[int(df[f'fired{q}'].sum()) for q in range(len(QS))]}; entered {[int(df[f'ent{q}'].sum()) for q in range(len(QS))]}; tape fallbacks {fb}")


if __name__ == "__main__":
    main()
