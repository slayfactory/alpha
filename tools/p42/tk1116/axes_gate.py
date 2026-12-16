#!/usr/bin/env python3
"""TK-1116: gate of `breakout grid --cells` on NEW threshold axes (and, with side = long, the long side) against `breakout tick` (the engine's own portfolio run).

  axes_gate.py <bin> <window> <out dir> [side short|long, short] [cells per set, 24] [seed]

The axes of the run carry the off-axis values of the B1-CA keys (`--natr-axis 0.4,0.6,0.8,1.0  --t1h-axis 0.1,0.25,0.6,1,2,5,10  --t24-axis 20,200,500,1000,2000`; the lane base 0.4 / 0.6 / 20 stays on them).
Per level set of `grid_gate.SETS` the listed cells are: the base cell, EVERY new axis value one at a time at the base (3 natr_min + 6 t1h + 4 t24 values) and random cells over all the new axes up to the count.
The cells go through `breakout grid --cells --dump [--side long]` (list mode) and the same cells as full variant lines through `breakout tick` with `P42_SIDES=<side>` (`grid_gate.py` style).
Checks per cell: (1) `<side>-trades.csv` of the grid dump equals the engine's byte for byte; (2) the cell summary in `cells.bin` equals the one recomputed from the engine's trades (N, N target exact, sums within the csv print);
(3) `axes.json` names the run's axes; (4) the report lists, per new axis value, the cells and trades compared (a value whose cells carry no trade proves little - it is printed).
Only on srv (paths /data/...); the caller holds the engine lock. Exit 1 on any difference.
"""
import json
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grid_gate as gg  # noqa: E402

NATR_AX = [0.4, 0.6, 0.8, 1.0]
T1H_AX = [0.1, 0.25, 0.6, 1, 2, 5, 10]
T24_AX = [20, 200, 500, 1000, 2000]
SIZES = [5, 4, len(NATR_AX), len(T1H_AX), len(T24_AX), gg.NW]
BASE = (3, 2, 0, 2, 0, 1)   # e = 0.25, e2 = 0.05, natr_min = 0.4, t1h = 0.6, t24 = 20, fw = 30 fx = 240 (the lane base, on the new axes)


def keys_of(ix):
    ei, e2i, ni, ti, t24i, wi = ix
    s = f"e={gg.E_AXIS[ei]} e2={gg.E2[e2i]} natr_min={NATR_AX[ni]} t1h={T1H_AX[ti]} t24={T24_AX[t24i]}"
    fw, fx = gg.win_of(wi)
    return s + (" fw=0 fx=0 ft=1 fc=1" if fw == 0 else f" fw={fw} fx={fx}")


def pick(rnd, n, win0):
    base = BASE[:5] + (0,) if win0 else BASE
    got = [base]
    for ax, size in ((2, len(NATR_AX)), (3, len(T1H_AX)), (4, len(T24_AX))):   # every value of every new axis, one at a time
        for v in range(size):
            c = base[:ax] + (v,) + base[ax + 1:]
            if c not in got:
                got.append(c)
    while len(got) < n:
        ix = tuple(rnd.randrange(h) for h in SIZES[:5]) + ((0,) if win0 else (rnd.randrange(gg.NW),))
        if ix not in got:
            got.append(ix)
    return got


def gate(binp, w, out, side="short", ncell=24, seed=1116):
    rnd = random.Random(seed)
    we = gg.win_env(w)
    segs = gg.seg_days(w, we["t0"])
    os.makedirs(out, exist_ok=True)
    cells = []   # (label, set no, ix)
    for si, (sid, lk, fk) in enumerate(gg.SETS):
        for ix in pick(rnd, ncell, "fh=" in lk):
            cells.append((f"{sid}_" + "".join(str(x) if x < 10 else chr(87 + x) for x in ix), si, ix))
    open(f"{out}/levels.txt", "w").write("".join(f"{sid} {lk} {fk}\n".replace("  ", " ") for sid, lk, fk in gg.SETS))
    open(f"{out}/dump.txt", "w").write("".join(f"{m} {gg.SETS[si][0]} " + " ".join(map(str, ix)) + "\n" for m, si, ix in cells))
    open(f"{out}/variants.txt", "w").write("".join(f"{m} {gg.SETS[si][1]} {gg.SETS[si][2]} {keys_of(ix)}\n".replace("  ", " ") for m, si, ix in cells))
    env = f"P42_T0={we['t0']} P42_SIDES={side}"
    common = (f"--cache {we['cache']} --trades {we['trades']} --symbols '{we['syms']}' --threads {os.environ.get('GATE_THREADS', 6)} --cap-gb 8 "
              f"--tick-store {we['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {gg.GRAPH} --ftab @hot")
    segargs = " ".join(f"--seg {a}:{b}" for a, b in segs)
    axargs = (f"--e-axis {','.join(map(str, gg.E_AXIS))} --natr-axis {','.join(map(str, NATR_AX))} "
              f"--t1h-axis {','.join(map(str, T1H_AX))} --t24-axis {','.join(map(str, T24_AX))}")
    sideargs = f"--side {side}" if side != "short" else ""
    subprocess.run(f"rm -rf {out}/grid {out}/tick", shell=True, check=True)
    gg.sh(f"{env} {binp} breakout grid {common} --levels {out}/levels.txt {segargs} {axargs} {sideargs} --cells {out}/dump.txt --out {out}/grid --dump {out}/dump.txt "
          f"> {out}/grid.log 2>&1; tail -n 2 {out}/grid.log | cut -c1-300")
    gg.sh(f"{env} {binp} breakout tick {common} --variants {out}/variants.txt --out {out}/tick > {out}/tick.log 2>&1; tail -n 2 {out}/tick.log | cut -c1-200")
    ax = json.load(open(f"{out}/grid/axes.json"))
    bad = 0
    if ax["natr_min"] != NATR_AX or ax["t1h"] != T1H_AX or ax["t24"] != T24_AX or ax.get("side", "short") != side:
        print(f"AXES.JSON differs: {ax['natr_min']} {ax['t1h']} {ax['t24']} side {ax.get('side')}")
        bad += 1
    ids = ax["levels"]
    cb = gg.decode_cells(f"{out}/grid/cells.bin", len(segs), len(ids))
    if len(cb) != len(cells):
        print(f"records {len(cb)} != listed cells {len(cells)}")
        bad += 1
    ntr = 0
    maxd = 0.0
    nz = 0
    per = {}   # (axis name, value) -> [cells, cells with trades, trades]
    for m, si, ix in cells:
        a = f"{out}/grid/dump/{m}/{side}-trades.csv"
        b = f"{out}/tick/{m}/{side}-trades.csv"
        if not os.path.exists(a) or not os.path.exists(b):
            print("NO FILE", m, os.path.exists(a), os.path.exists(b))
            bad += 1
            continue
        if open(a, "rb").read() != open(b, "rb").read():
            print("TRADES DIFFER", m)
            bad += 1
            continue
        rows = gg.read_trades(b)
        ntr += len(rows)
        nz += 1 if rows else 0
        for name, k, vals in (("natr_min", 2, NATR_AX), ("t1h", 3, T1H_AX), ("t24", 4, T24_AX)):
            r = per.setdefault((name, vals[ix[k]]), [0, 0, 0])
            r[0] += 1
            r[1] += 1 if rows else 0
            r[2] += len(rows)
        ref = gg.summary(rows, segs)
        got = cb[(ids.index(gg.SETS[si][0]), ix)]
        for k, (r, g) in enumerate(zip(ref, got)):
            sabs = sum(abs(net) for en, _, _, net in rows if segs[k][0] <= en // gg.DAY_MS <= segs[k][1])
            tol = [5e-7 * r[0] + 1e-9] * 4 + [1e-6 * sabs + 1e-9 * (r[0] + 1)]
            if r[0] != g[0] or r[1] != g[1] or any(abs(x - y) > t for x, y, t in zip(r[2:], g[2:], tol)):
                print("SUMMARY DIFFERS", m, "seg", k, "engine", r, "grid", g)
                bad += 1
                break
            maxd = max(maxd, max(abs(x - y) for x, y in zip(r[2:], g[2:])))
    tab = "; ".join(f"{n} {v}: {c[0]} cells / {c[1]} with trades / {c[2]} trades" for (n, v), c in sorted(per.items()))
    print(f"axes gate {w} side {side}: cells {len(cells)} (with trades {nz}), differences {bad}, trades in total {ntr}, max |sum diff| {maxd:.2e}, segs {segs}")
    print(f"per value: {tab}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        sys.exit(2)
    sys.exit(1 if gate(a[0], a[1], a[2], a[3] if len(a) > 3 else "short", int(a[4]) if len(a) > 4 else 24, int(a[5]) if len(a) > 5 else 1116) else 0)
