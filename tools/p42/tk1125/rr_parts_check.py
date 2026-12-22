"""`fills-parts.tsv` against `fills.tsv` of one output directory: every part row has its `size_usd`, the parts of a lot make up its size and $ and their blended price is its `p_out`, and no row of a blended fee is left without parts. Glue only."""

import collections
import sys
from pathlib import Path

MAKER, TAKER = 1.4, 3.5


def rows(path: Path):
    with path.open() as f:
        head = f.readline().rstrip("\n").split("\t")
        for line in f:
            yield dict(zip(head, line.rstrip("\n").split("\t")))


def main(d: Path) -> None:
    key = lambda r: (r["cell"], r["phase"], r["job"], r["coin"], r["pos"], r["lot"])
    parts = collections.defaultdict(list)
    for r in rows(d / "fills-parts.tsv"):
        parts[key(r)].append(r)
    lots = list(rows(d / "fills.tsv"))
    risk = {r["cell"] for r in lots if 34 <= int(r["how"]) <= 39}
    unsized = sum(not x.get("size_usd") or not float(x["size_usd"]) > 0 for v in parts.values() for x in v)
    bad, blended = unsized, 0
    seen = 0
    for r in lots:
        net, usd = float(r["net_bps"]), float(r["net_usd"])
        own = parts.get(key(r))
        fee = int(r["sd"].split(".")[0]) * (float(r["p_out"]) - float(r["p_in"])) / float(r["p_in"]) * 1e4 - net
        mixed = r["cell"] in risk and 2 * MAKER + 1e-3 < fee < MAKER + TAKER - 1e-3
        blended += mixed
        if own is None:
            bad += mixed
            continue
        seen += 1
        if any(not x.get("size_usd") for x in own):
            continue
        size = sum(float(x["size_usd"]) for x in own)
        total = sum(float(x["net_usd"]) for x in own)
        lot_size = usd / net * 1e4 if abs(net) > 1e-6 else 500.0
        price = sum(float(x["size_usd"]) * float(x["p_out"]) for x in own) / size
        off = abs(price - float(r["p_out"])) > 1e-9 * abs(float(r["p_out"]))
        bad += len(own) < 2 or abs(size - lot_size) >= 0.01 or abs(total - usd) >= 0.01 or off
    bad += len(parts) - seen
    print(f"parts check {d}: lots={len(lots)} with_parts={seen} blended_fee={blended} unsized_rows={unsized} bad={bad}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
