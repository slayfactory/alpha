#!/usr/bin/env python3
"""TK-1125 hypothesis H4: a VIRTUAL entry that waits for a stall (turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`, H4).

Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» ·
«свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно».

Mechanism (H4): on an overshooting coin the rung sits mid-leg and the price goes on in the same direction for seconds; a taker entry 4 ms after the first 1 s / 3 s with no new extreme enters nearer the tip of the leg
(the critic's seen data: AGT +891 / +1 016 $ of entry price over 109 base fills, Q +440 $ at 10 s; it loses where the first touch is the tip: BR, IRYS, UAI, ARIA, BULLA).
Seen data only (the v2 / v3 frozen windows), a DESCRIPTION, not a registered trial. Paired on the FILLS of the v2 headline row (setting 3 of `wick-only-v3/kb/fills.csv.gz`: ladder A 40 / 55 / 80 sigma, moving gate 1-s range >= 1.5 sigma,
exit = a maker at the live Kalman centre, no clock): the entry changes, the exit stays the v2 exit of the fill (the maker order at the live centre does not depend on when the position was opened); no re-fill after an early exit.
500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms order delay.

Entry modes of every fill (net with the v2 exit; a mode that does not enter = $0, `ent` False):
  touch    the ladder limit as filled (maker 1.4 bps) = v2
  stall1s / stall3s   a taker 4 ms after the first 1 s / 3 s with no new extreme after the touch (taker 3.5 bps; not entered when the v2 exit comes first)
  wait1s / wait3s     CONTROLS, not choices: a taker 1 s / 3 s + 4 ms after the touch whatever the price did (the stall condition removed) - what the stall adds over a plain wait of the same length
FILLABILITY (turbo-critic F7 / H7, as `wick_h3.py`): an entry counts only if the notional printed at or through its price within 1 s of the entry print is >= the order size (500 $).
The per-coin choice (H4 itself): at a window start D the coin's entry mode = the argmax of the net $ of ITS OWN earlier fills (closed by D) over {touch, stall1s, stall3s}, ties -> touch; fewer than MINKNOWN = 5 earlier fills -> touch.
Nothing is pooled across coins.
Usage: python wick_h4.py run <v3 kb dir (fills.csv.gz, windows.csv.gz)> <out dir> [nproc]"""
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
from coin_fit import WARM, POS, MK, TK, MINKNOWN

HEAD = 3                                              # the v2 headline setting id in the v3 kb fills
MODES = ("touch", "stall1s", "stall3s", "wait1s", "wait3s")
CHOICE = 3                                            # the first CHOICE modes are choices of the per-coin rule; the rest are controls
STALL = {1: 1000, 2: 3000}
WAIT = {3: 1000, 4: 3000}


def sim_fill(t, p, nv, f):
    """One v2 fill -> per mode (5): entered, entry index, net bps (v2 exit), entry time / price."""
    sd, p_in, t_in, p_out, t_out, fee_out = f["sd"], f["p_in"], f["t_in"], f["p_out"], f["t_out"], f["fee_out"]
    i_in = int(np.searchsorted(t, t_in, side="left"))
    i_out = int(np.searchsorted(t, t_out, side="left"))
    M = len(MODES)
    ent = np.zeros(M, bool)
    net = np.zeros(M)
    te = np.full(M, np.nan)
    pe = np.full(M, np.nan)
    if i_in >= len(t) or i_out <= i_in:
        return ent, net, te, pe
    for m in range(M):
        if m == 0:
            i_e, p_e, fee_in = i_in, p_in, MK
        else:
            if m in STALL:
                i_e = h3.stall_entry(t, p, i_in, i_out, sd, STALL[m])
            else:
                i_e = int(np.searchsorted(t, t_in + WAIT[m] + wo.LAT, side="left"))
                if i_e >= i_out:
                    i_e = -1
            if i_e < 0:
                continue
            p_e, fee_in = float(p[i_e]), TK
        if h3.through(t, p, nv, i_e, sd, p_e) < POS:
            continue
        ent[m] = True
        te[m], pe[m] = float(t[i_e]), p_e
        net[m] = sd * (p_out - p_e) / p_e * 1e4 - fee_in - fee_out
    return ent, net, te, pe


def pick(hist, D, nmin=MINKNOWN):
    """The coin's entry mode at D from its earlier fills (dicts: t_out, net[5]): the argmax of the summed net over the CHOICE modes (ties -> touch); < nmin earlier fills -> touch. -> (mode, n earlier)."""
    h = [q for q in hist if q["t_out"] <= D]
    if len(h) < nmin:
        return 0, len(h)
    S = np.array([q["net"][:CHOICE] for q in h]).sum(0)
    return int(np.argmax(S)), len(h)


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
        m_pick, nh = pick(hist, D)
        new = []
        for r in ff.itertuples(index=False):
            f = dict(sd=float(r.sd), p_in=float(r.p_in), t_in=float(r.t_in), p_out=float(r.p_out), t_out=float(r.t_out), how=int(r.how), centre=float(r.centre))
            gross = f["sd"] * (f["p_out"] - f["p_in"]) / f["p_in"] * 1e4 - MK
            f["fee_out"] = MK if abs(gross - MK - float(r.net)) < abs(gross - TK - float(r.net)) else TK       # the stored `how` is 0 on every row: the exit leg is read from the stored net (as wick_h3)
            ent, net, te, pe = sim_fill(t, p, nv, f)
            chk = gross - f["fee_out"]
            taken = bool(ent[m_pick])
            row = dict(coin=coin, sym=sym, D=D, k=int(r.k), vid=int(r.vid), rung=int(r.rung), d_sig=float(r.d_sig), sd=f["sd"], t_in=f["t_in"], p_in=f["p_in"], level=float(r.level), centre=f["centre"],
                       t_out_v2=f["t_out"], p_out_v2=f["p_out"], how_v2=f["how"], net_v2=float(r.net), chk_v2=chk, fee_out_v2=f["fee_out"], n_hist=nh, mode=m_pick, taken=taken,
                       t_e=float(te[m_pick]) if taken else np.nan, p_e=float(pe[m_pick]) if taken else np.nan, net_h4=float(net[m_pick]) if taken else 0.0)
            for m in range(len(MODES)):
                row[f"ent{m}"] = bool(ent[m])
                row[f"n{m}"] = float(net[m])
                row[f"imp{m}"] = float(f["sd"] * (f["p_in"] - pe[m]) / f["p_in"] * 1e4) if ent[m] else np.nan      # the entry price against the touch price, bps (positive = better)
            out.append(row)
            new.append(dict(t_out=f["t_out"], net=net))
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
    jobs = []
    for coin, g in f.groupby("coin"):
        jobs.append((g.sym.iloc[0], int(coin), g, w[w.coin == coin]))
    jobs.sort(key=lambda j: -len(j[2]))
    t0 = time.time()
    rows, fb = [], 0
    with mp.Pool(nproc) as pool:
        for sym, o, fl in pool.imap_unordered(coin_job, jobs):
            rows.extend(o)
            fb += fl
            print(f"{sym} {len(o)} fills  {time.time() - t0:.0f} s", flush=True)
    df = pd.DataFrame(rows)
    df.to_csv(f"{outd}/h4-fills.csv.gz", index=False)
    bad = int((df.chk_v2 - df.net_v2).abs().gt(0.05).sum())
    print(f"WALL run {time.time() - t0:.0f} s; fills {len(df)}; v2 net reconcile off {bad}; tape fallbacks {fb}")


if __name__ == "__main__":
    main()
