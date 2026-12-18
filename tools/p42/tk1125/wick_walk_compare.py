#!/usr/bin/env python3
"""TK-1125: equality of the Rust stack walker (`alpha-wick walk`) with the stored output of the Python walker.
For each cell of the Rust run, the stored rows of the SAME cell (P5b run file: the 89 cells; P5c run file: the 13 new cells, named `<cell>@p5c` on the Rust side; P5d run file: the rung cells) are matched by (coin, D, src, entry index)
and the eight columns of the walker (exit index, exit time, exit price, how, net bps, mfe, mae, cut flag) are compared EXACTLY (`==`, NaN = NaN); the M rows (largest drawdown of the MTM and of the realised equity, lowest mark,
marks, fills; per coin and cell) likewise; a stored row of a coin without any fill (all zeros) is counted as `m_empty`.
  python wick_walk_compare.py <rust out dir> <label> <stored.npz>[:suffix] ...      e.g.  out-r3-ph0 r3-ph0 wick-p5b/run-r3-ph0.npz wick-p5c/run-r3-ph0.npz:@p5c
Prints one JSON line: cell-runs equal / total, fills equal / total, the largest absolute difference (overall and per column), M rows equal / total, the first mismatching cell-runs."""
import json
import sys

import numpy as np

XC = ("kx", "t_out", "p_out", "how", "net", "mfe", "mae", "cut")


def same(a, b):
    return (a == b) | (np.isnan(a) & np.isnan(b))


def main():
    out, label, stored = sys.argv[1], sys.argv[2], sys.argv[3:]
    rows = np.fromfile(f"{out}/rows.f64", dtype="<f8").reshape(-1, 13)
    mrows = np.fromfile(f"{out}/m.f64", dtype="<f8").reshape(-1, 7)
    names = open(f"{out}/cells.txt", encoding="utf-8").read().split("\n")[:-1]
    runs = []
    for s in stored:
        path, _, suf = s.partition(":")
        z = np.load(path, allow_pickle=True)
        fc = {str(c): i for i, c in enumerate(z["fcols"])}
        cfgs = [str(c) for c in z["cfgs"]]
        runs.append((z, fc, cfgs, suf, [str(x) for x in z["syms"]], [str(x) for x in z["mcols"]]))
    res = dict(label=label, cell_runs=0, cell_runs_equal=0, fills=0, fills_equal=0, max_abs=0.0, max_abs_col={c: 0.0 for c in XC}, m_rows=0, m_equal=0, m_empty=0, m_max_abs=0.0, not_found=[], mismatches=[])
    for ci, name in enumerate(names):
        hit = None
        for z, fc, cfgs, suf, syms, mc in runs:
            if suf:
                base = name[:-len(suf)] if name.endswith(suf) else None
            else:
                base = name if "@" not in name else None
            if base is not None and base in cfgs:
                hit = (z, fc, cfgs.index(base), suf)
                break
        if hit is None:
            res["not_found"].append(name)
            continue
        z, fc, si, suf = hit
        F = z["F"]
        S = F[F[:, fc["cfg"]] == si]
        S = S[np.lexsort((S[:, fc["ie"]], S[:, fc["src"]], S[:, fc["D"]], S[:, fc["coin"]]))]
        R = rows[rows[:, 0] == ci]
        R = R[np.lexsort((R[:, 4], R[:, 3], R[:, 2], R[:, 1]))]
        res["cell_runs"] += 1
        res["fills"] += len(S)
        if len(S) != len(R) or not (np.array_equal(S[:, fc["coin"]], R[:, 1]) and np.array_equal(S[:, fc["D"]], R[:, 2]) and np.array_equal(S[:, fc["ie"]], R[:, 4])):
            res["mismatches"].append(dict(cell=name, why=f"rows differ in count or key: stored {len(S)}, rust {len(R)}"))
            continue
        eq = np.ones(len(S), bool)
        for j, c in enumerate(XC):
            a, b = S[:, fc[c]], R[:, 5 + j]
            e = same(a, b)
            eq &= e
            d = np.abs(a - b)
            d = d[~np.isnan(d)]
            if len(d):
                res["max_abs_col"][c] = max(res["max_abs_col"][c], float(d.max()))
        res["fills_equal"] += int(eq.sum())
        if eq.all():
            res["cell_runs_equal"] += 1
        elif len(res["mismatches"]) < 12:
            res["mismatches"].append(dict(cell=name, why=f"{int((~eq).sum())} of {len(S)} fills differ"))
        # the M rows of the cell
        M = z["M"]
        mc = [str(x) for x in z["mcols"]]
        Ms = M[M[:, 0] == si]
        Mr = mrows[mrows[:, 0] == ci]
        for r in Ms:
            q = Mr[Mr[:, 1] == r[1]]
            res["m_rows"] += 1
            if len(q) != 1:
                if r[6] == 0 and r[2] == 0 and r[3] == 0 and r[4] == 0 and r[5] == 0:           # a coin of the run without a fill: the stored row is all zeros, the Rust run has no row for it
                    res["m_empty"] += 1
                continue
            q = q[0]
            ok = all(same(np.array(r[k]), np.array(q[k])) for k in (2, 3, 4, 5, 6))
            res["m_equal"] += int(ok)
            res["m_max_abs"] = max(res["m_max_abs"], max(abs(float(r[k]) - float(q[k])) for k in (2, 3, 4, 5, 6)))
    res["max_abs"] = max(res["max_abs_col"].values())
    print(json.dumps(res))


if __name__ == "__main__":
    main()
