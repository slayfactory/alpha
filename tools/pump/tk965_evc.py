"""TK-965: hourly event-stream parquet → columnar zstd files for the Rust engine (`alpha pump`).
Format `<hour>.evc.zst` (zstd of): b"EVC1", u64 n, then 10 columns × n little-endian i64 in this order:
ts_ns, ex_ns, kind, side, px_e8, qty_e8, u, pu, aux_e8, aux2_e8.
Usage (srv): python3 tk965_evc.py <stream dir>   (writes next to each parquet; skips existing)"""
import os
import sys

import numpy as np
import pyarrow.parquet as pq
import zstandard

COLS = ["ts_ns", "ex_ns", "kind", "side", "px_e8", "qty_e8", "u", "pu", "aux_e8", "aux2_e8"]


def main(d):
    for f in sorted(os.listdir(d)):
        if not f.endswith(".parquet"):
            continue
        out = os.path.join(d, f[:-8] + ".evc.zst")
        if os.path.exists(out):
            continue
        t = pq.read_table(os.path.join(d, f))
        n = t.num_rows
        parts = [b"EVC1", np.uint64(n).tobytes()]
        for c in COLS:
            parts.append(t.column(c).to_numpy().astype("<i8").tobytes())
        with open(out + ".tmp", "wb") as fh:
            fh.write(zstandard.ZstdCompressor(level=3, threads=2).compress(b"".join(parts)))
        os.replace(out + ".tmp", out)
        print(f, n, flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
