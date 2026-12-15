"""TK-1107: per-trade depth at entry (bid $ and ask $ within 1 % of the mid) from the stored TK-984 captured books, cached to a csv.

Same function as TK-984 `depth984.entry_depths` (the fresh causal book at the engine's entry ms); the bid side is checked against cap984 `dep1_usd` (|diff| <= 1 $).
  depth_lib.py <trades-p1.jsonl> <bookdir> <out.csv>
"""
import json
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk984"))
import cap984 as C  # noqa: E402
import sim984 as S  # noqa: E402


def side_depth(bids, asks):
    if not bids or not asks:
        return float("nan"), float("nan")
    mid = (bids[0][0] + asks[0][0]) / 2
    b = sum(p / S.PX * q / S.QX for p, q in bids if p >= mid * 0.99)
    a = sum(p / S.PX * q / S.QX for p, q in asks if p <= mid * 1.01)
    return b, a


def main(trades, bookdir, out):
    ent = {}
    for ln in open(trades, encoding="utf-8"):
        t = json.loads(ln)
        ent[(t["sym"], t["sig"])] = t["ent"]
    rows = []
    for (sym, sig), e in sorted(ent.items()):
        p = f"{bookdir}/b/{sym}-{sig}.npz"
        if not os.path.exists(p):
            continue
        z = np.load(p)
        tape = list(zip(z["tt"].tolist(), z["tp"].tolist(), z["tq"].tolist(), z["tbm"].tolist())) if "tt" in z else []
        try:
            b, a = side_depth(*C.book_fn(z, tape)(e))
        except KeyError:
            b, a = float("nan"), float("nan")
        rows.append((sym, sig, b, a))
    pd.DataFrame(rows, columns=["sym", "sig", "bid_usd", "ask_usd"]).to_csv(out, index=False)
    print(len(rows), "trades with a stored book ->", out)


if __name__ == "__main__":
    main(*sys.argv[1:4])
