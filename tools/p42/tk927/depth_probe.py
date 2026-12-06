#!/usr/bin/env python3
"""TK-927: size of a Binance USD-M depth stream (what a forward ≤ 1 % L2 record would cost). Passive, one connection, no orders.

  python3 depth_probe.py <pool.json of the collector> <n symbols> <seconds> <stream suffix, e.g. depth@500ms | depth20@500ms>

Prints messages / s, bytes / s (raw JSON) for the n symbols taken evenly from the pool, and the share of price levels within 1 % of the mid
in the depth20 snapshots (does 20 levels reach 1 %?).
"""
import asyncio
import json
import sys
import time

import websockets


async def main(pool_path, n, secs, suffix):
    pool = json.load(open(pool_path))
    syms = pool.get("pool_now") or pool["pool"]
    step = max(1, len(syms) // n)
    pick = [s.lower() for s in syms[::step][:n]]
    url = "wss://fstream.binance.com/public/stream" if "depth" in suffix else "wss://fstream.binance.com/market/stream"
    msgs = nbytes = 0
    reach = []
    async with websockets.connect(url, max_size=None) as ws:
        await ws.send(json.dumps({"method": "SUBSCRIBE", "params": [f"{s}@{suffix}" for s in pick], "id": 1}))
        t0 = time.time()
        while time.time() - t0 < secs:
            try:
                m = await asyncio.wait_for(ws.recv(), timeout=5)
            except asyncio.TimeoutError:
                continue
            d = json.loads(m).get("data")
            if not d:
                continue
            msgs += 1
            nbytes += len(m)
            if suffix.startswith("depth20") and d.get("b") and d.get("a"):
                bb, ba = float(d["b"][0][0]), float(d["a"][0][0])
                mid = (bb + ba) / 2
                reach.append(min((mid - float(d["b"][-1][0])) / mid, (float(d["a"][-1][0]) - mid) / mid) * 100)
    dt_ = time.time() - t0
    print(f"{suffix}: {len(pick)} symbols, {msgs / dt_:.1f} msg/s, {nbytes / dt_ / 1e3:.1f} kB/s raw, per symbol per day ≈ {nbytes / dt_ / len(pick) * 86400 / 1e6:.0f} MB raw")
    if reach:
        reach.sort()
        print(f"depth20 reach (min of both sides, % of mid): p10 {reach[len(reach) // 10]:.2f} · p50 {reach[len(reach) // 2]:.2f} · p90 {reach[len(reach) * 9 // 10]:.2f}; "
              f"share of snapshots reaching 1 %: {sum(r >= 1 for r in reach) / len(reach):.0%}")


if __name__ == "__main__":
    asyncio.run(main(sys.argv[1], int(sys.argv[2]), float(sys.argv[3]), sys.argv[4]))
