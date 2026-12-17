#!/usr/bin/env python3
"""TK-1125 hypothesis H3: the entry, the exit and the depth set by the coin's OWN return profile, learned walk-forward from its earlier fills (turbo-critic record
`docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md` H3 / H4 / H6).

Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» ·
«свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно» · «важно адаптироваться к ним в моменте на монете свои рисунки».

Seen data only (the v2 / v3 frozen windows), a DESCRIPTION, not a registered trial. Paired on the FILLS of the v2 headline row (setting 3 of `wick-only-v3/kb/fills.csv.gz`: ladder A 40 / 55 / 80 sigma, moving gate 1-s range >= 1.5 sigma,
exit rule a = a maker at the live Kalman centre, no clock): no re-fill after an early exit (the same convention as v3). 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms order delay.

The profile of a coin at a window start D is learned from ITS earlier fills only (closed by D under the v2 exit; needs >= MINKNOWN = 5, else the coin runs as v2 with only the fillability check):
  EXIT   x* = the share of the way from the entry to the centre of the fill where a maker target is placed, x in {v2 exit, 1/4, 1/2, 3/4, 1}; the target and the v2 exit race, the first one fills (a target is no stop, nothing is cut at a loss).
  ENTRY  mode* = touch (the limit of the ladder), or a VIRTUAL entry: a taker 4 ms after the first 1 s / 3 s without a new extreme after the touch (a fill the v2 exit closes before the stall is not entered: it counts as skipped, $0).
  DEPTH  a rung whose earlier fills (>= 3) lost under (mode*, x*) is off.
  Order: x* first (touch entry), then mode* given x*, then the rungs. Every choice = the argmax of the coin's earlier net $; ties -> the v2 default. Nothing is pooled across coins.
FILLABILITY (turbo-critic F7 / H7): a limit fill counts only if the notional printed at or through the limit price within 1 s of the touch is >= the order size (500 $), for the touch entry, the virtual entry (same measure at
the entry price) and a target exit (an unfillable target is not filled, the position runs on to the v2 exit). The v2 column is also given with the same check (`usd_v2_fillable`) so that the comparison is like with like.
Usage: python wick_h3.py run <v3 kb dir (fills.csv.gz, windows.csv.gz)> <out dir> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import wick_only as wo
from coin_fit import WARM, POS, MK, TK, MINKNOWN

HEAD = 3                                  # the v2 headline setting id in the v3 kb fills
XS = (None, 0.25, 0.5, 0.75, 1.0)         # exit: None = the v2 exit alone
MODES = (None, 1000, 3000)                # entry: None = touch, else the stall (ms without a new extreme)
MINRUNG = 3                               # earlier fills of a rung needed to switch it off
FILL_MS = 1000
BPS_USD = POS / 1e4


def through(t, p, nv, i, sd, px):
    """Notional printed at or through the price `px` (for a long: price <= px, for a short: price >= px) in [t[i], t[i] + 1 s] (prints from index i)."""
    j = int(np.searchsorted(t, t[i] + FILL_MS, side="right"))
    seg_p, seg_v = p[i:j], nv[i:j]
    m = (seg_p <= px + 1e-12) if sd > 0 else (seg_p >= px - 1e-12)
    return float(seg_v[m].sum())


def stall_entry(t, p, i_in, i_out, sd, stall_ms):
    """Index of the first print at or after the virtual entry time (4 ms after the first `stall_ms` without a new extreme after the touch), or -1."""
    seg = p[i_in:i_out + 1]
    ext = np.minimum.accumulate(seg) if sd > 0 else np.maximum.accumulate(seg)
    isnew = np.empty(len(seg), bool)
    isnew[0] = True
    isnew[1:] = (seg[1:] < ext[:-1]) if sd > 0 else (seg[1:] > ext[:-1])
    ti = t[i_in:i_out + 1][isnew]
    nxt = np.append(ti[1:], t[i_out])
    k = np.nonzero(nxt - ti > stall_ms)[0]
    if not len(k):
        return -1
    te = ti[k[0]] + stall_ms + wo.LAT
    i_e = int(np.searchsorted(t, te, side="left"))
    return i_e if i_e < i_out else -1


def sim_fill(t, p, nv, f):
    """One fill (a dict) -> (net[3, 5] bps, ok_in[3] bool) for entry modes x exit rules; net 0 where not entered / unfillable; plus the touch entry fillability and the per-cell exit tags."""
    sd, p_in, t_in, p_out, t_out, how, cen = f["sd"], f["p_in"], f["t_in"], f["p_out"], f["t_out"], f["how"], f["centre"]
    i_in = int(np.searchsorted(t, t_in, side="left"))
    i_out = int(np.searchsorted(t, t_out, side="left"))
    fee_out = f["fee_out"]
    net = np.zeros((len(MODES), len(XS)))
    ent = np.zeros(len(MODES), bool)
    kind = np.zeros((len(MODES), len(XS)), np.int8)                       # 0 v2 exit, 1 target hit, 2 target hit but unfillable (ran on to v2)
    ent_px = np.full(len(MODES), np.nan)
    ent_t = np.full(len(MODES), np.nan)
    xt = np.full((len(MODES), len(XS)), np.nan)                           # exit time / price / fee of every cell
    xp = np.full((len(MODES), len(XS)), np.nan)
    xf = np.full((len(MODES), len(XS)), np.nan)
    if i_in >= len(t) or i_out <= i_in:
        return net, ent, kind, ent_px, ent_t, xt, xp, xf
    for m, st in enumerate(MODES):
        if st is None:
            i_e, p_e, fee_in = i_in, p_in, MK
        else:
            i_e = stall_entry(t, p, i_in, i_out, sd, st)
            if i_e < 0:
                continue
            p_e, fee_in = float(p[i_e]), TK
        if through(t, p, nv, i_e, sd, p_e) < POS:                           # unfillable entry
            continue
        ent[m] = True
        ent_px[m], ent_t[m] = p_e, float(t[i_e])
        for e, x in enumerate(XS):
            px_x, fo, kd, tx = p_out, fee_out, 0, t_out
            if x is not None and sd * (cen - p_e) > 0:
                tgt = p_e + x * (cen - p_e)
                a = int(np.searchsorted(t, t[i_e] + wo.LAT, side="right"))
                seg = p[a:i_out]
                hit = np.nonzero((seg >= tgt) if sd > 0 else (seg <= tgt))[0]
                if len(hit):
                    k = a + int(hit[0])
                    if through(t, p, nv, k, -sd, tgt) >= POS:                 # the target is a limit on the other side: prints through it are >= tgt for a long
                        px_x, fo, kd, tx = tgt, MK, 1, float(t[k])
                    else:
                        kd = 2
            net[m, e] = sd * (px_x - p_e) / p_e * 1e4 - fee_in - fo
            kind[m, e] = kd
            xt[m, e], xp[m, e], xf[m, e] = tx, px_x, fo
    return net, ent, kind, ent_px, ent_t, xt, xp, xf


def weight(t, nv, cum, t_in):
    """The tape weight at the touch: the notional of the last 10 s before it / the median 10-s notional of the hour that ended 30 min before it (the coin's own pre-burst rate; floor 1 $)."""
    def at(x):
        return cum[np.searchsorted(t, x, side="left")]
    s = t_in - 3_600_000.0 + 10_000.0 * np.arange(180)
    ref = np.median(at(s + 10_000.0) - at(s))
    return float((at(t_in) - at(t_in - 10_000.0)) / max(ref, 1.0))


def pick(hist, D, nmin=MINKNOWN):
    """The coin's profile at D from its earlier fills `hist` (dicts: t_out, rung, w, net[3, 5] (0 where not taken)):
    thr = the median tape weight of those fills (the coin's own); x_light / x_heavy = the argmax of the earlier net with the touch entry over the fills below / at or above thr (>= nmin fills of that state, else the all-fill x*);
    mode* = the argmax given the states' x; a rung is off when its earlier fills (>= MINRUNG) lost under (mode*, states' x).
    -> (mode, thr, e_light, e_heavy, {rung: on}, n earlier). Fewer than nmin earlier fills: (0, inf, 0, 0, {}, n) = the v2 exit with the touch entry."""
    h = [q for q in hist if q["t_out"] <= D]
    if len(h) < nmin:
        return 0, np.inf, 0, 0, {}, len(h)
    S = np.array([q["net"] for q in h])                                      # (n, 3, 5)
    w = np.array([q["w"] for q in h])
    thr = float(np.median(w))
    e_all = int(np.argmax(S[:, 0, :].sum(0)))
    hv = w >= thr
    e_hv = int(np.argmax(S[hv, 0, :].sum(0))) if int(hv.sum()) >= nmin else e_all
    e_lt = int(np.argmax(S[~hv, 0, :].sum(0))) if int((~hv).sum()) >= nmin else e_all
    ej = np.where(hv, e_hv, e_lt)
    ar = np.arange(len(h))
    m = int(np.argmax([S[ar, k, ej].sum() for k in range(S.shape[1])]))
    r = np.array([q["rung"] for q in h])
    nj = S[ar, m, ej]
    allow = {int(rg): not (int((r == rg).sum()) >= MINRUNG and float(nj[r == rg].sum()) < 0) for rg in np.unique(r)}
    return m, thr, e_lt, e_hv, allow, len(h)


def coin_job(job):
    sym, coin, fills, wins = job
    tape = wo.Tape(sym)
    out = []
    hist = []
    for _, w in wins.iterrows():
        D, wend = float(w["D"]), float(w["wend"])
        ff = fills[fills.D == D].sort_values("t_in")
        if ff.empty:
            continue
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if len(t) < 100:
            continue
        p = pe8.astype(np.float64) / 1e8
        cum = np.concatenate([[0.0], np.cumsum(nv)])
        m, thr, e_lt, e_hv, allow, nh = pick(hist, D)
        new = []
        for r in ff.itertuples(index=False):
            f = dict(sd=float(r.sd), p_in=float(r.p_in), t_in=float(r.t_in), p_out=float(r.p_out), t_out=float(r.t_out), how=int(r.how), centre=float(r.centre))
            gross = f["sd"] * (f["p_out"] - f["p_in"]) / f["p_in"] * 1e4 - MK
            f["fee_out"] = MK if abs(gross - MK - float(r.net)) < abs(gross - TK - float(r.net)) else TK       # the stored `how` is 0 on every row: the exit leg (maker at the centre / taker mark at the end of the tape) is read from the stored net
            net, ent, kind, ep, et, xt, xp, xf = sim_fill(t, p, nv, f)
            chk = gross - f["fee_out"]
            wf = weight(t, nv, cum, f["t_in"])
            heavy = wf >= thr
            e = e_hv if heavy else e_lt
            rg = int(r.rung)
            ok_rung = allow.get(rg, True)
            taken = bool(ent[m]) and ok_rung
            row = dict(coin=coin, sym=sym, D=D, k=int(r.k), vid=int(r.vid), rung=rg, d_sig=float(r.d_sig), sd=f["sd"], t_in=f["t_in"], p_in=f["p_in"], level=float(r.level), centre=f["centre"], t_out_v2=f["t_out"], p_out_v2=f["p_out"],
                       how_v2=f["how"], net_v2=float(r.net), chk_v2=chk, fillable_v2=bool(ent[0]), net_v2_fillable=float(net[0, 0]), n_hist=nh, mode=m, w=wf, heavy=bool(heavy), x=(0.0 if XS[e] is None else XS[e]), rung_on=ok_rung, entered=bool(ent[m]),
                       taken=taken, tgt_kind=int(kind[m, e]), t_e=float(et[m]) if ent[m] else np.nan, p_e=float(ep[m]) if ent[m] else np.nan, fee_out_v2=f["fee_out"],
                       net_h3=float(net[m, e]) if taken else 0.0, net_h3_nd=float(net[m, e]) if ent[m] else 0.0,
                       t_x=float(xt[m, e]) if ent[m] else np.nan, p_x=float(xp[m, e]) if ent[m] else np.nan, fee_x=float(xf[m, e]) if ent[m] else np.nan)
            for mm in range(len(MODES)):
                row[f"ent{mm}"] = bool(ent[mm])
                for ee in range(len(XS)):
                    row[f"n{mm}x{ee}"] = float(net[mm, ee])
                    row[f"k{mm}x{ee}"] = int(kind[mm, ee])
            out.append(row)
            new.append(dict(t_out=f["t_out"], rung=rg, w=wf, net=net))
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
        sym = g.sym.iloc[0]
        jobs.append((sym, int(coin), g, w[w.coin == coin]))
    jobs.sort(key=lambda j: -len(j[2]))
    t0 = time.time()
    rows, fb = [], 0
    with mp.Pool(nproc) as pool:
        for sym, o, fl in pool.imap_unordered(coin_job, jobs):
            rows.extend(o)
            fb += fl
            print(f"{sym} {len(o)} fills  {time.time() - t0:.0f} s", flush=True)
    df = pd.DataFrame(rows)
    df.to_csv(f"{outd}/h3-fills.csv.gz", index=False)
    bad = int((df.chk_v2 - df.net_v2).abs().gt(0.05).sum())
    print(f"WALL run {time.time() - t0:.0f} s; fills {len(df)}; v2 net reconcile off {bad}; tape fallbacks {fb}")


if __name__ == "__main__":
    main()
