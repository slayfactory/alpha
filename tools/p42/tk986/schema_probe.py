#!/usr/bin/env python3
"""TK-985 audit: print the schema, row count and first rows of vendor parquet files (zstd-wrapped or plain).

  python3 schema_probe.py <file> [<file> ...] [--rows N]
"""
import io
import sys

import pyarrow.parquet as pq
import zstandard


def read(path):
    b = open(path, "rb").read()
    if b[:4] != b"PAR1":
        b = zstandard.ZstdDecompressor().stream_reader(io.BytesIO(b)).read()
    return pq.read_table(io.BytesIO(b))


def main():
    a = sys.argv[1:]
    n = 3
    if "--rows" in a:
        i = a.index("--rows")
        n = int(a[i + 1])
        a = a[:i] + a[i + 2:]
    for p in a:
        t = read(p)
        print("==", p, "rows", t.num_rows)
        print(t.schema.to_string(show_schema_metadata=False))
        for r in t.slice(0, n).to_pylist():
            print(r)
        if t.num_rows > n:
            print("last:", t.slice(t.num_rows - 1, 1).to_pylist()[0])


if __name__ == "__main__":
    main()
