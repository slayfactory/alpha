"""TK-1125, H-466: the cells of the exit by the state of the position (kb/task/TK-1125/macd-exit/state-exit-prereg.md § 3), one file per phase.

    python state_exit_cells.py TEMPLATE.tsv OUT_DIR     # TEMPLATE = a cells.tsv whose first row is a H-J cell; writes OUT_DIR/cells-p{0,250,500,750}.tsv and OUT_DIR/cells.md
"""
import sys

from two_set_cells import COST, HOST, MAIN, PHASES, p_set, z_set

FIRST = MAIN[3]
FLOW = ";hs=1" + z_set((16, 64, 21)) + ";zq=f"
WEAK3 = ";hs=1" + z_set(FIRST) + ";zn=3"
WIDE = ";hs=1" + z_set((12, 104, 42))
HOLDS = (500, 1000, 2000, 4000, 6000, 8000)
# id, name, live book (re-armed on a new impulse), tail, what
CELLS = [
    (4200, "A1", 0, "", "P 6/52/21"),
    (4201, "A2", 0, FLOW, "plus -> flow 16/64/21 (main)"),
    (4202, "A3", 0, WEAK3, "plus -> three weaker bars"),
    (4203, "A4", 0, WIDE, "plus -> 12/104/42"),
] + [(4204 + i, "A%d" % (5 + i), 0, ";hs=1;hh=%d" % h, "plus -> fixed extra hold %d ms (control)" % h) for i, h in enumerate(HOLDS)] + [
    (4210, "A2z", 0, FLOW + ";hx=1", "A2, a handed position leaves at the first bar close in minus"),
    (4211, "A3z", 0, WEAK3 + ";hx=1", "A3, the same"),
    (4212, "gate", 0, ";hs=1;hh=0", "state with leave at once (must equal A1)"),
    (4220, "B1", 1, "", "P 6/52/21, live"),
    (4221, "B2", 1, FLOW, "plus -> flow, live"),
    (4222, "B3", 1, WEAK3, "plus -> three weaker bars, live"),
    (4223, "B4", 1, WIDE, "plus -> 12/104/42, live"),
    (4224, "B2z", 1, FLOW + ";hx=1", "B2, leaves at the first bar close in minus"),
    (4225, "B2L", 1, FLOW + ";hl=1", "B2, the state by each lot's own price (500 $ reading)"),
]


def base(phase_i, live, tail):
    """The stored line of cell 4000 / 4030 of this phase plus the exit keys."""
    _, bar, offs = MAIN[:3]
    return HOST % live + p_set(FIRST) + ";mo=%d;mw=%d" % (offs[phase_i], bar) + COST + (";rn=1" if live else "") + tail


def main(template, out_dir):
    head, row = open(template, encoding="utf-8").read().split("\n")[:2]
    cols, vals = head.split("\t"), row.split("\t")
    for i, ph in enumerate(PHASES):
        rows = [head]
        for cid, _, live, tail, _ in CELLS:
            b = base(i, live, tail)
            rows.append("\t".join(dict(zip(cols, vals), cell=str(cid), base=b, canon=b)[c] for c in cols))
        with open("%s/cells-p%d.tsv" % (out_dir, ph), "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(rows) + "\n")
    with open(out_dir + "/cells.md", "w", encoding="utf-8", newline="\n") as f:
        f.write("| cell | name | what |\n|---|---|---|\n" + "".join("| %d | %s | %s |\n" % (c, n, w) for c, n, _, _, w in CELLS))


if __name__ == "__main__":
    main(*sys.argv[1:3])
