#!/usr/bin/env python3
"""TK-1115 part L: byte checks of the idea lane's imported columns (used by `prove.sh`; the reference side uses no numpy and none of `idea_lib.py`'s feature code).

  equal  <src super dir> <run super dir> <imported stem> <names>   the imported column's bytes against the engine producer's own column of the same name (native `xcols.bin`), row by row
  ref    <kind> <in dir> <run tables dir> <imported stem> <windows> a brute-force reference of the market-state example (`mkt`) or of the hour of the day (`hour`) from the exported signals of each window, against the imported column
  other  <run super dir A> <stem A> <run super dir B> <stem B> <names>  two imported parts against each other (the `.rs` snippet against the `.py` function)
  sweep  <lane xgrid dir> <native-columns xgrid dir> <nulls 0|1>   the two sweeps of the same entries and spec: every dump record (112 bytes a box) equal, `top.csv` equal (the rows tied with the last row's net may stand in
         either order: the engine's top-k heap breaks that tie by thread timing), and with nulls 1 also `null.txt`, `signal_null.txt` and the `null` / `signal_null` blocks of `run.json` (wall times and the run's own paths aside)
  wt     <xgrid dir> <spec.txt> <answer.json>   the stake-weight sweep of `examples/wt_checks.py`: every box of `w_ones` equals the `one` box, `w_half` is exactly half, `w_zero` is zero, `w_even` + `w_odd` = `one`
         (ids are `e * P + cell * W + k`, `k` the place on the `wt` axis); and the answer table reads the same numbers

Exit code 0 only when every compared row is byte-equal (a negative control must be run beside, and be found different)."""
import csv
import glob
import json
import os
import re
import struct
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


def dump_records(d):
    out = []
    for f in sorted(glob.glob(d + "/dump/dump-*.bin")):
        b = open(f, "rb").read()
        out += [b[i:i + 112] for i in range(0, len(b), 112)]
    return sorted(out)


def top_rows(d):
    lines = open(d + "/top.csv", encoding="utf-8").read().splitlines()
    return lines[0], lines[1:]


def top_equal(a, b):
    """top.csv of two sweeps: the header and the rows equal, but the rows tied with the LAST row's net (the cut of the top-k) are only compared as a count, since which of the tied variants is kept is the heap's."""
    ha, ra = top_rows(a)
    hb, rb = top_rows(b)
    if ha != hb or len(ra) != len(rb) or not ra:
        return False, "header or row count differ"
    last = ra[-1].split(",")[0]
    if rb[-1].split(",")[0] != last:
        return False, "the last rows' nets differ"
    ca, cb = [r for r in ra if r.split(",")[0] != last], [r for r in rb if r.split(",")[0] != last]
    tied = len(ra) - len(ca)
    if ca != cb or tied != len(rb) - len(cb):
        return False, "rows above the cut differ"
    return True, ("identical" if ra == rb else f"{tied} row(s) tied at net {last} on the cut of the top-k stand in another order or id")


def nowall(x):
    if isinstance(x, dict):
        return {k: nowall(v) for k, v in x.items() if not k.startswith("wall")}
    return [nowall(v) for v in x] if isinstance(x, list) else x


def norm(t):  # the run's own directory names are not part of a result
    return re.sub(r"/[^\s\"']*/(runs|native_sweep)[^\s\"']*", "/PATH", t)


def cmd_sweep(a, b, nulls):
    ra, rb = dump_records(a), dump_records(b)
    res = {"dump records": (ra == rb and len(ra) > 0)}
    ok, why = top_equal(a, b)
    res["top.csv"] = ok
    if nulls:
        for f in ("null.txt", "signal_null.txt"):
            pa, pb = os.path.join(a, f), os.path.join(b, f)
            res[f] = os.path.exists(pa) and os.path.exists(pb) and norm(open(pa, encoding="utf-8").read()) == norm(open(pb, encoding="utf-8").read())
        ja, jb = json.load(open(a + "/run.json")), json.load(open(b + "/run.json"))
        for k in ("null", "signal_null"):
            res["run.json " + k] = norm(json.dumps(nowall(ja[k]), sort_keys=True)) == norm(json.dumps(nowall(jb[k]), sort_keys=True))
        res["the nulls really ran"] = ja["null"].get("draws", 0) > 0 and "status" not in ja["null"] and ja["signal_null"].get("draws", 0) > 0 and str(ja["signal_null"].get("status", "")).startswith("done")
    print(f"sweep over the lane's columns vs the producer's own columns, nulls {'ON' if nulls else 'off'}: {len(ra)} dump records; " + ", ".join(f"{k} {'equal' if v else 'DIFFERENT'}" for k, v in res.items()) + f"; top.csv: {why}")
    return 0 if all(res.values()) else 1


def cmd_wt(xdir, spec_path, ans_path):
    spec = open(spec_path, encoding="utf-8").read()
    wts = next(ln.split("=", 1)[1].split() for ln in spec.splitlines() if re.match(r"^\s*wt\s*=", ln))
    W = len(wts)
    where = {n: i for i, n in enumerate(wts)}
    nets = {}
    for f in sorted(glob.glob(xdir + "/dump/dump-*.bin")):
        b = open(f, "rb").read()
        for i in range(0, len(b), 112):
            rid = int.from_bytes(b[i:i + 8], "little")
            nets[rid] = (b[i + 8:i + 112], struct.unpack("<17f", b[i + 16:i + 84]), struct.unpack("<3I", b[i + 84:i + 96]))
    ids = sorted(nets)
    base = [r for r in ids if r % W == 0]
    res = {}
    for name in ("w_ones", "w_half", "w_zero", "w_even", "w_odd"):
        k = where[name]
        missing = [r for r in base if r + k not in nets]
        res[f"{name}: a box at every `one` box"] = (not missing) and sum(1 for r in ids if r % W == k) == len(base)
    def pair(k, rid):
        return nets[rid][1], nets[rid + k][1]
    k1, kh, kz, ke, ko = (where[n] for n in ("w_ones", "w_half", "w_zero", "w_even", "w_odd"))
    res["w_ones: every box equals the `one` box (bytes, but the id)"] = all(nets[r][0] == nets[r + k1][0] for r in base if r + k1 in nets)
    half_dev = max((abs(0.5 * a - b) for r in base if r + kh in nets for a, b in zip(*pair(kh, r))), default=1e9)
    res[f"w_half: every net = half of the `one` net (largest deviation {half_dev:g})"] = half_dev == 0.0
    zero_max = max((abs(x) for r in base if r + kz in nets for x in nets[r + kz][1]), default=1e9)
    res[f"w_zero: every net = 0 (largest {zero_max:g})"] = zero_max == 0.0
    add_dev = max((abs(a - (b + c)) for r in base if r + ke in nets and r + ko in nets for a, b, c in zip(nets[r][1], nets[r + ke][1], nets[r + ko][1])), default=1e9)
    res[f"w_even + w_odd = `one` (largest deviation {add_dev:.2g} of percent of the deposit)"] = add_dev <= 1e-4
    ans = json.load(open(ans_path, encoding="utf-8"))
    best = {r["id"]: r["best_net"] for r in ans["rows"]}
    res["the answer table: w_half best row = half of `one`'s"] = abs(best["w_half"] - 0.5 * best["one"]) <= 1e-9 * max(1.0, abs(best["one"])) + 1e-6 and abs(best["w_ones"] - best["one"]) <= 1e-9 and best["w_zero"] == 0.0
    print(f"stake-weight proof: {len(base)} boxes of the `one` weight, {W} weights; " + "; ".join(f"{k} {'ok' if v else 'FAILED'}" for k, v in res.items()))
    return 0 if all(res.values()) and base else 1


def main(argv):
    cmd = argv[1]
    if cmd == "wt":
        return cmd_wt(argv[2], argv[3], argv[4])
    if cmd == "sweep":
        return cmd_sweep(argv[2], argv[3], argv[4] == "1")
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
