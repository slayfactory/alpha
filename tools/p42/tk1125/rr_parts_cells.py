"""The cells of the second pass of TK-1125 risk-reward: every cell whose lot can leave in pieces (`t`, `m`, `h`, `s` with `rp=0.5`), rows copied from the registered cell files (same ids and names). Glue only."""

import sys
from pathlib import Path

def main(p: Path) -> None:
    names = [x.split("\t") for x in (p / "cells-rr.names").read_text().splitlines()]
    ids = None
    for g in (0, 250, 500, 750):
        head, *rows = (p / f"cells-rr-p{g}.tsv").read_text().splitlines(keepends=True)
        picked = []
        for row in rows:
            cell = row.split("\t", 1)[0]
            spec = row.split("\t")[2].split(";")
            if {"rx=t", "rx=m", "rx=h"} & set(spec) or ("rx=s" in spec and "rp=0.5" in spec):
                picked.append((cell, row))
        got = [c for c, _ in picked]
        assert ids in (None, got), f"p{g}: other cells than p0"
        ids = got
        (p / f"cells-parts-p{g}.tsv").write_text(head + "".join(r for _, r in picked), newline="")
    assert len(ids) == 165, len(ids)
    (p / "cells-parts.names").write_text("".join("\t".join(x) + "\n" for x in names if x[0] in ["cell", *ids]))
    print("cells", len(ids), ",".join(ids))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
