# Glue: six cells of PS-1487 from the stored row 56 of blow-map (bounce 1, 2, 3 % x first, whole; flight 4 ms, exit 4 ms, bx=2).
B = "/data/tk1125/blow-map"
OUT = "/data/tk1125/border"
CELLS = [(901, 1, ""), (902, 1, "br=w;"), (903, 2, ""), (904, 2, "br=w;"), (905, 3, ""), (906, 3, "br=w;")]


def label(bb, w):
    return f"S-b{bb}-bx2-{'whole' if w else 'first'}"


for p in (0, 250, 500, 750):
    with open(f"{B}/cells-p{p}.tsv") as f:
        head = f.readline()
        rows = [x.rstrip("\n").split("\t") for x in f]
    r = next(x for x in rows if x[0] == "56")
    assert r[6] == "q-be2.5-w1000-bb2", r[6]
    s = r[2]
    for old in (";be=2.5;", ";bb=2;", ";bf=50;", ";ml=100;", ";ba=1;"):
        assert s.count(old) == 1, old
    out = [head]
    for i, bb, w in CELLS:
        c = s.replace(";bf=50;", ";bf=4;").replace(";ml=100;", ";ml=4;")
        c = c.replace(";bb=2;", f";bb={bb};").replace(";ba=1;", f";ba=1;bx=2;{w}")
        out.append("\t".join([str(i), "border", c, c] + r[4:6] + [label(bb, w)] + r[7:]) + "\n")
    with open(f"{OUT}/cells-p{p}.tsv", "w") as f:
        f.writelines(out)

# the M cells of the neighbour's run are the base of the bounce 2 cells
M = {903: 401, 904: 402}
with open(f"{OUT}/names.tsv", "w") as f:
    f.write("cell\tname\tlabel\tbase\n")
    for i, bb, w in CELLS:
        name = "q-be2.5-w1000-bb2" if bb == 2 else "q-be2.5-w1000"
        f.write(f"{i}\t{name}\t{label(bb, w)}\t{M.get(i, 0)}\n")
    f.write("401\tq-be5-w1000-bb2\tM4-4-bx2-first\t0\n402\tq-be5-w1000-bb2\tM4-4-bx2-whole\t0\n")
