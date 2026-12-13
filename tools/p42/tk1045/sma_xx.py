#!/usr/bin/env python3
"""TK-1045 (PS-1385 section 5.2) producer for H-383: the post-touch exit rows (engine key `xx`, file `P42_XE`) of the held far part, from the coin's raw prints.
After the +kR touch of the lot-0 fill (first print <= fill x (1 - k x 2,5 %), inside 24 h of the fill): H1 = first 1-h close >= SMA20 (UTC bars, incl. the current bar; decision = the bar end), H2 = trail 1,5R (3,75 % of the fill)
above the running low since the touch (decision = the first print >= low + 3,75 %), H3 = the touch print. xx cells (as the protocol table): 11 F1 (H1 k6) 12 F1k (H1 k4) 13 F1s (H1 k6) 14 F2 (H2 k6) 15 F2s 16 F3 (H3 k6) 17 F3s
18 F1n (H1 k6) 19 F1kn (H1 k4) 20 F2n 21 F3n. One row per setup and cell when the arm fires before the cap; no row = the engine's own end of the far part (return exit, stop, 24 h cap). No row before the touch.
Also writes cells_h383.txt (control, empty-xx gate, 14 cells) and paths_h383.json (per pool setup: touch / H1 / H2 times for k 4 and 6, for audits).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python sma_xx.py [out dir]
"""
import json
import os
import sys

import numpy as np

import btc_xx as B
import common45 as K

CAP = 24 * K.HOUR
# cell id -> (name, arm, k, fzf, fzs)
CELLS = [(None, "f0a", None, 0, 0), (None, "f0b", None, 0, 6),
         (11, "f1", ("h1", 6), 0, 0), (12, "f1k", ("h1", 4), 0, 0), (13, "f1s", ("h1", 6), 0, 6), (14, "f2", ("h2", 6), 0, 0), (15, "f2s", ("h2", 6), 0, 6),
         (16, "f3", ("h3", 6), 0, 0), (17, "f3s", ("h3", 6), 0, 6),
         (None, "f0n", None, -1, 6), (18, "f1n", ("h1", 6), -1, 6), (19, "f1kn", ("h1", 4), -1, 6), (20, "f2n", ("h2", 6), -1, 6), (21, "f3n", ("h3", 6), -1, 6)]


def setup_paths(r):
    """post-touch records of one pool row for k 4 and 6 (24 h cap); None-valued when the 24 h window is not complete."""
    st = K.STORES[r["per"]]
    a, e = r["ent"], r["ent_px"]
    tt, pp, _v, _b, okd = st.span(r["sym"], a - 22 * K.HOUR, a + CAP)
    full = bool(len(okd) and all(okd.get(d, False) for d in range(a // K.DAY, (a + CAP - 1) // K.DAY + 1))) and a + CAP <= K.T.LAST_MS
    out = dict(full=full)
    for k in (4, 6):
        res = K.post_touch(tt, pp, a, e, k, CAP) if len(tt) else None
        if res is None:
            out[k] = None
            continue
        h2 = int(tt[res["h2_i"]]) if res["h2_i"] >= 0 else None
        out[k] = dict(touch=res["touch_ms"], h1=res["h1_ms"], h2=h2)
    return out


def main(out):
    os.makedirs(out, exist_ok=True)
    pool = K.pool()
    paths = [setup_paths(r) for r in pool]
    json.dump(paths, open(f"{out}/paths_h383.json", "w"))
    with open(f"{out}/xe_h383.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for cell, nm, arm, fzf, fzs in CELLS:
            if cell is None:
                continue
            a, k = arm
            for r, p in zip(pool, paths):
                x = p[k]
                if x is None:
                    continue
                t = x["touch"] if a == "h3" else x[a]
                if t is not None:
                    f.write(f"{cell},{r['sym']},{r['sig']},{t}\n")
    bl = B.base_line()
    lines = [f"x_e25_cn {bl}", f"g0_empty {bl} xx=900"]
    for cell, nm, arm, fzf, fzs in CELLS:
        keys = f"fp=50 fz=0 fza=-1 fzf={fzf} fzs={fzs} fzt=1440" + (f" xx={cell}" if cell else "")
        lines.append(f"{nm} {bl} {keys}")
    open(f"{out}/cells_h383.txt", "w").write("\n".join(lines) + "\n")
    n = lambda k, key: sum(1 for p in paths if p[k] is not None and p[k][key] is not None)   # noqa: E731
    print("pool", len(pool), "full windows", sum(p["full"] for p in paths))
    for k in (4, 6):
        print(f"k {k}: touch {n(k, 'touch')}  h1 {n(k, 'h1')}  h2 {n(k, 'h2')}")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else K.OUT)
