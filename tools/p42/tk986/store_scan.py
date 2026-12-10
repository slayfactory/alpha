#!/usr/bin/env python3
"""TK-986: header-only scan of our tick stores (format v2, src/breakout/store.rs): per (coin, day) rows, flags, usable.

  python3 store_scan.py <out csv> <root> [<root> ...]          (srv; reads the first 96 bytes of every .tk; no tape content; days >= 2026-11-14 skipped = isolation)

Columns: root_idx, sym, date, rows, flags, qty_dec, size, usable  (usable = magic TK42, version 2, flags == 0, qty_dec <= 18, rows > 0 — the exact test of read_day_file before the decode).
"""
import csv
import os
import struct
import sys

HEAD_LEN = 96
LAST = "2026-11-14"


def main():
    out, roots = sys.argv[1], sys.argv[2:]
    w = csv.writer(open(out, "w", newline=""))
    w.writerow(["root_idx", "sym", "date", "rows", "flags", "qty_dec", "size", "usable"])
    for ri, root in enumerate(roots):
        for sym in sorted(os.listdir(root)):
            d = f"{root}/{sym}"
            if not os.path.isdir(d):
                continue
            for fn in sorted(os.listdir(d)):
                if not fn.endswith(".tk"):
                    continue
                date = fn[len(sym) + 1:-3]
                if date >= LAST:
                    continue
                p = f"{d}/{fn}"
                try:
                    sz = os.path.getsize(p)
                    with open(p, "rb") as f:
                        head = f.read(HEAD_LEN)
                    if len(head) < HEAD_LEN or head[:4] != b"TK42":
                        w.writerow([ri, sym, date, -1, -1, -1, sz, 0]); continue
                    ver, _s, _m, _n, n = struct.unpack_from("<IQqII", head, 4)
                    _ra, _ca, flags, qd = struct.unpack_from("<IIII", head, 64)
                    w.writerow([ri, sym, date, n, flags, qd, sz, int(ver == 2 and flags == 0 and qd <= 18 and n > 0)])
                except OSError:
                    w.writerow([ri, sym, date, -2, -2, -2, -1, 0])
    print("DONE")


if __name__ == "__main__":
    main()
