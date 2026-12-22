# Glue: TK-1125 the MACD exit on event bars - the cell files of the protocol `kb/task/TK-1125/macd-exit/event-bars-prereg.md` with the critic's six edits: 30 rows (2 entries x base, time 125 / 500 ms, 12 event clocks) x 4 grids.
# The base rows are copied as they stand. A control row is its base row with `mw` = 125 / 500 and `mo` scaled with it; an event row is its base row without `mo` / `mw` and with `ck` / `cs`.
# X3's order lives by the wave of `bl=w`: `wo` keeps that wave on the base's own 250-ms bars in every X3 row, so the entries are the base's. Usage on srv: python3 event_bars_cells.py /data/tk1125 /data/tk1125/event-bars
import sys

root, out = sys.argv[1], sys.argv[2]
ENTRIES = [("x3", "blow-map", "12", 100), ("lad", "ladder", "4350", 200)]
CONTROLS = [125, 500]
CLOCKS = [("t", k) for k in (4, 12, 36)] + [("d", k) for k in (4, 12, 36)] + [("f", k) for k in (4, 12, 36)] + [("p", x) for x in (0.05, 0.1, 0.2)]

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
        keys = base[ib].split(";")
        mo = int(next(k for k in keys if k.startswith("mo="))[3:])
        bare = [k for k in keys if not k.startswith(("mo=", "mw="))]
        wave = [f"wo={mo}"] if "bl=w" in keys else []
        r = list(base)
        r[inm] = f"{tag}-base"
        rows.append(r)
        made = [(f"w{w}", bare + [f"mo={mo * w // 250}", f"mw={w}"] + wave) for w in CONTROLS]
        made += [(f"{ck}{cs}", bare + [f"ck={ck}", f"cs={cs}"] + wave) for ck, cs in CLOCKS]
        for n, (name, kk) in enumerate(made, 1):
            r = list(base)
            r[ic], r[inm] = str(first + n), f"{tag}-{name}"
            r[ib] = r[ia] = ";".join(kk)
            rows.append(r)
    assert len(rows) == 30
    with open(f"{out}/cells-p{phase}.tsv", "w", newline="\n") as f:
        f.write("".join("\t".join(x) + "\n" for x in [head] + rows))
    print(f"cells-p{phase}.tsv", len(rows))
