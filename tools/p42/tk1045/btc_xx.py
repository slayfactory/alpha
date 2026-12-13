#!/usr/bin/env python3
"""TK-1045 (PS-1385 section 5.1) producer for H-418: the BTC-bounce exit rows (engine key `xx`, file `P42_XE`) of the 16-cell D x X map (xx cells 1..16, row-major D {0,30,60,100} x X {5,10,20,30})
and the three own-price twins Y {30,60,100} bps (cells 17..19), for EVERY pool setup (626 rows), whatever its base exit (the engine ignores a row after the position closed).
Fire = the first minute close >= L x (1 + X bps) after a drop >= D bps (reuses `ceiling.bounce_fire`, the proven state machine); t_ms = the minute end (decision moment, the engine adds latx 4).
The twin = the same machine on the coin's own minute closes (D 0).
Also writes cells_h418.txt (control + empty-xx gate + 19 cells) and fires_h418.json (per cell: fire ms by pool index).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python btc_xx.py [out dir]
"""
import json
import os
import sys

import numpy as np

import ceiling as C
import common45 as K

D_GRID = (0, 30, 60, 100)
X_GRID = (5, 10, 20, 30)
Y_GRID = (30, 60, 100)
BASEKEYS = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 fa=s0004 fo=hi fv=0.5 fu=1"   # TK-1036 cells1036.txt line of x_e25_cn minus `s=2.5`
MAP = [(D, X) for D in D_GRID for X in X_GRID]         # cell id = index + 1


def base_line():
    return [ln.split(" ", 1)[1].strip() for ln in open("/data/tk1036/cells1036.txt") if ln.startswith("x_e25_cn ")][0]


def btc_fire(btc, m0, r, D, X, shift_days=0):
    """first fire (decision ms) of the BTC rule for pool row r on the BTC series shifted `shift_days` days back (N1); None when no fire or no complete BTC minutes."""
    ref = r["ent"] // K.MIN - 1
    n = r["ext"] // K.MIN - ref + 2
    i0 = ref - shift_days * 1440 - m0
    if i0 < 0 or i0 + n > len(btc):
        return None
    c = btc[i0:i0 + n]
    if (c <= 0).any():
        return None
    return C.bounce_fire(c, ref, r["ext"], r["ent"], D, X)


def twin_fire(r, Y):
    st = K.STORES[r["per"]]
    ref = r["ent"] // K.MIN - 1
    tt, pp, _v, _b, okd = st.span(r["sym"], r["ent"] - 2 * K.MIN, r["ext"] + 1)
    if not len(tt):
        return None
    n = r["ext"] // K.MIN - ref + 1
    cm = K.minute_closes_from_ticks(tt, pp, ref, n)
    return C.bounce_fire(cm, ref, r["ext"], r["ent"], 0, Y)


def main(out):
    os.makedirs(out, exist_ok=True)
    pool = K.pool()
    m0, btc = K.btc_minute_array(f"{out}/btc_min.npz")
    fires = {}
    for cell, (D, X) in enumerate(MAP, 1):
        fires[cell] = [btc_fire(btc, m0, r, D, X) for r in pool]
    for j, Y in enumerate(Y_GRID):
        fires[17 + j] = [twin_fire(r, Y) for r in pool]
    with open(f"{out}/xe_h418.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for cell in sorted(fires):
            for r, t in zip(pool, fires[cell]):
                if t is not None:
                    f.write(f"{cell},{r['sym']},{r['sig']},{t}\n")
    json.dump({str(c): v for c, v in fires.items()}, open(f"{out}/fires_h418.json", "w"))
    bl = base_line()
    lines = [f"x_e25_cn {bl}", f"g0_empty {bl} xx=900"]
    names = {c: f"b_d{D}x{X}" for c, (D, X) in enumerate(MAP, 1)}
    names.update({17: "t_y30", 18: "t_y60", 19: "t_y100"})
    for c in sorted(names):
        lines.append(f"{names[c]} {bl} xx={c}")
    open(f"{out}/cells_h418.txt", "w").write("\n".join(lines) + "\n")
    json.dump(names, open(f"{out}/cells_h418.json", "w"))
    cnt = {c: sum(1 for t in v if t is not None) for c, v in fires.items()}
    fc = {c: sum(1 for r, t in zip(pool, v) if t is not None and r["fc"]) for c, v in fires.items()}
    print("pool", len(pool), "fc", sum(r["fc"] for r in pool), "btc minutes", len(btc))
    print("fires pool / first-come:", {names[c]: (cnt[c], fc[c]) for c in sorted(names)})


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else K.OUT)
