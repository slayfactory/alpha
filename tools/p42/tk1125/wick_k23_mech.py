#!/usr/bin/env python3
"""TK-1125 K2 + K3: the two mechanical faults of the turbo-critic (A8, A5) measured per coin on every cell and every switch of `wick_k23.py`, month 14.10-13.11.2026 only.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» (the priority is removing nonsense in the mechanics, not adding $).
  A8  the ladder collapses under the price after a pause: a fill whose rung sits more than 10 leg speeds below the centre (k = sd x (centre - level) / unit - mult >= 10; the critic's `k` of a6.py: the 10-s extreme from the centre in leg speeds V),
      and the stack: the largest number of same-side fills of one coin in the SAME millisecond (rungs 0.5 / 1 / 1.5 / 2 filling at once).
  A5  fillability: a MAKER fill with under 500 $ printed through its level within 1 s after the fill (the critic's `nv_thr1s`: the notional of the prints with side x (level - price) > half a tick, tape of the window) = a thin fill;
      the REACTION (taker) fills are counted and not judged (they need the opposite book 4 ms after the turn, the tape has none).
A fill is a taker (reaction) entry when its entry price is not its rung level (`p_in != level`); checked against the frozen mode of h6c (vid >= 2) in the run log.
  PYTHONPATH=<code> python wick_k23_mech.py run <attrs> <events> <watch> <out dir (frozen.npz, run.npz)> [nproc]   |   python wick_k23_mech.py agg <out dir> <kb dir>"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
from coin_fit import STEP, WARM, tick_of
import wick_h6_agg as ha
import wick_k23_agg as ka

THIN = 500.0
KEXC = 10.0
KEY = ["setting", "coin", "D", "rung", "sd", "t_in"]


def coin_job(job):
    sym, coin, F, wins = job
    tape = wo.Tape(sym)
    out = []
    for D, wend in wins:
        g = F[F[:, 1] == D]
        if not len(g):
            continue
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            continue
        p = pe8.astype(np.float64) / 1e8
        nvf = nv.astype(np.float64)
        i0 = int(np.searchsorted(t, D, side="left"))
        half = 0.5 * tick_of(pe8[i0:])
        for r in g:
            sd, L, t_in = r[4], r[13], r[7]
            i = int(np.searchsorted(t, t_in, side="left"))
            j1 = int(np.searchsorted(t, t_in + 1000, side="right"))
            seg_p, seg_v = p[i:j1], nvf[i:j1]
            out.append(list(r[[2, 0, 1, 5, 4, 7]]) + [float(seg_v[sd * (L - seg_p) > half].sum())])
    return sym, np.array(out, dtype=np.float64).reshape(-1, 7), tape.fallback


def stage_run(attrs_path, events_path, watch_path, outd, nproc=3):
    z = np.load(f"{outd}/run.npz")
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    a, b = ka.PER["month"]
    F = F[(F.t_in >= ha.ms(a)) & (F.t_in <= ha.ms(b, True))]
    syms = [str(s) for s in z["syms"]]
    Wf = np.load(f"{outd}/frozen.npz")["Wf"]
    cols = ["coin", "D", "setting", "vid", "sd", "rung", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "sigma", "unit"]
    jobs = []
    for c in sorted(F.coin.unique()):
        w = Wf[Wf[:, 1] == c]
        jobs.append((syms[int(c)], int(c), F[F.coin == c][cols].to_numpy(), [(float(x[2]), float(x[3])) for x in w]))
    jobs.sort(key=lambda j: -len(j[2]))
    t0 = time.time()
    parts, fb = [], 0
    with mp.Pool(nproc) as pool:
        for k, (sym, o, f) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            parts.append(o)
            fb += f
            print(f"{k + 1} / {len(jobs)} {sym}: fills {len(o)}, {time.time() - t0:.0f} s", flush=True)
    P = pd.DataFrame(np.concatenate(parts), columns=KEY + ["nv_thr1s"])
    M = F.merge(P, on=KEY, how="left", validate="1:1")
    M["sym"] = M["coin"].map(lambda c: ka.short(syms[int(c)]))
    M["usd"] = M["net"] * 500.0 / 1e4
    M["k"] = M["sd"] * (M["centre"] - M["level"]) / M["unit"] - M["mult"]
    M["taker_in"] = (M["p_in"] != M["level"]).astype(int)
    M["cell"] = M["setting"].astype(int) - 150
    M["variant"] = M["cell"].map(dict(enumerate(ka.NAMES)))
    M["cluster"] = M.groupby(["setting", "coin", "sd", "t_in"])["t_in"].transform("size")
    M.to_csv(f"{outd}/mech-fills-month.csv.gz", index=False)
    h = M[M.cell == 0]
    print(f"entry-mode check on h6c month fills: {len(h)} fills, taker_in == (vid >= 2) on {int((h.taker_in == (h.vid >= 2).astype(int)).sum())}", flush=True)
    print(f"mech run: coins {len(jobs)}, fills {len(M)}, missing nv {int(M.nv_thr1s.isna().sum())}, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


def one(g):
    mk, tk = g[g.taker_in == 0], g[g.taker_in == 1]
    far = g[g.k >= KEXC]
    cl = g.groupby(["sd", "t_in"]).size() if len(g) else pd.Series(dtype=int)
    return dict(fills=len(g), usd=float(g.usd.sum()), k10_n=len(far), k10_usd=float(far.usd.sum()), max_same_ms=int(cl.max()) if len(cl) else 0, in_stack3_n=int(cl[cl >= 3].sum()) if len(cl) else 0,
                maker_n=len(mk), maker_thin_n=int((mk.nv_thr1s < THIN).sum()), maker_thin_usd=float(mk[mk.nv_thr1s < THIN].usd.sum()), taker_in_n=len(tk), taker_in_usd=float(tk.usd.sum()))


def stage_agg(outd, kbout):
    M = pd.read_csv(f"{outd}/mech-fills-month.csv.gz", float_precision="round_trip")
    A = pd.read_csv(f"{kbout}/fills.csv.gz", float_precision="round_trip")
    a, b = ka.PER["month"]
    S = A[A.variant.isin(list(ka.SWITCH)) & (A.t_in >= ha.ms(a)) & (A.t_in <= ha.ms(b, True))]
    S = S.merge(M[KEY + ["nv_thr1s", "k", "taker_in", "cluster"]], on=KEY, how="left", validate="m:1")
    assert S.nv_thr1s.notna().all()
    rows = []
    for v in ka.ALL:
        X = M[M.variant == v] if v in ka.NAMES else S[S.variant == v]
        for c, g in X.groupby("sym"):
            rows.append(dict(coin=ka.short(c), variant=v, **one(g)))
    R = pd.DataFrame(rows)
    R["variant"] = pd.Categorical(R["variant"], ka.ALL, ordered=True)
    R = R.sort_values(["coin", "variant"]).reset_index(drop=True)
    R.to_csv(f"{kbout}/mechanics-month.csv", index=False)
    out = ["### month 14.10-13.11.2026, per coin and variant: A8 = fills with the rung more than 10 leg speeds under the centre (n, $) and the largest same-ms same-side stack; A5 = maker fills with under 500 $ printed through the level within 1 s (thin / maker fills, $) and the reaction (taker) entries (n, $, not judged)\n",
           "| coin | variant | fills | net $ | A8 k>=10 n | A8 k>=10 $ | largest same-ms stack | fills in stacks of 3+ | A5 maker thin / maker | A5 thin $ | reaction entries n | reaction $ |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    keep = [c for c in ka.KEYCOINS]
    for c in keep + sorted(set(R.coin) - set(keep)):
        for _, r in R[(R.coin == c) & R.variant.isin(ka.ORDER)].iterrows():
            out.append(f"| {c} | {r['variant']} | {int(r.fills)} | {r.usd:+.0f} | {int(r.k10_n)} | {r.k10_usd:+.0f} | {int(r.max_same_ms)} | {int(r.in_stack3_n)} | {int(r.maker_thin_n)} / {int(r.maker_n)} | {r.maker_thin_usd:+.0f} | {int(r.taker_in_n)} | {r.taker_in_usd:+.0f} |")
    open(f"{kbout}/mechanics-month.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("mech agg done: rows", len(R), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 3)
    else:
        stage_agg(*sys.argv[2:4])
