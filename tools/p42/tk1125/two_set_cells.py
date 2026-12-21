"""TK-1125, H-465: the cells of the two-setting MACD run (kb/task/TK-1125/macd-exit/two-set-prereg.md § 3 + amendment 1), one file per phase (the bar offset `mo` follows the phase).

    python two_set_cells.py TEMPLATE.tsv OUT_DIR     # TEMPLATE = a cells.tsv whose first row is a H-J cell; writes OUT_DIR/cells-p{0,250,500,750}.tsv and OUT_DIR/cells.md
"""
import sys

HOST = ("r2:120:2.5:a0.275@2:10:1:%d:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;ihs=0.1;sg=10;mx=1;")
COST = ";ml=100;mt=2;fc=100"
PHASES = (0, 250, 500, 750)
# block: id base, bar ms, offset by phase, first set, second sets, timers in bars
MAIN = (4000, 250, (125, 187, 0, 62), (6, 52, 21), ((9, 78, 32), (12, 104, 42), (15, 130, 53)), (21, 26, 32, 40, 48))
SECOND = (4100, 100, (50, 75, 0, 25), (2, 39, 15), ((3, 58, 22), (4, 78, 30), (5, 98, 38)), (13, 16, 20, 25, 30))


def p_set(s, rule="P"):
    return "mr=%s;mi=0;mf=%d;ms=%d;mg=%d" % ((rule,) + s)


def z_set(s):
    return ";zf=%d;zs=%d;zg=%d" % s


def cells(phase_i):
    """[(id, group, base string, what)] of one phase."""
    out = []
    for block, (i0, bar, offs, f, sets, timers) in (("main", MAIN), ("second", SECOND)):
        tail = ";mo=%d;mw=%d" % (offs[phase_i], bar) + COST

        def add(k, group, re, body, what, extra="", i0=i0, tail=tail, block=block):
            out.append((i0 + k, "%s:%s" % (block, group), HOST % re + body + tail + extra, what))

        add(0, "A", 0, p_set(f), "plain P")
        for j, s in enumerate(sets, 1):
            add(j, "A", 0, p_set(f), "Z, second set %d/%d/%d" % s, z_set(s))
            add(3 + j, "A", 0, p_set(s), "set alone %d/%d/%d" % s)
            add(20 + j, "C", 0, p_set(f), "Z to the zero line, second set %d/%d/%d" % s, z_set(s) + ";zx=1")
            add(30 + j, "B", 1, p_set(f), "live Z, second set %d/%d/%d" % s, z_set(s) + ";rn=1")
        for j, n in enumerate(timers):
            add(10 + j, "A", 0, "mk=t;mn=%d" % n, "timer %d bars" % n)
        add(30, "B", 1, p_set(f), "live plain P, new impulse", ";rn=1")
        if block == "main":
            add(15, "A", 0, "mk=t;mn=56", "timer 56 bars")
            add(20, "C", 0, p_set(f), "Z to the zero line, second set = first", z_set(f) + ";zx=1")
            for j, d in enumerate((1000, 2000, 4000), 1):
                add(40 + j, "A", 0, p_set(f), "plain P, signal order +%d ms" % d, ";md=%d" % d)
            add(50, "T", 0, p_set(f, "T"), "T, one fill")
            add(51, "T", 1, p_set(f, "T"), "T live, new impulse", ";rn=1")
            add(52, "A", 0, p_set((2, 39, 15)), "2/39/15 before the middle, 6/52/21 after", z_set(f))
            add(34, "B", 1, p_set(f), "live plain P, free re-entry")
            if phase_i == 0:
                add(60, "gate", 0, p_set(f), "Z with second set = first (must equal plain P)", z_set(f))
    return sorted(out)


def main(template, out_dir):
    head, row = open(template, encoding="utf-8").read().split("\n")[:2]
    cols, vals = head.split("\t"), row.split("\t")
    for i, ph in enumerate(PHASES):
        rows = [head]
        for cid, group, base, _ in cells(i):
            v = dict(zip(cols, vals))
            v.update(cell=str(cid), base=base, canon=base)
            rows.append("\t".join(v[c] for c in cols))
        with open("%s/cells-p%d.tsv" % (out_dir, ph), "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(rows) + "\n")
    with open(out_dir + "/cells.md", "w", encoding="utf-8", newline="\n") as f:
        f.write("| cell | block | what |\n|---|---|---|\n" + "".join("| %d | %s | %s |\n" % (c, g, w) for c, g, _, w in cells(0)))


if __name__ == "__main__":
    main(*sys.argv[1:3])
