#!/usr/bin/env python3
"""TK-1116: gate of `breakout grid` on the K0N + e base against `breakout tick` (the engine's own portfolio run).

  grid_gate.py <bin> <window> <out dir> [cells per set, 24] [seed]

For one window: level sets (the K0N + e base and four level / filter variants) go through `breakout grid --ftab @hot --e-axis …`;
the same cells (full variant lines, K0N filters `nc24 = 190000`, `fa = s0004 fo = hi fv = 0.5 fu = 1`, `s = 2.5`) go through `breakout tick --ftab @hot`.
Checks per chosen cell: (1) `short-trades.csv` of the grid dump equals the engine's byte for byte; (2) the cell summary in `cells.bin` (per segment: N, N target,
Σ net, peak, trough, drawdown, Σ net²) equals the summary recomputed from the engine's trades (N and N target exact; the sums within the 6-decimal print of the csv).
Only on srv (paths /data/…); the caller holds the engine lock (shared: P42_MODE=shared). Exit 1 on any difference; the first one is printed.
"""
import itertools
import os
import random
import struct
import subprocess
import sys
from datetime import date

E_AXIS = [0.05, 0.1, 0.15, 0.25, 0.3]
E2 = [0.0, 0.03, 0.05, 0.1]
NATR = [0.1, 0.2, 0.3, 0.4]
T1H = [0.3, 0.4, 0.5, 0.6, 0.7]
T24 = [20, 50, 100]
FW = [30, 60, 120]
FX = [240, 300, 400, 600, 900]
NW = 16
SIZES = [5, 4, 4, 5, 3, NW]
BASE_CELL = (3, 2, 3, 3, 0, 1)   # e = 0.25, e2 = 0.05, natr_min = 0.4, t1h = 0.6, t24 = 20, fw = 30 fx = 240 (the lane base)
K0N = "nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1"
DAY_MS = 86_400_000
START_DAY = 14
SEG_BYTES = 44
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
WINS_SH = "/data/tk1107c/code/windows1107.sh"
OWN = {  # as tools/p42/tk1108/batch_bench.sh
    "y08": ("2025-08-01", "2025-08-31"), "y09": ("2025-09-01", "2025-09-30"), "y10": ("2025-10-01", "2025-10-31"),
    "y11": ("2025-11-01", "2025-11-30"), "y12": ("2025-12-01", "2025-12-31"), "m01": ("2026-01-01", "2026-01-31"),
    "m02": ("2026-02-01", "2026-02-28"), "m03": ("2026-03-01", "2026-03-31"), "m04": ("2026-04-01", "2026-04-30"),
    "m05": ("2026-05-01", "2026-05-31"), "m06": ("2026-06-01", "2026-06-30"), "wa": ("2026-07-01", "2026-08-25"),
    "wb": ("2026-08-26", "2026-09-24"), "wc": ("2026-09-25", "2026-11-13"), "n1": ("2026-11-14", "2026-11-24"),
    "fwd": ("2026-11-25", "2026-12-10"),
}
# (id, level keys, filter keys): the base K0N + e set, a level value tf / d / k, the same base with fu = 0, the base without any engine filter, a fresh-level key pair (fw = 0 cells only) and n_bounce = 3
SETS = [
    ("L0", "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2", K0N),
    ("L1", "tf=60 k=2 d=0.8 n_bounce=2 tau=0.2", K0N),
    ("L2", "tf=30 k=2 d=0.5 n_bounce=2 tau=0.2", K0N),
    ("L3", "tf=30 k=3 d=0.8 n_bounce=2 tau=0.2", K0N),
    ("L4", "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2", "nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=0"),
    ("L5", "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2", ""),
    ("L6", "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 fh=4 fm=50", K0N),   # the fresh-level keys of L-70 (the critic: «не проверено» that they reach the grid)
    ("L7", "tf=30 k=2 d=0.8 n_bounce=3 tau=0.2 lz=0", K0N),         # n_bounce = 3 needs lz = 0, as the TK-790 sets (`pk` is refused on this graph: lm = 1 excludes it)
]


def win_of(wi):
    return (0, 0) if wi == 0 else (FW[(wi - 1) // 5], FX[(wi - 1) % 5])


def cell_keys(ix):
    ei, e2i, ni, ti, t24i, wi = ix
    s = f"e={E_AXIS[ei]} e2={E2[e2i]} natr_min={NATR[ni]} t1h={T1H[ti]} t24={T24[t24i]}"
    fw, fx = win_of(wi)
    return s + (" fw=0 fx=0 ft=1 fc=1" if fw == 0 else f" fw={fw} fx={fx}")


def win_env(w):
    """The window's inputs, as batch_bench.sh takes them from windows1107.sh."""
    sh = f""". {WINS_SH}
case {w} in
  m0*) CA=/data/tk1055/r/tk947w/{w}/cache; TR=/data/tk1055/r/tk947w/{w}/aggtrades; SY=$(cat /data/tk1055/r/tk947w/{w}/symbols.txt); TS=/data/tk1055/r/tk947w/ticks ;;
  y*) CA=${{P42_CACHE[{w}]}}; TR=${{P42_TRADES[{w}]}}; SY=$(cat ${{P42_SYMS[{w}]}}); TS=$P42_TICKS25 ;;
  fwd) CA=${{P42_CACHE[{w}]}}; TR=${{P42_TRADES[{w}]}}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS ;;
  *) CA=${{P42_CACHE[{w}]}}; TR=${{P42_TRADES[{w}]}}; SY=$(cat ${{P42_SYMS[{w}]}}); TS=$P42_TICKS ;;
esac
printf '%s\\n%s\\n%s\\n%s\\n%s\\n' "$CA" "$TR" "$SY" "$TS" "${{P42_WT0[{w}]}}"
"""
    r = subprocess.run(["bash", "-c", sh], check=True, capture_output=True, text=True).stdout.split("\n")
    ca, tr, sy, ts, t0 = r[:5]
    return dict(cache=ca, trades=tr, syms=sy, ticks=ts, t0=t0)


def seg_days(w, t0):
    t0d = date.fromisoformat(t0)
    lo, hi = (date.fromisoformat(x) for x in OWN[w])
    a, b = (lo - t0d).days, (hi - t0d).days
    mid = (a + b) // 2
    return [(a, mid), (mid + 1, b)]


def pick_cells(rnd, n, win0=False):
    """Cells of one set; `win0` — only the window variant 0 (fw = 0): the fresh-level keys `fh` / `fm` need `fw = 0` (the engine refuses `fw > 0` with `fh > 0`)."""
    if win0:
        base0 = BASE_CELL[:5] + (0,)
        got = [base0] + [(e,) + base0[1:] for e in range(5) if e != base0[0]]
        while len(got) < n:
            ix = tuple(rnd.randrange(h) for h in SIZES[:5]) + (0,)
            if ix not in got:
                got.append(ix)
        return got
    got = [BASE_CELL]
    got += [(e,) + BASE_CELL[1:] for e in range(5) if e != BASE_CELL[0]]            # the e axis at the base
    got += [BASE_CELL[:1] + (e2,) + BASE_CELL[2:] for e2 in range(4) if e2 != BASE_CELL[1]]
    got += [BASE_CELL[:5] + (wi,) for wi in (0, 15) if wi != BASE_CELL[5]]
    while len(got) < n:
        ix = tuple(rnd.randrange(h) for h in SIZES)
        if ix not in got:
            got.append(ix)
    return got


def decode_cells(path, nseg, nsets):
    """cells.bin -> {(set no, ix): [(n, nt, sum, peak, trough, dd, sq) per segment]}."""
    data = open(path, "rb").read()
    rec = 8 + nseg * SEG_BYTES
    out = {}
    assert len(data) % rec == 0, "cells.bin: size is not a multiple of the record"
    for o in range(0, len(data), rec):
        ls, = struct.unpack_from("<H", data, o)
        ix = tuple(data[o + 2: o + 8])
        segs = []
        for k in range(nseg):
            p = o + 8 + k * SEG_BYTES
            n, nt = struct.unpack_from("<HH", data, p)
            segs.append((n, nt) + struct.unpack_from("<5d", data, p + 4))
        out[(ls, ix)] = segs
    return out


def read_trades(path):
    rows = []
    with open(path) as f:
        head = f.readline().strip().split(",")
        c = {k: i for i, k in enumerate(head)}
        for line in f:
            x = line.rstrip("\n").split(",")
            rows.append((int(x[c["entry_ms"]]), int(x[c["exit_ms"]]), int(x[c["takes"]]), float(x[c["net"]])))
    return rows


def summary(rows, segs):
    res = []
    for lo, hi in segs:
        sel = [(ex, net, tk) for en, ex, tk, net in rows if lo <= en // DAY_MS <= hi]
        n, nt = len(sel), sum(1 for _, _, tk in sel if tk >= 1)
        sm = sum(net for _, net, _ in sel)
        sq = sum(net * net for _, net, _ in sel)
        cum = peak = trough = run = dd = 0.0
        for _, net, _ in sorted(sel, key=lambda x: x[0]):   # stable, as the grid's `sort_by_key(exit_ms)`
            cum += net
            run = max(run, cum)
            peak = max(peak, cum)
            trough = min(trough, cum)
            dd = max(dd, run - cum)
        res.append((n, nt, sm, peak, trough, dd, sq))
    return res


def sh(cmd):
    return subprocess.run(cmd, shell=True, check=True)


def gate(binp, w, out, ncell=24, seed=1116):
    rnd = random.Random(seed)
    we = win_env(w)
    segs = seg_days(w, we["t0"])
    os.makedirs(out, exist_ok=True)
    cells = []   # (label, set no, ix)
    for si, (sid, lk, fk) in enumerate(SETS):
        for ix in pick_cells(rnd, ncell, win0="fh=" in lk):
            cells.append((f"{sid}_" + "".join(str(x) if x < 10 else chr(87 + x) for x in ix), si, ix))
    open(f"{out}/levels.txt", "w").write("".join(f"{sid} {lk} {fk}\n".replace("  ", " ") for sid, lk, fk in SETS))
    open(f"{out}/dump.txt", "w").write("".join(f"{m} {SETS[si][0]} " + " ".join(map(str, ix)) + "\n" for m, si, ix in cells))
    open(f"{out}/variants.txt", "w").write("".join(f"{m} {SETS[si][1]} {SETS[si][2]} {cell_keys(ix)}\n".replace("  ", " ") for m, si, ix in cells))
    env = f"P42_T0={we['t0']} P42_SIDES=short"
    common = (f"--cache {we['cache']} --trades {we['trades']} --symbols '{we['syms']}' --threads {os.environ.get('GATE_THREADS', 6)} --cap-gb 8 "
              f"--tick-store {we['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {GRAPH} --ftab @hot")
    segargs = " ".join(f"--seg {a}:{b}" for a, b in segs)
    sh(f"rm -rf {out}/grid {out}/tick")
    sh(f"{env} {binp} breakout grid {common} --levels {out}/levels.txt {segargs} --e-axis {','.join(map(str, E_AXIS))} --out {out}/grid --dump {out}/dump.txt > {out}/grid.log 2>&1; tail -n 4 {out}/grid.log | cut -c1-300")
    sh(f"{env} {binp} breakout tick {common} --variants {out}/variants.txt --out {out}/tick > {out}/tick.log 2>&1; tail -n 2 {out}/tick.log | cut -c1-200")
    cb = decode_cells(f"{out}/grid/cells.bin", len(segs), len(SETS))
    bad = 0
    ntr = 0
    maxd = 0.0
    nz = 0   # cells with at least one trade
    for m, si, ix in cells:
        a = f"{out}/grid/dump/{m}/short-trades.csv"
        b = f"{out}/tick/{m}/short-trades.csv"
        if not os.path.exists(a) or not os.path.exists(b):
            print("NO FILE", m, os.path.exists(a), os.path.exists(b))
            bad += 1
            continue
        if open(a, "rb").read() != open(b, "rb").read():
            print("TRADES DIFFER", m)
            bad += 1
            continue
        rows = read_trades(b)
        ntr += len(rows)
        ref = summary(rows, segs)
        got = cb[(si, ix)]
        nz += 1 if rows else 0
        for k, (r, g) in enumerate(zip(ref, got)):
            # the csv prints net with 6 decimals: an error <= 5e-7 per trade; sum / peak / trough / drawdown are sums of nets, Σ net² carries 2 |net| times that
            sabs = sum(abs(net) for en, _, _, net in rows if segs[k][0] <= en // DAY_MS <= segs[k][1])
            tol = [5e-7 * r[0] + 1e-9] * 4 + [1e-6 * sabs + 1e-9 * (r[0] + 1)]
            if r[0] != g[0] or r[1] != g[1] or any(abs(x - y) > t for x, y, t in zip(r[2:], g[2:], tol)):
                print("SUMMARY DIFFERS", m, "seg", k, "engine", r, "grid", g)
                bad += 1
                break
            maxd = max(maxd, max(abs(x - y) for x, y in zip(r[2:], g[2:])))
    print(f"gate {w}: cells {len(cells)} (with trades {nz}), differences {bad}, trades in total {ntr}, max |sum diff| {maxd:.2e}, segs {segs}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        sys.exit(2)
    sys.exit(1 if gate(a[0], a[1], a[2], int(a[3]) if len(a) > 3 else 24, int(a[4]) if len(a) > 4 else 1116) else 0)
