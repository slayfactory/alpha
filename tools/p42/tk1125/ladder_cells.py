"""TK-1125: the cells of the ladder run (kb/task/TK-1125/macd-exit/ladder-prereg.md § 3), one file per phase.

    python ladder_cells.py TEMPLATE.tsv OUT_DIR     # as state_exit_cells.py; run by GEN=ladder_cells.py W=/data/tk1125/ladder bash two_set.sh cells | run
"""
import sys

from two_set_cells import COST, HOST, MAIN, PHASES, p_set

FIRST, WIDE = MAIN[3], (12, 104, 42)
LS = (0.25, 0.35, 0.45, 0.6)
STORED = ";ls=0.25;lk=2;ln=10;"
# id, group, ls, lk, ln, lr (0 = the stored list), floor %, cap, exit, what
CELLS = [
    (4300, "gate", 0.25, 2, 10, 0, "2.5", 10, FIRST, "base = stored 4030, cap 10"),
    (4301, "e", 0.25, 2, 10, 0, "2.5", 0, FIRST, "base without the cap"),
] + [(4301 + i, "a", ls, 2, 10, 0, "2.5", 0, FIRST, "stored list, ls %g" % ls) for i, ls in enumerate(LS) if i] + [
    (4310 + 10 * j + i, "b", ls, 2, ln, lr, "2.5", 0, FIRST, "ls %g, lr %g, %d rungs" % (ls, lr, ln)) for j, (lr, ln) in enumerate(((1.2, 16), (1.3, 13), (1.5, 9))) for i, ls in enumerate(LS)
] + [
    (4340, "c", 0.25, 2, 10, 0, "3", 0, FIRST, "stored list, floor 3.0 %"),
    (4341, "c", 0.25, 2, 10, 0, "3.5", 0, FIRST, "stored list, floor 3.5 %"),
    (4342, "d", 0.6, 1, 11, 1.2, "2.5", 0, FIRST, "M-MACD bridge: ls 0.6, lr 1.2, 11 rungs"),
    (4343, "d", 0.7, 1, 15, 1.1, "2.5", 0, FIRST, "M-MACD bridge: ls 0.7, lr 1.1, 15 rungs"),
    (4350, "f", 0.25, 2, 10, 0, "2.5", 0, WIDE, "exit 12/104/42, base ladder"),
    (4351, "f", 0.25, 2, 10, 0, "3.5", 0, WIDE, "exit 12/104/42, floor 3.5 %"),
    (4352, "f", 0.7, 1, 15, 1.1, "2.5", 0, WIDE, "exit 12/104/42, ls 0.7, lr 1.1, 15 rungs"),
]


def base(phase_i, ls, lk, ln, lr, floor, cap, ex):
    h = HOST % 1
    assert h.count("r2:120:2.5:") == 1 and h.count("@2:10:") == 1 and h.count(STORED) == 1
    if floor != "2.5":
        h = h.replace("r2:120:2.5:", "r2:120:%s:" % floor)
    if cap != 10:
        h = h.replace("@2:10:", "@2:%d:" % cap)
    h = h.replace(STORED, ";ls=%g;lk=%d;ln=%d;" % (ls, lk, ln))
    return h + p_set(ex) + ";mo=%d;mw=%d" % (MAIN[2][phase_i], MAIN[1]) + COST + ";rn=1" + (";lr=%g" % lr if lr else "")


def main(template, out_dir):
    head, row = open(template, encoding="utf-8").read().split("\n")[:2]
    cols, vals = head.split("\t"), row.split("\t")
    for i, ph in enumerate(PHASES):
        rows = [head]
        for cid, _, *k, _ in CELLS:
            b = base(i, *k)
            rows.append("\t".join(dict(zip(cols, vals), cell=str(cid), base=b, canon=b)[c] for c in cols))
        with open("%s/cells-p%d.tsv" % (out_dir, ph), "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(rows) + "\n")
    with open(out_dir + "/cells.md", "w", encoding="utf-8", newline="\n") as f:
        f.write("| cell | group | what |\n|---|---|---|\n" + "".join("| %d | %s | %s |\n" % (c[0], c[1], c[-1]) for c in CELLS))


if __name__ == "__main__":
    main(*sys.argv[1:3])
