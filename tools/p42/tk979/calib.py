#!/usr/bin/env python3
"""TK-979 gate (critic A4): calibrate the tape-wall trigger of v2.py against the TK-956 book walls (no outcome is read).

  calib.py <n coin-days> <out.json>

Coin-days: a seeded sample of the TK-977 sample (`/data/tk977/out/f/<sym>/<day>.npz`, 2 436 coin-days). Truth = TK-956 episodes
(`/data/tk956/walls/episodes.jsonl`, K = 3 walls within ±1,5 % of mid) that were eaten (t_eat10 set, not dirty) with peak P ≥ 12 500 $.
A trigger matches an episode on the same side (ask wall ↔ buyer prints, d = +1) at ≤ 2 ticks from its price, in [t0, t_eat10 + 2 s].
Recall = truth episodes with a matching trigger; precision = triggers matching an eaten episode with P ≥ 12 500 $ (and any eaten wall).
"""
import glob
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import v2 as V  # noqa: E402
from ticks import Ticks  # noqa: E402

BIGP = 12_500.0


def main(n_cd, out):
    cds = sorted((p.split("/")[-2], os.path.basename(p)[:-4]) for p in glob.glob("/data/tk977/out/f/*/*.npz"))
    rng = np.random.default_rng(979)
    pick = {cds[i] for i in rng.choice(len(cds), size=min(n_cd, len(cds)), replace=False)}
    ep = {k: [] for k in pick}
    with open("/data/tk956/walls/episodes.jsonl") as f:
        for line in f:
            a = line.find('"sym": "') + 8
            s = line[a:line.find('"', a)]
            b = line.find('"day": "') + 8
            k = (s, line[b:b + 10])
            if k in ep:
                r = json.loads(line)
                if r["t_eat10"] is not None and not r["dirty"]:
                    ep[k].append((1 if r["ask"] else -1, r["px"], r["t0"], r["t_eat10"], r["P"]))
    res = {xi: dict(truth=0, hit=0, trig=0, prec_big=0, prec_any=0, lead=[]) for xi in range(len(V.XS))}
    used = 0
    for (sym, day) in sorted(pick):
        tk = Ticks(sym, keep=1)
        a = V.aday(V.dt.date.fromisoformat(day))
        v = tk.day(a)
        if v is None or not ep[(sym, day)]:
            continue
        used += 1
        t, p, ag, usd, tick = v
        E = np.array(ep[(sym, day)], np.float64)
        for d in (1, -1):
            Ed = E[E[:, 0] == d]
            q = p * d
            agd = (ag * d).astype(np.int8)
            epx = np.round(Ed[:, 1] * 1e8)
            big = Ed[:, 4] >= BIGP
            for xi, X in enumerate(V.XS):
                ks = V.tape(t, q, agd, usd, X, V.TAPE_WIN, V.TAPE_GAP)
                tp, tt = p[ks].astype(np.float64), t[ks]
                R = res[xi]
                R["truth"] += int(big.sum())
                R["trig"] += len(ks)
                matched_ep = np.zeros(len(Ed), bool)
                for j in range(len(ks)):
                    m = (np.abs(epx - tp[j]) <= 2 * tick) & (Ed[:, 2] <= tt[j]) & (tt[j] <= Ed[:, 3] + 2000)
                    if m.any():
                        R["prec_any"] += 1
                        if (m & big).any():
                            R["prec_big"] += 1
                            i = int(np.flatnonzero(m & big)[0])
                            R["lead"].append(float(Ed[i, 3] - tt[j]))
                        matched_ep |= m
                R["hit"] += int((matched_ep & big).sum())
    rows = []
    for xi, X in enumerate(V.XS):
        R = res[xi]
        rec = R["hit"] / max(R["truth"], 1)
        pre = R["prec_big"] / max(R["trig"], 1)
        f1 = 2 * rec * pre / max(rec + pre, 1e-12)
        rows.append(dict(X=X, truth=R["truth"], hit=R["hit"], recall=rec, trig=R["trig"], trig_per_cd=R["trig"] / max(used, 1),
                         precision_big=pre, precision_any=R["prec_any"] / max(R["trig"], 1), f1=f1,
                         lead_ms_median=float(np.median(R["lead"])) if R["lead"] else None))
    best = max(rows, key=lambda r: r["f1"])
    json.dump(dict(coin_days=used, rows=rows, x_star=best["X"]), open(out, "w"), indent=1)
    print(f"coin-days {used}")
    for r in rows:
        print(f"X {r['X']:>7.0f}: recall {r['recall']:.3f} ({r['hit']}/{r['truth']}), triggers {r['trig']} ({r['trig_per_cd']:.0f}/coin-day), "
              f"precision big {r['precision_big']:.3f}, any eaten wall {r['precision_any']:.3f}, F1 {r['f1']:.3f}, "
              f"median lead to eat10 {r['lead_ms_median']} ms")
    print("X* =", best["X"])


if __name__ == "__main__":
    main(int(sys.argv[1]), sys.argv[2])
