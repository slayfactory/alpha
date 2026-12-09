#!/usr/bin/env python3
"""TK-977: a synthetic fill set for the read.py mechanical check (Fable review 2). Planted: E net ≈ +5 bps (gross +12), Ea net ≈ 0,
B / Bc / Ba flat (gross 0 → net ≈ −7), K gross +30; an exit-failure cluster on E in 2026-03 (30 % of E that month, flag 3, priced −100 bps,
alt −5 bps); 1 % dirty episodes; a null b with weaker speeds (weak match expected). No real data.

  python3 synth_read.py <out dir>      then: python3 read.py <out dir>
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from run import HOLDS, MONTHS  # noqa: E402

GROSS = {0: 12.0, 1: 0.0, 2: 0.0, 3: 7.0, 4: 0.0, 5: 30.0}


def main(out):
    rng = np.random.default_rng(5)
    coins = [f"C{i:02d}USDT" for i in range(12)]
    th = {}
    nh = len(HOLDS)
    for mo in MONTHS:
        th[mo] = dict(th=0.1, rule_k=2, th_a=0.5, p_tie=0.0, tied=0, episodes=1000, fired_E=500, fired_Ea_expected=500, share_ep_E=0.5,
                      frames=10000, frames_live=9000, frames_fire=180, share_fr_E=0.02)
        for c in coins:
            for dd in (3, 11, 19):
                day = f"{mo}-{dd:02d}"
                d0 = int(np.datetime64(day, "ms").astype(np.int64))
                rows, eps, taus = [], [], []
                for e in range(40):
                    t = d0 + 3_600_000 + e * 1_900_000 % (20 * 3_600_000) + rng.integers(0, 1000)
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
                dirty = np.array([e == 7 and dd == 3 and c == coins[0] for e in eps])
                tau = np.array(taus, np.int64)
                res = dict(row=row, ep=np.array(eps, np.int64), tau=tau, side=side, dirn=dirn, dk=np.where(np.isin(row, (1, 2, 4)), 1, 3),
                           s=np.full(n, 0.2, np.float32), wsize=rng.uniform(3, 15, n), dirty=dirty, cov=np.ones(n, bool),
                           clean=tau < d0 + 18 * 3_600_000, far=np.zeros(n, bool), zl_dec=np.full(n, 5e4), spd10=rng.normal(15, 3, n),
                           spd1=rng.normal(3, 0.5, n), spread=np.full(n, 3.0), gap=np.full(n, 100), t10e=tau + 1500, why=np.full(n, 4, np.int8),
                           tend=tau + 5000, cell=np.full(n, 0, np.int8), ent=ent, ex=ex, exalt=exalt, exfl=exfl, exfar=np.zeros((n, nh), bool),
                           t_exit=tau[:, None] + 4 + np.array(HOLDS)[None, :] + 4, by_model=np.zeros((n, nh), bool))
                res["dk_rep"] = res["dk"]
                m = 400
                sg = np.where(rng.random(m) < 0.5, 1.0, -1.0)
                res.update(n_t=np.arange(m, dtype=np.int64) * 2000 + d0, n_d10=(sg * 11.0).astype(np.float32),
                           n_d1=(sg * 1.2).astype(np.float32), n_free=np.ones((m, 2), bool),
                           n_long=(rng.normal(-7, 20, (m, nh))).astype(np.float32), n_short=(rng.normal(-7, 20, (m, nh))).astype(np.float32))
                os.makedirs(f"{out}/f/{c}", exist_ok=True)
                np.savez(f"{out}/f/{c}/{day}.npz", **res)
    json.dump(th, open(f"{out}/theta.json", "w"))
    print("synthetic fill set written", out)


if __name__ == "__main__":
    main(sys.argv[1])
