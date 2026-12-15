#!/usr/bin/env python3
"""TK-1108 parity: the engine's in-process per-trade result of a cell (`xref-<cell>.csv`, written beside the table by `P42_XCELLS`) against the grid engine's trace
(`breakout xgrid --parity`), trade by trade: same set of trades (sym, level, sig_ms), same entry_ms / exit_ms / entry_px / kind / takes, money equal.

usage: parity.py <xref root> <parity root> [--tol 1e-9]
  <xref root>   = the P42_XTABLE dir, layout <root>/<window>/<entry id>/xref-<cell>.csv   (the engine writes <root>/<entry id>/ per call; one call per window, so pass the per-window roots)
  <parity root> = the `--out` of `xgrid --parity`, layout <root>/<window>/<cell>.csv
Both layouts are found by walking: pairs are (window, cell)."""
import csv, glob, os, sys

def rows(path):
    out = {}
    for r in csv.DictReader(open(path, encoding="utf-8")):
        out[(r["sym"], r["level"], r["sig_ms"])] = r
    return out

def main():
    xref_root, par_root = sys.argv[1], sys.argv[2]
    tol = float(sys.argv[sys.argv.index("--tol") + 1]) if "--tol" in sys.argv else 1e-9
    tot = dict(cells=0, trades=0, missing=0, extra=0, diff=0)
    maxd = 0.0
    bad = []
    for pw in sorted(glob.glob(os.path.join(par_root, "*"))):
        w = os.path.basename(pw)
        for pc in sorted(glob.glob(os.path.join(pw, "*.csv"))):
            cell = os.path.basename(pc)[:-4]
            cands = glob.glob(os.path.join(xref_root, w, "*", f"xref-{cell}.csv")) + glob.glob(os.path.join(xref_root, w, f"xref-{cell}.csv"))
            if not cands:
                continue
            a, b = rows(cands[0]), rows(pc)
            tot["cells"] += 1
            tot["trades"] += len(a)
            for k in a.keys() - b.keys():
                tot["missing"] += 1; bad.append((w, cell, k, "not in grid"))
            for k in b.keys() - a.keys():
                tot["extra"] += 1; bad.append((w, cell, k, "not in engine"))
            for k in a.keys() & b.keys():
                x, y = a[k], b[k]
                same = all(x[c] == y[c] for c in ("entry_ms", "exit_ms", "entry_px_e8", "kind", "takes"))
                d = max(abs(float(x[c]) - float(y[c])) for c in ("gross", "fees", "funding", "net"))
                maxd = max(maxd, d)
                if not same or d > tol:
                    tot["diff"] += 1; bad.append((w, cell, k, f"{[(c, x[c], y[c]) for c in ('entry_ms','exit_ms','entry_px_e8','kind','takes','net') if x[c] != y[c]][:4]} d={d:.3e}"))
    print(f"parity: cells {tot['cells']}, engine trades {tot['trades']}, missing in grid {tot['missing']}, extra in grid {tot['extra']}, different {tot['diff']}, max |Δ| money {maxd:.3e} $")
    for b in bad[:25]:
        print("  ", *b)
    sys.exit(1 if (tot["missing"] or tot["extra"] or tot["diff"]) else 0)

main()
