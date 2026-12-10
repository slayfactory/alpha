#!/usr/bin/env python3
"""TK-979 gate 5: synthetic planted data for read.py (no market data).

  synth.py <out_dir>

Planted (gross, all cells equal): V2 = take 30 % at +60, stop 40 % at −55, time 30 % ~ N(−5, 30) → net ≈ −11,9 bps.
Pool / V1t: gross = −10 + 8 · log10(burst / 1 000) + N(0, 40); V1t burst is ≈ 3 × the pool's and V1t gets +20 on top
→ the matched Δ must read ≈ +20 (a naive V1t − pool difference ≈ +23,8). V3t = V1t rows with dist ≥ −10 (≈ 10 %).
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import v2 as V  # noqa: E402


def main(out):
    os.makedirs(out, exist_ok=True)
    rng = np.random.default_rng(5)
    d0 = V.aday(V.EV0)
    for ci in range(20):
        recs = []
        for day in range(d0, d0 + 520):
            for slot in range(10):
                src = (0, 0, 0, 1, 2, 2, 2, 2, 2, 2)[slot]
                t_e = day * 86_400_000 + slot * 7_200_000 + int(rng.integers(0, 3_000_000))
                nat = float(rng.uniform(1.0, 3.0))
                d = int(rng.choice((1, -1)))
                if src == 0:
                    u = rng.random()
                    kind = 1 if u < 0.3 else (2 if u < 0.7 else 4)
                    g = 60.0 if kind == 1 else (-55.0 if kind == 2 else float(rng.normal(-5, 30)))
                    burst, mv, dist = 1000.0, 0.0, -50.0
                else:
                    burst = float(10 ** rng.normal(3.9 if src == 1 else 3.4, 0.4))
                    mv = float(rng.normal(5, 10))
                    dist = float(rng.uniform(-100, 5))
                    g = -10 + 8 * np.log10(burst / 1000) + rng.normal(0, 40) + (20 if src == 1 else 0)
                    kind = 1 if g > 40 else (2 if g < -45 else 4)
                r = dict(src=src, m=t_e // 60_000, d=d, w=60, zx=100 if src == 0 else (1 if src == 1 else -1), lpx=10 ** 8, lage=10,
                         ent=0, natr=nat, t0=t_e - 250, t_e=t_e, qe=10 ** 8, dist0=dist, slip=1.0, burst=burst, move10=mv, tick_bps=float(rng.uniform(0.2, 3.0)),
                         mfe=0.0, mae=0.0, kind=np.full(V.NC, kind, np.int8), g=np.full(V.NC, g), off=np.full(V.NC, 60_000),
                         fix=np.full(4, g))
                if src == 2:
                    r["dtrig"] = np.full(4, 1e9)
                    r["dprev"] = np.full(4, 1e9)
                recs.append(r)
        V.save(f"S{ci:02d}USDT", out, recs, {"synthetic": 0}, 0)
    json.dump(dict(planted_v2_net=-11.9, planted_delta=20.0), open(f"{out}/planted.json", "w"))


if __name__ == "__main__":
    main(sys.argv[1])
