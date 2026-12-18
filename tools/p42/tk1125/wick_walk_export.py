#!/usr/bin/env python3
"""TK-1125: the flat inputs of the Rust stack walker (`alpha-wick`, `src/wickwalk/`), written from the stored run files of P5b / P5c / P5d.
Owner: «а зачем так долго?» · «на питон?)» · «в че с растом?)» · «И почему 3 часа это быстро?»

  fills <run.npz> <capitals.csv> <out.tsv>     the STORED fills of one base at one phase (the `ctrl-live` rows, cfg 0) with the window end, the capital of the coin and the NATR at the decision (NaN when the file has none, P5b)
  cells <out cells102.tsv> <out cells-p5d.tsv>  the cell parameter vectors: the 89 cells of P5b as they ran (tau 0, no NATR) + the 13 NATR / centre-memory cells of P5c as they ran (name `<cell>@p5c`, NATR on, tau as set) = 102;
                                                the five stops-from-the-rung cells of P5d (`stk-rgk*`, `stk-rgx*`) = the second file
Run on srv with the research venv, PYTHONPATH = a copy of tools/p42/tk1125 (the engine modules import numba and the tick-store readers):
  P5_ENGINE=r3 P5_CELL=0.33:0:1:0 P5_PHASE=0 PYTHONPATH=<code> /data/tk592/venv/bin/python wick_walk_export.py fills <run.npz> <caps.csv> <out.tsv>
The floats are written with `repr` (the shortest string that reads back to the same double), so the Rust side reads the exact values of the stored arrays."""
import os
import sys

import numpy as np

MS0 = 1_791_936_000_000                                      # 2026-10-14 00:00 UTC (wick_r2.MS0 = wick_r3.MS0)
MS1 = 1_794_614_400_000                                      # 2026-11-14 00:00 UTC
OFF = 172_800                                                # wick_p5.OFF: seconds kept before ms0 in a coin's series
NEW_P5C = ("stk-stopnat", "stk-takenat", "stk-rr-nat", "stk-mem")


def f(x):
    return repr(float(x))


def export_fills(run, caps_csv, out):
    import pandas as pd
    import wick_p5d as p5d
    z = np.load(run, allow_pickle=True)
    fc = {str(c): i for i, c in enumerate(z["fcols"])}
    cfgs = [str(c) for c in z["cfgs"]]
    assert cfgs[0] == "ctrl-live", cfgs[0]
    F, W = z["F"], z["W"]
    syms = [str(s) for s in z["syms"]]
    caps = pd.read_csv(caps_csv).set_index("coin")["capital"]
    wend = {(int(r[0]), float(r[1])): float(r[2]) for r in W}
    R = F[F[:, fc["cfg"]] == 0]
    lad = [float(x) for x in p5d.LAD]
    meta = f"#meta phase={int(z['phase'][0])} ms0={MS0} ms1={MS1} off={OFF} lad={','.join(repr(x) for x in lad)} base={str(z['base'][0])} rows={len(R)}"
    cols = ("coin", "sym", "D", "wend", "src", "rung", "sd", "ie", "t_in", "p_in", "level", "centre", "sigma", "unit", "sec", "natf", "cap")
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(meta + "\n" + "\t".join(cols) + "\n")
        for r in R:
            c = int(r[fc["coin"]])
            D = float(r[fc["D"]])
            assert D == int(D) and wend[(c, D)] == int(wend[(c, D)]), "D / wend must be whole ms"
            nat = r[fc["natf"]] if "natf" in fc else float("nan")
            fh.write("\t".join([str(c), syms[c], f(D), f(wend[(c, D)]), f(r[fc["src"]]), f(r[fc["rung"]]), f(r[fc["sd"]]), f(r[fc["ie"]]), f(r[fc["t_in"]]), f(r[fc["p_in"]]), f(r[fc["level"]]), f(r[fc["centre"]]),
                                f(r[fc["sigma"]]), f(r[fc["unit"]]), f(r[fc["sec"]]), f(nat), f(caps.get(syms[c], 0.0))]) + "\n")
    print(f"fills {out}: {len(R)} rows, {len({int(x) for x in R[:, fc['coin']]})} coins, phase {int(z['phase'][0])}, base {z['base'][0]}")


def cell_line(name, tau, natf, par):
    assert len(par) == 18
    return "\t".join([name, f(tau), "1" if natf else "0"] + [f(x) for x in par])


def export_cells(out102, outd, p5b_names="/data/tk1125/p5b-in/stack_names.txt", p5c_names="/data/tk1125/p5c-in/stack_names.txt"):
    import wick_p5d as p5d
    import wick_r5 as r5
    allc = {c["name"]: c for c in r5.build_cells() if c["kind"] == "stack"}
    b = [x for x in open(p5b_names, encoding="utf-8").read().strip().split(",") if x]
    cn = [x for x in open(p5c_names, encoding="utf-8").read().strip().split(",") if x]
    new = [x for x in cn if x.startswith(NEW_P5C)]
    assert len(b) == 89 and len(new) == 13, (len(b), len(new))
    lines = ["# name\ttau\tnatf\tp0..p17 (kernel::P_*): the 89 P5b cells as they ran (tau 0, no NATR), then the 13 P5c cells as they ran"]
    for n in b:
        lines.append(cell_line(n, 0.0, False, allc[n]["par"]))
    for n in new:
        lines.append(cell_line(n + "@p5c", allc[n]["tau"], True, allc[n]["par"]))
    open(out102, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    rg = [c for c in p5d.CELLS if c["name"].startswith(("stk-rgk", "stk-rgx"))]
    assert len(rg) == 5
    open(outd, "w", encoding="utf-8", newline="\n").write("\n".join(["# the five stops-from-the-rung cells of P5d"] + [cell_line(c["name"], 0.0, False, c["par"]) for c in rg]) + "\n")
    print(f"cells {out102}: {len(b)} + {len(new)} = {len(b) + len(new)}; {outd}: {len(rg)}")


if __name__ == "__main__":
    if sys.argv[1] == "fills":
        export_fills(*sys.argv[2:5])
    elif sys.argv[1] == "cells":
        export_cells(*sys.argv[2:4])
    else:
        raise SystemExit(f"unknown command {sys.argv[1]}")
