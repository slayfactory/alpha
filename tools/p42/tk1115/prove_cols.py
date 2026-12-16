#!/usr/bin/env python3
"""TK-1115 part L: byte checks of the idea lane's imported columns (used by `prove.sh`; the reference side uses no numpy and none of `idea_lib.py`'s feature code).

  equal  <src super dir> <run super dir> <imported stem> <names>   the imported column's bytes against the engine producer's own column of the same name (native `xcols.bin`), row by row
  ref    <kind> <in dir> <run tables dir> <imported stem> <windows> a brute-force reference of the market-state example (`mkt`) or of the hour of the day (`hour`) from the exported signals of each window, against the imported column
  other  <run super dir A> <stem A> <run super dir B> <stem B> <names>  two imported parts against each other (the `.rs` snippet against the `.py` function)

Exit code 0 only when every compared row is byte-equal (a negative control must be run beside, and be found different)."""
import csv
import json
import os
import sys

UNK = -(2 ** 31)


def read_part(d, stem):
    meta = json.load(open(os.path.join(d, stem + ".json"), encoding="utf-8"))
    return meta, open(os.path.join(d, stem + ".bin"), "rb").read()


def column(meta, b, name):
    """The raw bytes of column `name` per row: list of bytes objects (4 for i32, 8 for i64)."""
    off = 0
    for c in meta["cols"]:
        w = 4 if c["kind"] == "i32" else 8
        if c["name"] == name:
            rb = meta["row_bytes"]
            return [b[r * rb + off:r * rb + off + w] for r in range(meta["rows"])], c
        off += w
    raise SystemExit(f"no column {name} in {meta.get('window')}")


def ints(col):
    return [int.from_bytes(x, "little", signed=True) for x in col]


def cmd_equal(src, run, stem, names):
    rc, tot_eq, tot_ne = 0, 0, 0
    for n in names.split(","):
        ma, ba = read_part(src, "xcols")
        mb, bb = read_part(run, stem)
        ca, sa = column(ma, ba, n)
        cb, sb = column(mb, bb, n)
        eq = sum(1 for x, y in zip(ca, cb) if x == y)
        ne = len(ca) - eq
        same_scale = sa["scale"] == sb["scale"]
        print(f"  {ma['window']:<4}{n:<18}rows {len(ca):>5} byte-equal {eq:>5} different {ne:>4} scale {sa['scale']} vs {sb['scale']}")
        tot_eq += eq
        tot_ne += ne + (0 if same_scale else len(ca))
        if len(ca) != len(cb):
            tot_ne += abs(len(ca) - len(cb))
    return tot_eq, tot_ne


def read_in(path):
    with open(path, newline="", encoding="utf-8") as f:
        rd = csv.reader(f)
        head = next(rd)
        return head, [r for r in rd if r]


def ref_mkt(rows, head):
    """Brute force: for a row, the distinct coins and the summed flow of the rows strictly earlier within 60 minutes; unknown when the look-back starts before the window's first signal."""
    fi = head.index("pre_flow15_kusd")
    uniq = {}
    for r in rows:
        k = (r[0], int(r[1]))
        if k not in uniq:
            uniq[k] = float(r[fi]) if r[fi].strip() else 0.0
    items = sorted(uniq.items(), key=lambda kv: (kv[0][1], kv[0][0]))
    first = items[0][0][1]
    L = 60 * 60 * 1000
    out = {}
    for (s, t), _ in items:
        if t - L < first:
            out[(s, t)] = (UNK, UNK)
            continue
        prev = [(s2, f2) for (s2, t2), f2 in items if t - L <= t2 < t]
        out[(s, t)] = (len({s2 for s2, _ in prev}), int(round(sum(f for _, f in prev))))
    return out


def main(argv):
    cmd = argv[1]
    if cmd == "equal":
        eq, ne = cmd_equal(argv[2], argv[3], argv[4], argv[5])
        print(f"total byte-equal {eq}, different {ne}")
        return 0 if ne == 0 and eq > 0 else 1
    if cmd == "other":
        tot_eq = tot_ne = 0
        for n in argv[6].split(","):
            ma, ba = read_part(argv[2], argv[3])
            mb, bb = read_part(argv[4], argv[5])
            ca, sa = column(ma, ba, n)
            cb, sb = column(mb, bb, n)
            va = [None if v == UNK else v / sa["scale"] for v in ints(ca)]
            vb = [None if v == UNK else v / sb["scale"] for v in ints(cb)]
            eq = sum(1 for x, y in zip(va, vb) if x == y)
            print(f"  {ma['window']:<4}{n:<18}rows {len(va):>5} equal as numbers {eq:>5} different {len(va) - eq:>4} (scales {sa['scale']} / {sb['scale']})")
            tot_eq += eq
            tot_ne += len(va) - eq
        return 0 if tot_ne == 0 and tot_eq > 0 else 1
    if cmd == "ref":
        kind, indir, tables, stem, wins = argv[2], argv[3], argv[4], argv[5], argv[6].split(",")
        tot_eq = tot_ne = 0
        for w in wins:
            head, rows = read_in(os.path.join(indir, f"ftab-{w}.csv"))
            d = os.path.join(tables, w, "batch", "super")
            meta, b = read_part(d, stem)
            if kind == "mkt":
                ref = ref_mkt(rows, head)
                exp = {"mkt_breadth60": [ref[(r[0], int(r[1]))][0] for r in rows], "mkt_flow60": [ref[(r[0], int(r[1]))][1] for r in rows]}
            else:  # hour: needs t0
                t0 = int(json.load(open(os.path.join(d, "xtable.json"), encoding="utf-8"))["t0_epoch_ms"])
                exp = {"hour_utc": [((t0 + int(r[1])) // 3_600_000) % 24 for r in rows]}
            for n, e in exp.items():
                col, c = column(meta, b, n)
                got = ints(col)
                if c["scale"] != 1:
                    got = [g if g == UNK else g // c["scale"] if g % c["scale"] == 0 else g / c["scale"] for g in got]
                eq = sum(1 for x, y in zip(got, e) if x == y)
                unk = sum(1 for x in e if x == UNK)
                print(f"  {w:<4}{n:<18}rows {len(e):>5} equal to the brute-force reference {eq:>5} different {len(e) - eq:>4} (unknown by convention {unk})")
                tot_eq += eq
                tot_ne += len(e) - eq
        print(f"total equal {tot_eq}, different {tot_ne}")
        return 0 if tot_ne == 0 and tot_eq > 0 else 1
    raise SystemExit(f"unknown command {cmd}")


if __name__ == "__main__":
    sys.exit(main(sys.argv))
