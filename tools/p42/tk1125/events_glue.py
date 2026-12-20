#!/usr/bin/env python3
"""TK-1125 month C events: glue between `alpha-wickfit events` (TSV files, src/wickfit/events/) and the npz layout of the Python stages (`setups.py` events.npz / candidates.npz, `coin_fit.py bursts` attrs.npz).
No computation of its own except the equality comparison (a gate, not a result).

  stored2tsv <events.npz> <outdir>               the stored events as `events.tsv` + `syms.txt` (the input of `alpha-wickfit events --stage bursts` from the stored file)
  compare cand|events|attrs <rust dir> <stored.npz> [--through YYYY-MM-DD] [--allow-extra]
        the equality gate. Rule: rows are keyed by (symbol, side, minute) for candidates / events and (symbol, side, t_first) for attrs; the symbol name, not the coin index (the coin list of a longer window may
        differ); every column except `coin` is compared as float64 BIT PATTERNS (NaN = NaN, -0.0 != 0.0, no tolerance). `--through D` keeps only the Rust rows of days <= D (a longer run against a stored shorter one);
        `--allow-extra` lets the Rust side hold keys the stored file lacks (reported, not a diff). Exit 0 = 0 diffs.
  tonpz events|attrs|cand <rust dir> <out.npz>   the Rust TSV in the npz layout of the Python stage (M, cols, syms[, unreadable])
"""
import os
import sys

import numpy as np

D = 1440


def read_tsv(path):
    with open(path, encoding="utf-8") as f:
        head = f.readline().rstrip("\n").split("\t")
        rows = [[float(c) for c in line.rstrip("\n").split("\t")] for line in f if line.strip()]
    return head, np.array(rows, dtype=np.float64).reshape(len(rows), len(head))


def read_lines(path):
    with open(path, encoding="utf-8") as f:
        return [x for x in f.read().split("\n") if x]


def bits(a):
    a = np.asarray(a, dtype=np.float64)
    return np.where(np.isnan(a), np.nan, a).view(np.uint64)


def stored2tsv(npz, outd):
    z = np.load(npz, allow_pickle=True)
    os.makedirs(outd, exist_ok=True)
    cols = [str(c) for c in z["cols"]]
    with open(f"{outd}/events.tsv", "w", encoding="utf-8", newline="\n") as f:
        f.write("\t".join(cols) + "\n")
        for r in z["M"]:
            f.write("\t".join(repr(float(x)) for x in r) + "\n")
    with open(f"{outd}/syms.txt", "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(str(s) for s in z["syms"]) + "\n")
    print(f"stored2tsv: {len(z['M'])} rows, {len(cols)} columns, {len(z['syms'])} symbols -> {outd}")


def keyed(names, side, key, syms_of_coin):
    return {(syms_of_coin[int(c)], int(s), int(k)): i for i, (c, s, k) in enumerate(zip(names, side, key))}


def load_rust(kind, rdir):
    if kind == "cand":
        head, M = read_tsv(f"{rdir}/candidates.tsv")
        return head, M, read_lines(f"{rdir}/syms.txt"), "i"
    if kind == "events":
        head, M = read_tsv(f"{rdir}/events.tsv")
        return head, M, read_lines(f"{rdir}/syms.txt"), "minute"
    head, M = read_tsv(f"{rdir}/attrs.tsv")
    return head, M, read_lines(f"{rdir}/attrs-syms.txt"), "t_first"


def load_stored(kind, path):
    z = np.load(path, allow_pickle=True)
    if kind == "cand":
        head = [k for k in z.files if k != "syms"]
        order = ["coin", "side", "i", "depth", "z", "share", "wb", "natr", "q", "q60", "ret", "pc", "px", "lo", "hi", "op", "rank"]
        assert set(head) == set(order), (head, order)
        M = np.column_stack([z[k].astype(np.float64) for k in order])
        return order, M, [str(s) for s in z["syms"]], "i"
    head = [str(c) for c in z["cols"]]
    return head, z["M"].astype(np.float64), [str(s) for s in z["syms"]], ("minute" if kind == "events" else "t_first")


def compare(kind, rdir, stored, through=None, allow_extra=False):
    rh, RM, rs, kcol = load_rust(kind, rdir)
    sh, SM, ss, _ = load_stored(kind, stored)
    ok = True
    if rh != sh:
        print(f"HEADER DIFFERS: rust {rh} / stored {sh}")
        return False
    ci, si, ki = rh.index("coin"), rh.index("side"), rh.index(kcol)
    if through:
        import datetime as dt
        d = (dt.date.fromisoformat(through) - dt.date(1970, 1, 1)).days
        lim = (d + 1) * D if kcol in ("minute", "i") else (d + 1) * 86_400_000
        keep = RM[:, ki] < lim
        print(f"--through {through}: Rust rows kept {int(keep.sum())} of {len(RM)}")
        RM = RM[keep]
    rk = keyed(RM[:, ci], RM[:, si], RM[:, ki], rs)
    sk = keyed(SM[:, ci], SM[:, si], SM[:, ki], ss)
    print(f"{kind}: rust rows {len(RM)} (keys {len(rk)}), stored rows {len(SM)} (keys {len(sk)})")
    if len(rk) != len(RM) or len(sk) != len(SM):
        print("DUPLICATE KEYS")
        ok = False
    only_s = [k for k in sk if k not in rk]
    only_r = [k for k in rk if k not in sk]
    if only_s:
        print(f"keys only in STORED: {len(only_s)}, e.g. {only_s[:3]}")
        ok = False
    if only_r:
        print(f"keys only in RUST: {len(only_r)}, e.g. {only_r[:3]}" + (" (allowed)" if allow_extra else ""))
        ok = ok and allow_extra
    common = [k for k in sk if k in rk]
    ri = np.array([rk[k] for k in common], dtype=np.int64)
    si_ = np.array([sk[k] for k in common], dtype=np.int64)
    nd_total = 0
    for j, name in enumerate(rh):
        if name == "coin":
            continue
        a, b = bits(RM[ri, j]), bits(SM[si_, j])
        bad = np.nonzero(a != b)[0]
        if len(bad):
            nd_total += len(bad)
            k = bad[0]
            print(f"  column {name}: {len(bad)} rows differ; first {common[k]} rust {RM[ri[k], j]!r} stored {SM[si_[k], j]!r}")
    print(f"{kind}: compared {len(common)} rows x {len(rh) - 1} columns; differing cells {nd_total}")
    ok = ok and nd_total == 0
    print("EQUAL: 0 diffs" if ok else "NOT EQUAL")
    return ok


def tonpz(kind, rdir, out):
    if kind == "events":
        head, M, syms, _ = load_rust("events", rdir)
        unread = int(read_lines(f"{rdir}/events-meta.txt")[0].split()[1])
        np.savez_compressed(out, M=M, cols=np.array(head), syms=np.array(syms), unreadable=unread)
    elif kind == "attrs":
        head, M, syms, _ = load_rust("attrs", rdir)
        np.savez_compressed(out, M=M, cols=np.array(head), syms=np.array(syms))
    else:
        head, M, syms, _ = load_rust("cand", rdir)
        dt_ = {"coin": np.int32, "side": np.int8, "i": np.int64}
        np.savez_compressed(out, syms=np.array(syms), **{h: M[:, j].astype(dt_.get(h, np.float64)) for j, h in enumerate(head)})
    print(f"tonpz {kind}: {len(M)} rows -> {out}")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "stored2tsv":
        stored2tsv(sys.argv[2], sys.argv[3])
    elif cmd == "compare":
        args = [a for a in sys.argv[2:] if not a.startswith("--")]
        through = sys.argv[sys.argv.index("--through") + 1] if "--through" in sys.argv else None
        if through:
            args.remove(through)
        sys.exit(0 if compare(args[0], args[1], args[2], through, "--allow-extra" in sys.argv) else 1)
    elif cmd == "tonpz":
        tonpz(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        raise SystemExit(f"unknown {cmd}")
