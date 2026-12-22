# Glue: TK-1125 the MACD exit on event bars - the cell files of the protocol `kb/task/TK-1125/macd-exit/event-bars-prereg.md` (34 rows x 4 grids) and the 5-row dry file of grid 0.
# The base rows are copied as they stand; an event row is its base row without `mo` / `mw` and with `ck` / `cs`. Usage on srv: python3 event_bars_cells.py /data/tk1125 /data/tk1125/event-bars
import sys

root, out = sys.argv[1], sys.argv[2]
ENTRIES = [("x3", "blow-map", "12", 100), ("lad", "ladder", "4350", 200)]
CLOCKS = [("t", k) for k in (1, 5, 25, 125)] + [("d", k) for k in (1, 5, 25, 125)] + [("f", k) for k in (1, 5, 25, 125)] + [("p", x) for x in (0.02, 0.05, 0.1, 0.2)]
DRY = {"x3-base", "lad-base", "x3-d25", "lad-d25", "x3-d125"}

for phase in (0, 250, 500, 750):
    head, rows = None, []
    for tag, d, cell, first in ENTRIES:
        lines = open(f"{root}/{d}/cells-p{phase}.tsv").read().splitlines()
        h = lines[0].split("\t")
        assert head is None or head == h, "the two cell files have different columns"
        head = h
        ic, ib, ia, inm = (h.index(c) for c in ("cell", "base", "canon", "name"))
        found = [x for x in (ln.split("\t") for ln in lines[1:]) if x[ic] == cell]
        assert len(found) == 1, (d, cell, len(found))
        base = found[0]
        r = list(base)
        r[inm] = f"{tag}-base"
        rows.append(r)
        for n, (ck, cs) in enumerate(CLOCKS, 1):
            keys = [k for k in base[ib].split(";") if not k.startswith(("mo=", "mw="))] + [f"ck={ck}", f"cs={cs}"]
            r = list(base)
            r[ic], r[inm] = str(first + n), f"{tag}-{ck}{cs}"
            r[ib] = r[ia] = ";".join(keys)
            rows.append(r)
    assert len(rows) == 34
    files = [(f"cells-p{phase}.tsv", rows)]
    if phase == 0:
        files.append(("cells-dry.tsv", [r for r in rows if r[head.index("name")] in DRY]))
    for name, rr in files:
        with open(f"{out}/{name}", "w", newline="\n") as f:
            f.write("".join("\t".join(x) + "\n" for x in [head] + rr))
        print(name, len(rr))
