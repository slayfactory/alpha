#!/usr/bin/env python3
"""TK-1002: the 1-s tape (ev_tape format v2) of every trade that can be decided by the 60-s rule in the six rule cells (S1 / S2 / S3 x K0N / K5N), whole period to 10.12.2026.

  python3 -I tape.py <out dir>        (srv, unit tk1002-tape; /data/tk1002/code on the path)
A trade is extracted if the engine's rule exited it (kind `sb`) or it was open at the 61st second (life > 61 s). One record per id = coin-signal; the tape runs to the latest exit among the cells + 15 min.
Liquidation and BTC-liquidation arrays are NOT read (not used here): zero stubs. `meta.jsonl` = one line per id (b0, n, ...).
"""
from __future__ import annotations

import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, "/data/tk1002/code")
import rows as R  # noqa: E402

T = R.T


def _liq_stub(sym, b0, n, **kw):
    return np.zeros(n), np.zeros(n), np.zeros(n, dtype=bool), np.zeros(n, dtype=np.int64)


def _btcliq_stub(m0, n, **kw):
    return np.zeros(n), np.zeros(n, dtype=bool)


T.liq_arrays, T.btc_liq_minutes = _liq_stub, _btcliq_stub


def main(out: str) -> None:
    os.makedirs(out, exist_ok=True)
    rec, ends = {}, {}
    for cell in [c for v in R.SHAPES.values() for c in v]:
        for r in R.load(cell):
            if r["kind"] != "sb" and r["ext"] - r["ent"] <= 61_000:
                continue
            ends[r["id"]] = max(ends.get(r["id"], 0), r["ext"])
            if r["id"] not in rec or r["ext"] > rec[r["id"]]["ext"]:
                rec[r["id"]] = dict(r, line="both")
    recs = sorted(rec.values(), key=lambda r: (r["w"] in T.W2025, r["sym"], r["sig"]))
    stores = {"25": T.Store(T.ROOT25, T.ROOT26), "26": T.Store(T.ROOT26, T.ROOT25)}
    cache: dict = {}
    t0 = time.time()
    with open(f"{out}/meta.jsonl", "w", encoding="utf-8") as fh:
        for i, r in enumerate(recs):
            m = T.extract(r, stores["25" if r["w"] in T.W2025 else "26"], out, cache, ends)
            m.pop("orders", None)
            fh.write(json.dumps(m, ensure_ascii=False) + "\n")
            if i % 50 == 0:
                print(i, len(recs), r["id"], r["w"], "n", m["n"], "iso", m["iso"], "miss", m["miss_days"], flush=True)
    print("done", len(recs), "records", round(time.time() - t0, 1), "s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
