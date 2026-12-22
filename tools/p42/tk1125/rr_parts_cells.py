"""The cells of the second pass of TK-1125 risk-reward: the `h` / `rp` cells and MAIN 3, rows copied from the registered cell files (same ids and names). Glue only."""

import sys
from pathlib import Path

MAIN3 = "blow-t-s1-k2-q1"


def main(p: Path) -> None:
    names = [x.split("\t") for x in (p / "cells-rr.names").read_text().splitlines()]
    name_of = {x[0]: x[1] for x in names[1:]}
    ids = None
    for g in (0, 250, 500, 750):
        head, *rows = (p / f"cells-rr-p{g}.tsv").read_text().splitlines(keepends=True)
        picked = []
        for row in rows:
            cell = row.split("\t", 1)[0]
            spec = row.split("\t")[2].split(";")
            if "rx=h" in spec or any(k.startswith("rp=") for k in spec) or name_of[cell] == MAIN3:
                picked.append((cell, row))
        got = [c for c, _ in picked]
        assert ids in (None, got), f"p{g}: other cells than p0"
        ids = got
        (p / f"cells-parts-p{g}.tsv").write_text(head + "".join(r for _, r in picked), newline="")
    assert len(ids) == 55, len(ids)
    (p / "cells-parts.names").write_text("".join("\t".join(x) + "\n" for x in names if x[0] in ["cell", *ids]))
    print("cells", len(ids), ",".join(ids))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
