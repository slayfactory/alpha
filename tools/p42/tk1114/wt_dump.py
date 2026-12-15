#!/usr/bin/env python3
"""TK-1114 part S: comparisons of the box dumps of two xgrid runs (`dump/dump-<w>.bin`, 112-byte records: id u64, cells u64, 17 f32 month nets, 3 u32 counts, 3 f32 sums, u32 unresolved).

usage: wt_dump.py <mode> <dump dir A> <dump dir B> [W k]
  same    the sorted records of A and B are the same bytes (sha256 of the sorted records equal)
  weight  A has no weight axis, B has `wt = <w0> <w1> … <wk-1>` as the last port axis: B's id = A's id × W + position of the weight value (W values). For position `k`:
          every record of B at that position is A's record (same cells, the nets and sums as the same f32 bits) — `k` = 0 with `wt = one first`
  double  as `weight` for a position `k` whose weight is 2 (the control `two`): the f32 month nets and the f32 sums are exactly twice A's, the three counts, the unresolved lots and the cells equal
prints one line `<mode>: <records compared> records, <different> different`; exit 1 when any differs."""
import glob, hashlib, struct, sys

REC = 112


def read(d):
    recs = []
    for f in sorted(glob.glob(d.rstrip("/") + "/dump-*.bin")):
        b = open(f, "rb").read()
        assert len(b) % REC == 0, f
        recs += [b[i : i + REC] for i in range(0, len(b), REC)]
    return recs


def fields(r):
    id_, cells = struct.unpack_from("<QQ", r, 0)
    net = struct.unpack_from("<17f", r, 16)
    n = struct.unpack_from("<3I", r, 84)
    sm = struct.unpack_from("<3f", r, 96)
    unres = struct.unpack_from("<I", r, 108)[0]
    return id_, cells, net, n, sm, unres


def bits(x):
    return struct.pack("<f", x)


def main():
    mode, a, b = sys.argv[1:4]
    W = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    k = int(sys.argv[5]) if len(sys.argv) > 5 else 0
    ra, rb = read(a), read(b)
    if mode == "same":
        da = hashlib.sha256(b"".join(sorted(ra))).hexdigest()[:16]
        db = hashlib.sha256(b"".join(sorted(rb))).hexdigest()[:16]
        print(f"same: {len(ra)} vs {len(rb)} records, digest {da} vs {db}")
        sys.exit(0 if (da == db and len(ra) == len(rb)) else 1)
    ida = {fields(r)[0]: r for r in ra}
    cmp, bad = 0, 0
    for r in rb:
        idb, cb, nb, cnb, sb, ub = fields(r)
        if idb % W != k:
            continue
        ia = idb // W
        x = ida.get(ia)
        if x is None:
            bad += 1
            continue
        _, ca, na, cna, sa, ua = fields(x)
        cmp += 1
        f = (lambda v: 2.0 * v) if mode == "double" else (lambda v: v)
        ok = (
            ca == cb
            and cna == cnb
            and ua == ub
            and all(bits(f(p)) == bits(q) for p, q in zip(na, nb))
            and all(bits(f(p)) == bits(q) for p, q in zip(sa, sb))
        )
        if not ok:
            bad += 1
    # a box of B whose weight position was not listed: the records of position k of every box of A must all be present
    present = sum(1 for r in rb if fields(r)[0] % W == k)
    missing = len(ida) - present if len(ida) != present else 0
    print(f"{mode}: W={W} position {k}: {cmp} records compared, {bad} different, {missing} boxes of A without a box of B at the position")
    sys.exit(1 if (bad or missing or not cmp) else 0)


main()
