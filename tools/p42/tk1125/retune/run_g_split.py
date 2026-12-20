#!/usr/bin/env python3
"""TK-1125 run G: cut the open context of every tune month into window classes (glue only: no arithmetic of the engine, only a row filter).

usage: run_g_split.py <open ctx root: <block>/{windows.tsv,windows-open.tsv,tk.tsv,rank.tsv,natr/}> <out root> [<stored ctx root>]
Classes (every window of the open context is in exactly one of i, ii, iii-nk<k>; the unions iii, iv, open overlap them and are runs of their own):
  i        nk >= 6 and the selector «top 20, 24 h» arms a second (selmask bit 1)   = what the stored rules keep (D7, D4)
  ii       nk >= 6 and it does not                                                   = dropped by D7 only
  iii-nkK  K known bursts at the window start, K < 6                                 = dropped by D4 (K = 0 / 1 have no ladder: not in the context)
  iii      all of iii-nkK (nk < 6)
  iv       nk 2 - 4: the coin floor of the stored rule was unknown (nan); here it is the 15 % quantile of the K known depths, labelled by `fl_n`
  open     every window
Each class dir `<out>/<class>/<block>/` holds `windows.tsv` (the rows of the class, the open context's order) and symlinks to the open context's tk.tsv, rank.tsv, natr/.
Writes `<out>/classes.tsv` (class, block, windows, coins, windows with a floor from N depths for N = 2 .. 5+) and, with the stored ctx root, `<out>/i-vs-stored.txt`: the windows.tsv of class i against the stored one, per block.
"""
import os
import sys

BLOCKS = ["2026-10", "2026-11", "2026-12"]
MAIN_SEL = 1  # levers.MAIN_SEL: the selector «top 20, >= 1 wick in 24 h» (the D7 selector)
CLASSES = ["i", "ii", "iii-nk0", "iii-nk1", "iii-nk2", "iii-nk3", "iii-nk4", "iii-nk5", "iii", "iv", "open"]


def read(p):
    with open(p, encoding="utf-8", newline="") as f:
        return f.read().split("\n")[:-1]


def classes_of(nk, mask):
    """the classes a window with `nk` known bursts and the selector mask `mask` belongs to"""
    out = ["open"]
    if nk >= 6:
        out.append("i" if (mask >> MAIN_SEL) & 1 else "ii")
    else:
        out += ["iii", f"iii-nk{nk}"]
        if 2 <= nk <= 4:
            out.append("iv")
    return out


def main():
    root, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
    stored = sys.argv[3].rstrip("/") if len(sys.argv) > 3 else None
    summ = ["class\tblock\twindows\tcoins\tfloor_n2\tfloor_n3\tfloor_n4\tfloor_n5plus\tfloor_none"]
    cmp_lines = []
    for blk in BLOCKS:
        d = f"{root}/{blk}"
        w, o = read(f"{d}/windows.tsv"), read(f"{d}/windows-open.tsv")
        if len(w) != len(o):
            sys.exit(f"{blk}: windows.tsv {len(w)} lines, windows-open.tsv {len(o)}")
        hw, ho = w[0].split("\t"), o[0].split("\t")
        if hw != ["coin", "sym", "D", "wend", "src", "dfl"] or ho != ["coin", "sym", "D", "wend", "nk", "nw", "selmask", "fl_n"]:
            sys.exit(f"{blk}: unexpected headers {hw} / {ho}")
        rows = {c: [] for c in CLASSES}
        for lw, lo in zip(w[1:], o[1:]):
            a, b = lw.split("\t"), lo.split("\t")
            if a[:4] != b[:4]:
                sys.exit(f"{blk}: row order differs: {a[:4]} vs {b[:4]}")
            nk, mask, fl_n = int(b[4]), int(b[6]), int(b[7])
            dfl = a[5]
            if (dfl == "nan") != (fl_n == 0):
                sys.exit(f"{blk}: dfl {dfl} with fl_n {fl_n} at {a[:4]}")
            for c in classes_of(nk, mask):
                rows[c].append((lw, fl_n, a[1]))
        for c in CLASSES:
            r = rows[c]
            cdir = f"{out}/{c}/{blk}"
            os.makedirs(cdir, exist_ok=True)
            with open(f"{cdir}/windows.tsv", "w", encoding="utf-8", newline="") as f:
                f.write(w[0] + "\n" + "".join(x[0] + "\n" for x in r))
            for name in ("tk.tsv", "rank.tsv", "natr"):
                dst = f"{cdir}/{name}"
                if os.path.lexists(dst):
                    os.remove(dst)
                os.symlink(f"{os.path.abspath(d)}/{name}", dst)
            fl = [sum(1 for x in r if x[1] == n) for n in (2, 3, 4)] + [sum(1 for x in r if x[1] >= 5), sum(1 for x in r if x[1] == 0)]
            summ.append("\t".join([c, blk, str(len(r)), str(len({x[2] for x in r}))] + [str(x) for x in fl]))
        if stored:
            s = read(f"{stored}/{blk}/windows.tsv")
            mine = read(f"{out}/i/{blk}/windows.tsv")
            diff = sum(1 for x, y in zip(s, mine) if x != y) + abs(len(s) - len(mine))
            cmp_lines.append(f"{blk}: class i windows.tsv {len(mine) - 1} rows, stored {len(s) - 1} rows, differing lines {diff}")
    with open(f"{out}/classes.tsv", "w", encoding="utf-8", newline="") as f:
        f.write("\n".join(summ) + "\n")
    if stored:
        with open(f"{out}/i-vs-stored.txt", "w", encoding="utf-8", newline="") as f:
            f.write("\n".join(cmp_lines) + "\n")
        print("\n".join(cmp_lines))
    print("ok", out)


main()
