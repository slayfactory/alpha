# Glue: TK-1125 site, the two delays of each trade of «Мелкий шаг» for the page's filter «поздние» and its head line; nothing else of the index changes (checked).
#   late.py <trades/index.json> <blow-orders.tsv of the book's dump> [cell, 3404]
# lag_b = ms from the first print of the 5 % move to the 2 % bounce, lag_f = ms from the order (t_order_ms) to the fill. The page calls a trade late at lag_b > 10 and lag_f > 14.
import copy
import json
import sys

import pandas as pd

COLS = ["lag_b", "lag_f"]


def main(path, orders, cell="3404"):
    with open(path, encoding="utf-8") as fh:
        was = json.load(fh)
    j = copy.deepcopy(was)
    O = pd.read_csv(orders, sep="\t", float_precision="round_trip", dtype={"job": str, "dropped": str})
    O = O[(O["cell"] == int(cell)) & (O["phase"] == 0) & (O["gone"] == "filled")]
    of = {(r.coin, int(r.t_gone_ms), 1 if r.sd > 0 else 0): [int(r.t_bounce_ms - r.t_blow_ms), int(r.t_gone_ms - r.t_order_ms)] for r in O.itertuples()}
    at = {k: j["cols"].index(k) for k in ("sym", "entry_ms", "lg")}
    keep = [i for i, c in enumerate(j["cols"]) if c not in COLS]
    j["cols"] = [j["cols"][i] for i in keep] + COLS
    j["trades"] = [[t[i] for i in keep] + of[(t[at["sym"]], int(t[at["entry_ms"]]), t[at["lg"]])] for t in j["trades"]]   # a trade without its order stops here
    for key in was:
        if key not in ("cols", "trades"):
            assert j[key] == was[key], key
    old = [i for i, c in enumerate(was["cols"]) if c not in COLS]
    assert [c for c in j["cols"] if c not in COLS] == [was["cols"][i] for i in old]
    assert [t[: -len(COLS)] for t in j["trades"]] == [[t[i] for i in old] for t in was["trades"]], "a field of a trade moved"
    with open(path + ".new", "w", encoding="utf-8") as fh:
        json.dump(j, fh, ensure_ascii=False, separators=(",", ":"))
    import os

    os.replace(path + ".new", path)
    late = sum(t[-2] > 10 and t[-1] > 14 for t in j["trades"])
    print(f"late: {len(j['trades'])} trades, {late} late; every other field equal")


if __name__ == "__main__":
    main(*sys.argv[1:])
