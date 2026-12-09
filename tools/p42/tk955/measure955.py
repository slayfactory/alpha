#!/usr/bin/env python3
"""TK-955: bytes per coin-hour and read speed — raw CHFT (orderbook + trades + liquidations, as downloaded) → trimmed ints (packed,
no zstd) → zstd levels → parquet (zstd, DELTA_BINARY_PACKED) for the same columns.

  python3 measure955.py <tk955 out> <rawdir> [n files]
"""
import glob
import io
import os
import sys
import time

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pack955  # noqa: E402

DELTA = ("bt", "bp", "tt", "tid", "tp", "lt")


def main(out, raw, n=40):
    files = sorted(glob.glob(f"{out}/h/*/*.tk955"))[: int(n)]
    rawb, cnt = 0, 0
    agg = {}
    for f in files:
        meta, c = pack955.read(f)
        sym = f.split("/")[-2]
        hn = os.path.basename(f)[:-6]
        rb = sum(os.path.getsize(p) for p in glob.glob(f"{raw}/{sym}/{hn}-*.pq"))
        if not rb:
            continue
        cnt += 1
        rawb += rb
        unc = pack955.pack(c, (), meta, level=1, enc=pack955.ENC)
        import zstandard

        plain = len(zstandard.ZstdDecompressor().decompress(unc[10 + int.from_bytes(unc[6:10], "little"):]))
        agg.setdefault("trimmed ints, no compression", 0)
        agg["trimmed ints, no compression"] += plain
        for lv in (3, 9, 15, 19, 22):
            b = pack955.pack(c, (), meta, level=lv, enc=pack955.ENC)
            t0 = time.perf_counter()
            for _ in range(3):
                pack955.unpack(b)
            agg.setdefault(f"zstd {lv}", [0, 0.0])
            agg[f"zstd {lv}"][0] += len(b)
            agg[f"zstd {lv}"][1] += (time.perf_counter() - t0) / 3
        for name, keys in (("book", [k for k in c if k.startswith("b")]), ("trades", [k for k in c if k.startswith("t")]), ("liq", [k for k in c if k.startswith("l")])):
            if not keys:
                continue
            tb = pa.table({k: c[k] for k in keys})
            bio = io.BytesIO()
            pq.write_table(tb, bio, compression="zstd", compression_level=19, use_dictionary=False,
                           column_encoding={k: "DELTA_BINARY_PACKED" for k in keys if c[k].dtype != bool})
            t0 = time.perf_counter()
            for _ in range(3):
                pq.read_table(io.BytesIO(bio.getvalue()))
            agg.setdefault("parquet zstd 19 + delta", [0, 0.0])
            agg["parquet zstd 19 + delta"][0] += len(bio.getvalue())
            agg["parquet zstd 19 + delta"][1] += (time.perf_counter() - t0) / 3
    print(f"coin-hours {cnt}; raw CHFT {rawb / cnt / 1e6:.2f} MB per coin-hour")
    for k, v in agg.items():
        if isinstance(v, list):
            print(f"{k}: {v[0] / cnt / 1e6:.3f} MB per coin-hour (raw ÷ {rawb / v[0]:.1f}) · read {v[1] / cnt * 1000:.1f} ms per coin-hour")
        else:
            print(f"{k}: {v / cnt / 1e6:.3f} MB per coin-hour (raw ÷ {rawb / v:.1f})")


if __name__ == "__main__":
    main(*sys.argv[1:])
