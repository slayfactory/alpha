#!/usr/bin/env python3
"""TK-1125: the PYTHON side of the equality check and of the wall comparison of the Rust nulls (`alpha-wicknull`): the §1.2 null at the base's fill share and the money-matched null of P5b, run with the aggregators' own functions
(`wick_p1r2_agg.Ref` / `null_draws`, the lines of `wick_p5b_agg.one` that make the nulls), 8 processes (one per base-phase, as P5b's `main`), full precision, nothing else (no per-coin tables, no episodes tables).

Usage:  python wick_null_pyref.py <run dir> <wick-only dir> <capitals.csv> <out csv> [nproc] [ph:base,...]       (srv, research venv, PYTHONPATH = tools/p42/tk1125)
Writes <out csv> (one row per base-phase and cell: q, the null's p5 / p50 / p95 of the three statistics, the money-matched ones, the observed values) and prints «WALL <s>» (the whole pass) and the null seconds of each job."""
import multiprocessing as mp
import os
import sys
import time

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as p1
import wick_p5b_agg as p5b
from wick_e1_metrics import POS

UAI = p1.UAI
J_E, J_W, J_D, J_M, J_B = (p1.STAT.index(x) for x in ("episodes < -2 % ex-UAI", "ten worst episodes, loss pp ex-UAI", "largest dd % ex-UAI", "ex-UAI money $", "book dd % of book capital"))


def job(a):
    ph, tag, rund, refd, cap = a
    cells, _ = p5b.load_cells(f"{rund}/run-{p5b.BASES[tag][0]}-ph{ph}.npz", ph)
    t0 = time.time()
    ctrl = cells["ctrl-live"]
    ref = p1.Ref(refd, cap)
    q = 1.0 - len(ctrl) / len(refd)
    NUL = {}
    for mode in ("episode", "fill"):
        S = p1.null_draws(ref, q, mode)
        NUL[mode] = {nm: np.percentile(S[:, j], [5, 50, 95]) for j, nm in enumerate(p1.STAT)}
    ref_b = p1.Ref(ctrl, cap)
    money_ctrl = float((POS * ctrl.net[ctrl.sym != UAI]).sum() / 1e4)
    rows = []
    for nm, d in cells.items():
        obs = p1.Ref(d, cap)
        ov = obs.stat(np.ones(obs.n))
        e = NUL["episode"]
        mc = float(ov[J_M])
        qm = float(np.clip(1.0 - mc / money_ctrl, 0.0, 1.0)) if money_ctrl > 0 else np.nan
        r = dict(phase_ms=ph, base=tag, stack_cell=nm, q=q, q_matched=qm,
                 null_eps_obs=ov[J_E], null_eps_p5=e[p1.STAT[J_E]][0], null_eps_p95=e[p1.STAT[J_E]][2],
                 null_w10_obs=ov[J_W], null_w10_p5=e[p1.STAT[J_W]][0], null_w10_p95=e[p1.STAT[J_W]][2],
                 null_book_obs=ov[J_B], null_book_p5=e[p1.STAT[J_B]][0],
                 null_money_obs=mc, null_money_p5=e[p1.STAT[J_M]][0], null_money_p95=e[p1.STAT[J_M]][2], null_money_fill_p95=NUL["fill"][p1.STAT[J_M]][2],
                 m_dd_obs=ov[1])
        if qm == qm:
            Sm = p1.null_draws(ref_b, qm, "episode")
            r.update(m_eps_p5=np.percentile(Sm[:, J_E], 5), m_eps_p50=np.percentile(Sm[:, J_E], 50), m_w10_p5=np.percentile(Sm[:, J_W], 5), m_w10_p50=np.percentile(Sm[:, J_W], 50),
                     m_dd_p5=np.percentile(Sm[:, J_D], 5), m_dd_p50=np.percentile(Sm[:, J_D], 50))
            r["sel_i"], r["sel_ii"], r["sel_dd"] = bool(r["null_eps_obs"] < r["m_eps_p5"]), bool(r["null_w10_obs"] < r["m_w10_p5"]), bool(r["m_dd_obs"] < r["m_dd_p5"])
        else:
            r.update(m_eps_p5=np.nan, m_eps_p50=np.nan, m_w10_p5=np.nan, m_w10_p50=np.nan, m_dd_p5=np.nan, m_dd_p50=np.nan, sel_i=False, sel_ii=False, sel_dd=False)
        r["selective"] = r["sel_i"] or r["sel_ii"]
        r["low_i"], r["low_ii"] = bool(r["null_eps_obs"] < r["null_eps_p5"]), bool(r["null_w10_obs"] < r["null_w10_p5"])
        r["lower"] = r["low_i"] or r["low_ii"]
        r["eps_above_p95"] = bool(r["null_eps_obs"] > r["null_eps_p95"])
        r["money_below_p5"] = bool(r["null_money_obs"] < r["null_money_p5"])
        rows.append(r)
    return rows, time.time() - t0, ph, tag


if __name__ == "__main__":
    rund, root, capcsv, out = sys.argv[1:5]
    nproc = int(sys.argv[5]) if len(sys.argv) > 5 else 8
    only = set(sys.argv[6].split(",")) if len(sys.argv) > 6 else None
    capdf = pd.read_csv(capcsv).set_index("coin")
    cap = capdf.capital.to_dict()
    p4f = pd.read_csv(f"{root}/p1-phases-r2/fills-by-phase-cell.csv.gz")
    refs = {ph: p4f[(p4f.phase_ms == ph) & (p4f.cell == "ref")][["sym", "t_in", "t_out", "net", "mfe", "mae", "sd"]].reset_index(drop=True) for ph in p5b.PH}
    jobs = [(ph, tag, rund, refs[ph], cap) for ph in p5b.PH for tag in p5b.BASES if os.path.exists(f"{rund}/run-{p5b.BASES[tag][0]}-ph{ph}.npz") and (only is None or f"{ph}:{tag}" in only)]
    t0 = time.time()
    if nproc <= 1:
        res = [job(j) for j in jobs]
    else:
        with mp.get_context("fork").Pool(min(nproc, len(jobs))) as pool:
            res = pool.map(job, jobs, chunksize=1)
    print(f"WALL {time.time() - t0:.1f} s (loading included; {len(jobs)} jobs, {nproc} processes)")
    for _, s, ph, tag in res:
        print(f"null seconds ph{ph} {tag}: {s:.1f}")
    pd.DataFrame([r for rows, *_ in res for r in rows]).to_csv(out, index=False, float_format="%.17g")
