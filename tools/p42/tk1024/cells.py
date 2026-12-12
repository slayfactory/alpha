#!/usr/bin/env python3
"""TK-1024: the cell file of the batch (PS-1373 + amendment 1 PS-1374): 18 gate cells (stored, verbatim) + 78 new cells, built from the stored key lines of
`tools/p42/tk985/cells3.txt` by replacing keys in place (s, t_low, t_high, q, a, rr, bm). Names as `lib.name`; suffixes: `_L<lo>x<hi>`, `_m2q25`, `_m2tr4`, `_bm1`.

  python3 cells.py <cells3.txt> [--gate-only]  > cells1024.txt      (stdlib only; self-check: the builder reproduces every stored (S, M) line)
"""
import sys

BASE = {"K0N": "x_e25_cn", "K5N": "k5n_e25"}
PFX = {"K0N": "cn", "K5N": "k5"}
MC = {0.5: "05", 0.75: "075", 1: "1", 1.5: "15", 2: "2", 2.5: "25", 3: "3", 4: "4"}
GATE = [(s, m) for s in (2.5, 4, 10) for m in (1, 1.5, 2)]


def sc(s):
    return f"{float(s):.1f}".replace(".", "p")


def nm(line, s, m):
    return BASE[line] if (float(s) == 2.5 and float(m) == 1) else f"{PFX[line]}_s{sc(s)}_m{MC[float(m)]}"


def num(x):
    x = float(x)
    return str(int(x)) if x == int(x) else repr(x)


def build(base_line, s, tl=None, th=None, extra=()):
    """base key line (name stripped) -> keys with s and the ladder replaced in place."""
    toks = [t for t in base_line.split() if t.split("=")[0] not in ("s", "t_low", "t_high", "q", "a", "rr", "bm")]
    i = next(k for k, t in enumerate(toks) if t.startswith("fa="))          # s and the ladder sit before `fa` in the stored lines
    new = [f"s={num(s)}"] + ([f"t_low={num(tl)}", f"t_high={num(th)}"] if tl is not None else []) + [f"{k}={num(v)}" for k, v in extra]
    return " ".join(toks[:i] + new + toks[i:])


def kv(line):
    """key line -> {key: float or str}: the self-check compares VALUES (the stored lines write `s=4.0`, `s=10`, `t_low=2`)."""
    out = {}
    for t in line.split():
        k, v = t.split("=", 1)
        try:
            out[k] = float(v)
        except ValueError:
            out[k] = v
    return out


def new_cells(line):
    out = []                                                                 # (name, s, tl, th, extra)
    def mm(s, m, suf="", extra=()):
        out.append((nm(line, s, m) + suf, s, None if m == 1 else m, None if m == 1 else 5 * m, extra))
    for m in (2.5, 3, 4):                                                    # A
        mm(2.5, m)
    for lo, hi in ((2, 5), (1, 10), (1, 15), (3, 10)):                       # B ends
        out.append((f"{nm(line, 2.5, 1)}_L{num(lo)}x{num(hi)}", 2.5, lo, hi, ()))
    mm(2.5, 2, "q25", (("q", 25),)); mm(2.5, 2, "q75", (("q", 75),)); mm(2.5, 2, "tr4", (("a", 4), ("rr", 4)))
    for s in (5, 6, 8, 15, 25):                                              # C
        mm(s, 1)
    for s in (4, 6, 10, 15):                                                 # D
        for m in (3, 4):
            mm(s, m)
    for s in (6, 15):
        for m in (1.5, 2):
            mm(s, m)
    for s in (5, 8):
        mm(s, 2)
    mm(25, 2)
    for m in (1.5, 3, 4):                                                    # A9: the S 4-6 band
        mm(5, m)
    for s, m in ((2.5, 1), (4, 2), (10, 2)):                                 # E1 breakeven timing
        for bm in (1, 2):
            mm(s, m, f"_bm{bm}", (("bm", bm),))
    return out


def main():
    lines = {ln.split()[0]: ln.rstrip("\n") for ln in open(sys.argv[1]) if ln.strip()}
    gate_only = "--gate-only" in sys.argv
    allnames = []
    for line in BASE:
        base = lines[BASE[line]].split(" ", 1)[1]
        for s, m in GATE:                                                    # stored cells verbatim + the self-check of the builder
            n = nm(line, s, m)
            st = lines[n].split(" ", 1)[1]
            tl, th = (None, None) if m == 1 else (m, 5 * m)
            assert kv(build(base, s, tl, th)) == kv(st), f"builder differs from stored {n}"
            print(lines[n])
            allnames.append(n)
        if gate_only:
            continue
        for n, s, tl, th, extra in new_cells(line):
            assert n not in lines and n not in allnames, f"{n} exists"
            print(f"{n} {build(base, s, tl, th, extra)}")
            allnames.append(n)
    assert len(set(allnames)) == len(allnames)
    print(f"# cells: {len(allnames)}", file=sys.stderr)


if __name__ == "__main__":
    main()
