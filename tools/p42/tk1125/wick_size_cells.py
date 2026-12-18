#!/usr/bin/env python3
"""TK-1125 size levers: the cells file for the Rust walker (`alpha-wick walk --cells`). Glue only: it writes parameter rows `name tau natf p0 .. p25`, it computes nothing (the walker, `src/wickwalk/`, does).
Usage: python wick_size_cells.py <out cells-size.tsv>
Hosts (the cells a lever sits on): `ctrl-live` (no exit: the base) and `stk-rgk0.25-offw` (the best stop so far: the stop 0.25 x D beyond the deepest rung, ladder off for the rest of the window).
Levers (kernel::P_*): 22 scutr (size cut in loss at R x 1 % of the coin's capital), 23 scutf (the fraction cut), 24 natrsz (1 = size ~ 1 / NATR, exposure matched), 25 rwt (rung weight tilt, > 0 front-loaded)."""
import sys

NPAR = 26
P_RGK, P_OFFD, P_SCUTR, P_SCUTF, P_NATRSZ, P_RWT = 16, 18, 22, 23, 24, 25
HOSTS = (("ctrl-live", {}), ("stk-rgk0.25-offw", {P_RGK: 0.25, P_OFFD: -1.0}))
CUT_R = (1.0, 2.0)
CUT_F = (0.25, 0.5, 0.75)
TILTS = (("rwF", 0.5), ("rwB", -0.5))


def row(name, pars):
    par = [0.0] * NPAR
    for i, v in pars.items():
        par[i] = float(v)
    return "\t".join([name, "0.0", "0"] + [repr(v) for v in par])


def main(out):
    lines = []
    for host, hp in HOSTS:
        lines.append(row(host, hp))
        for r in CUT_R:
            for f in CUT_F:
                lines.append(row(f"{host}-scut{r:g}-f{f:g}", {**hp, P_SCUTR: r, P_SCUTF: f}))
        lines.append(row(f"{host}-natrsz", {**hp, P_NATRSZ: 1.0}))
        for tag, a in TILTS:
            lines.append(row(f"{host}-{tag}", {**hp, P_RWT: a}))
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# TK-1125 size levers: name tau natf p0..p25 (kernel::P_*)\n")
        fh.write("\n".join(lines) + "\n")
    print(f"{out}: {len(lines)} cells ({len(HOSTS)} hosts + {len(lines) - len(HOSTS)} lever cells)")


if __name__ == "__main__":
    main(sys.argv[1])
