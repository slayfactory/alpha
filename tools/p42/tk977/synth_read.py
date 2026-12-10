#!/usr/bin/env python3
"""TK-977: a synthetic fill set for the read.py mechanical check (Fable review 2). Planted: E net ≈ +5 bps (gross +12), Ea net ≈ 0,
B / Bc / Ba flat (gross 0 → net ≈ −7), K gross +30; an exit-failure cluster on E in 2026-03 (30 % of E that month, flag 3, priced −100 bps,
alt −5 bps); 3 % dirty episodes (causal sensitivity path); a null b with weaker speeds (weak match expected); random 4 cells; 2 % of B entries beyond the wall
(dist < 0, no entry); 1 % entry failures (far); one flag-2 exit (nothing to price, < 0,1 %); a scored coin-day logged «no store»;
`s/` score stubs, `fill.jsonl`, `eps/`. No real data.

  python3 synth_read.py <out dir> [episodes per coin-day, default 40]      then: python3 read.py <out dir>
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from run import HOLDS, MONTHS  # noqa: E402

GROSS = {0: 12.0, 1: 0.0, 2: 0.0, 3: 7.0, 4: 0.0, 5: 30.0}


def main(out, nep=40):
    rng = np.random.default_rng(5)
    coins = [f"C{i:02d}USDT" for i in range(12)]
    th = {}
    nh = len(HOLDS)
    os.makedirs(out, exist_ok=True)
    log = open(f"{out}/fill.jsonl", "w")
    for mo in MONTHS:
        th[mo] = dict(th=0.1, rule_k=2, th_a=0.5, p_tie=0.0, tied=0, episodes=1000, fired_E=500, fired_Ea_expected=500, share_ep_E=0.5,
                      frames=10000, frames_live=9000, frames_fire=180, share_fr_E=0.02)
        for c in coins:
            for dd in (3, 11, 19):
                day = f"{mo}-{dd:02d}"
                d0 = int(np.datetime64(day, "ms").astype(np.int64))
                rows, eps, taus = [], [], []
                for e in range(nep):
                    t = d0 + 3_600_000 + e * (1_900_000 if nep <= 40 else 60_000) % (20 * 3_600_000) + rng.integers(0, 1000)
                    for r in (0, 1, 2, 3, 4, 5):
                        rows.append(r)
                        eps.append(e)
                        taus.append(t + (0 if r in (1, 2) else 500))
                n = len(rows)
                row = np.array(rows, np.int8)
                side = np.array([e % 2 for e in eps], np.int8)
                with_ = np.isin(row, (0, 3, 5))
                dirn = np.where(with_, np.where(side == 1, 1, -1), np.where(side == 1, -1, 1)).astype(np.int8)
                g = np.array([GROSS[r] for r in rows])[:, None] + rng.normal(0, 20, (n, nh))
                cell = rng.integers(0, 4, n).astype(np.int8)
                ent = np.full((n, 3, 2), 100.0)
                ex = 100.0 * np.where(dirn[:, None] == 1, 1 + g / 1e4, 1 - g / 1e4)
                ex = np.repeat(np.repeat(ex[:, None, :, None], 3, 1), 2, 3)
                exalt = ex.copy()
                exfl = np.zeros((n, 3, nh, 2), np.int8)
                if mo == "2026-03":
                    k = (row == 0) & (rng.random(n) < 0.30)
                    exfl[k] = 3
                    gb = np.where(dirn[k, None, None, None] == 1, 1 - 100 / 1e4, 1 + 100 / 1e4)
                    ga = np.where(dirn[k, None, None, None] == 1, 1 - 5 / 1e4, 1 + 5 / 1e4)
                    ex[k] = 100.0 * gb
                    exalt[k] = 100.0 * ga
                dirty = np.array([e % 33 == 7 for e in eps])
                tau = np.array(taus, np.int64)
                bey = np.repeat(rng.random(nep) < 0.02, 6)
                dk = np.where(np.isin(row, (1, 2, 4)), np.where(bey, -1, 1), 3)
                far = rng.random(n) < 0.01
                far[row == 2] = far[np.flatnonzero(row == 2) - 1]  # Bc = the same order as its B entry
                ent[far] = np.nan
                if c == coins[1] and dd == 11 and mo == "2025-10":
                    ex[0, 0, :, :] = np.nan
                    exfl[0, 0, :, :] = 2
                why = np.select([cell == 0, cell == 1, cell == 2], [4, 1, 2], 4).astype(np.int8)
                t10e = np.where(cell == 0, tau + 1500, tau + 10 ** 9)
                tend = np.where(cell == 3, tau + 10 ** 7, tau + 1600)
                res = dict(row=row, ep=np.array(eps, np.int64), tau=tau, side=side, dirn=dirn, dk=dk,
                           s=np.full(n, 0.2, np.float32), wsize=rng.uniform(3, 15, n), dirty=dirty, cov=np.ones(n, bool),
                           clean=tau < d0 + 18 * 3_600_000, far=far, zl_dec=np.full(n, 5e4), spd10=rng.normal(15, 3, n),
                           spd1=rng.normal(3, 0.5, n), spread=np.full(n, 3.0), gap=np.full(n, 100), t10e=t10e, why=why,
                           tend=tend, cell=cell, ent=ent, ex=ex, exalt=exalt, exfl=exfl, exfar=np.zeros((n, nh), bool),
                           t_exit=tau[:, None] + 4 + np.array(HOLDS)[None, :] + 4, by_model=np.zeros((n, nh), bool))
                res["dk_rep"] = res["dk"]
                m = 400
                sg = np.where(rng.random(m) < 0.5, 1.0, -1.0)
                res.update(n_t=np.arange(m, dtype=np.int64) * 2000 + d0, n_d10=(sg * 11.0).astype(np.float32),
                           n_d1=(sg * 1.2).astype(np.float32), n_free=np.ones((m, 2), bool),
                           n_long=(rng.normal(-7, 20, (m, nh))).astype(np.float32), n_short=(rng.normal(-7, 20, (m, nh))).astype(np.float32))
                for d_ in ("f", "s", "eps"):
                    os.makedirs(f"{out}/{d_}/{c}", exist_ok=True)
                np.savez(f"{out}/s/{c}/{day}.npz", s=np.zeros(1))
                ue = np.unique(res["ep"])
                np.savez(f"{out}/eps/{c}/{day}.npz", id=ue, why=np.full(len(ue), 4, np.int8), dirty=np.isin(ue, res["ep"][dirty]))
                if c == coins[2] and dd == 19 and mo == "2026-05":
                    log.write(json.dumps(dict(sym=c, day=day, status="no store")) + "\n")
                    continue
                np.savez(f"{out}/f/{c}/{day}.npz", **res)
                log.write(json.dumps(dict(sym=c, day=day, status="ok")) + "\n")
    json.dump(th, open(f"{out}/theta.json", "w"))
    print("synthetic fill set written", out)


if __name__ == "__main__":
    main(sys.argv[1], *(int(x) for x in sys.argv[2:]))
