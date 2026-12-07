#!/usr/bin/env python3
"""TK-952: probe CryptoHFTData schemas, sizes and the latest available hour (orderbook / trades)."""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "p42", "tk930"))
import chft  # noqa: E402

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
for s, d, h in [("BTCUSDT", "2026-12-06", 12), ("PIPPINUSDT", "2026-12-06", 12)]:
    for k in ("orderbook", "trades"):
        p = f"{out}/{s}-{d}-{h}-{k}.pq"
        st, n = chft.fetch(s, d, h, k, p)
        print(s, d, h, k, st, n)
        if st == "ok":
            t = chft.read(p)
            print("  rows", t.num_rows, "schema", [(f.name, str(f.type)) for f in t.schema])
            print("  head", t.slice(0, 3).to_pylist())
for h in range(0, 24):
    st, n = chft.fetch("ETHUSDT", "2026-12-07", h, "trades", f"{out}/eth-{h}.pq")
    print("2026-12-07", h, st, n)
    if st != "ok":
        break
