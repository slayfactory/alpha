#!/usr/bin/env python3
"""H-362 scout (Fable 09.12): COUNT-ONLY — liquidation bursts in the CHFT hour files kept by TK-931 (`/data/tk931/liq/all`, all coins,
2 033 hours chosen around P-42 trades → an active-hours sample, not the calendar). No price outcome is read.

  systemd-run --unit=tk-fab-h362-liq --collect -p Nice=15 -p CPUQuota=100% -p MemoryMax=2G \
      /data/tk592/venv/bin/python /data/tk-fab-h362/liq_count.py /data/tk931/liq/all /data/tk-fab-h362/liq.json

Burst = one coin, one side, one calendar minute with a summed liquidation notional ≥ 100 k$ / 500 k$ / 2 M$.
The Binance stream carries at most one liquidation per coin per second, so the sums are a floor.
"""
import collections
import glob
import json
import os
import sys

import pyarrow.parquet as pq


def main(src, out):
    acc = collections.defaultdict(collections.Counter)
    coins = collections.defaultdict(set)
    for f in sorted(glob.glob(f"{src}/*.parquet")):
        m = os.path.basename(f)[:7]
        acc["hours"][m] += 1
        t = pq.read_table(f, columns=["sym", "side", "trade_time", "notional"]).to_pandas()
        if not len(t):
            continue
        acc["liq_usd"][m] += int(t["notional"].sum())
        g = t.groupby(["sym", "side", t["trade_time"] // 60_000])["notional"].sum()
        for x in (100_000, 500_000, 2_000_000):
            s = g[g >= x]
            acc[f"burst_ge_{x}"][m] += len(s)
            acc[f"burst_ge_{x}_btc"][m] += int((s.index.get_level_values(0) == "BTCUSDT").sum())
            acc[f"burst_ge_{x}_sell"][m] += int((s.index.get_level_values(1) == "SELL").sum())
            coins[f"{x}|{m}"].update(s.index.get_level_values(0))
    res = {k: dict(sorted(v.items())) for k, v in acc.items()}
    res["coins"] = {k: len(v) for k, v in sorted(coins.items())}
    json.dump(res, open(out, "w"), indent=0, sort_keys=True)
    print("DONE", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
