#!/usr/bin/env python3
"""TK-1125 gap rows 5 / 6: the cells file of the stop cells for the Rust walker (`alpha-wick walk --cells`). Glue only: it copies the six control rows of the walker's own cells files
(`cells102.tsv`, `cells-p5d.tsv`) and writes the new rows as `name tau natf p0 .. p21`; it computes nothing (the walker, `src/wickwalk/`, does).
Usage: python wick_g56_cells.py <cells102.tsv> <cells-p5d.tsv> <out cells-g56.tsv>
Parameters (kernel::P_*): 0 stopcap, 1 stoppx, 16 rgk, 17 rgx, 18 offd (-1 = the rest of the window, x > 0 = x ms), 19 rest (resting stop order), 20 rgon (the stop AT the rung), 21 rgfar (the farthest stop of the open fills)."""
import sys

NPAR = 22
OFFS = (("offw", -1.0), ("off1h", 3.6e6), ("off6h", 2.16e7), ("off24h", 8.64e7))
CONTROLS = ("ctrl-live", "stk-stopcap2", "stk-stoppx2", "stk-stoppx4", "stk-rgk0.25", "stk-rgk0.5")


def read(path):
    out = {}
    for ln in open(path, encoding="utf-8").read().splitlines():
        if not ln or ln.startswith("#"):
            continue
        f = ln.split("\t")
        out[f[0]] = [float(x) for x in f[3:]] + [0.0] * (NPAR - (len(f) - 3))
    return out


def line(name, par):
    return "\t".join([name, "0.0", "0"] + [repr(float(x)) for x in par])


def main(a, b, out):
    src = read(a)
    src.update(read(b))
    base = {n: src[n] for n in CONTROLS}
    base["stk-rgk0"] = [0.0] * NPAR
    base["stk-rgk0"][20] = 1.0
    r01 = [0.0] * NPAR
    r01[16] = 0.1
    base["stk-rgk0.1"] = r01
    cells = [(n, base[n]) for n in CONTROLS] + [("stk-rgk0", base["stk-rgk0"]), ("stk-rgk0.1", base["stk-rgk0.1"])]
    for bn in ("stk-stopcap2", "stk-stoppx2", "stk-stoppx4", "stk-rgk0.25", "stk-rgk0.5", "stk-rgk0"):
        for tag, ms in OFFS:
            p = list(base[bn])
            p[18] = ms
            cells.append((f"{bn}-{tag}", p))
    for bn in ("stk-stopcap2", "stk-stoppx2", "stk-stoppx4", "stk-rgk0", "stk-rgk0.1", "stk-rgk0.25", "stk-rgk0.5"):
        p = list(base[bn])
        p[19] = 1.0
        cells.append((f"{bn}-rest", p))
    for bn in ("stk-rgk0", "stk-rgk0.1", "stk-rgk0.25", "stk-rgk0.5"):
        p = list(base[bn])
        p[21] = 1.0
        cells.append((f"{bn}-far", p))
        p = list(p)
        p[19] = 1.0
        cells.append((f"{bn}-far-rest", p))
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# TK-1125 G56: name tau natf p0..p21 (kernel::P_*)\n")
        for n, p in cells:
            fh.write(line(n, p) + "\n")
    print(f"{out}: {len(cells)} cells")


if __name__ == "__main__":
    main(*sys.argv[1:4])
