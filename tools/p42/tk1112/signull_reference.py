#!/usr/bin/env python3
"""TK-1112 part D, rewritten for TK-1114 part N (F2): the reference implementation of the draws of the critic's null (`src/breakout/xgrid/signull.rs`), written independently from the pools of a STORED panel.

The panel (`signull-panel.json`, written by `breakout xgrid --signal-null-panel N`) holds, per action key and window, the pool of rows (item id, table row, stratum) and the counts of the real action per stratum
(`need`, `pool`), and the subsets the Rust code drew for the first N draws. This script draws the same subsets from the pools alone: one 64-bit number per (seed, draw, window, table row) —
`number(base, row)` = the row-th output of splitmix64 started at `base = splitmix(seed ^ (d+1)*A ^ (w+1)*GOLDEN)` — and in every stratum the min(need, pool) items with the smallest (number, item id), taken by a
SORT (the Rust code selects with `select_nth_unstable`). Exit 0 and «EQUAL» when every subset of every draw of every window and key is identical; 1 otherwise. It also checks what a same-count draw must be: the count
taken per stratum is min(need, pool), every item is a pool row taken once, and (F2) two keys that look at the same row in the same window and draw see the same number, so a row taken by one of two keys
with nested pools and the same need in a stratum is taken by the other.

  python3 signull_reference.py <signull-panel.json> [--negative]     (--negative flips the seed of the reference: the comparison must then report a difference, exit 3 when it does not)
"""
import json
import sys

M = (1 << 64) - 1
GOLDEN = 0x9E3779B97F4A7C15


def mix(z):
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
    return z ^ (z >> 31)


def splitmix(st):
    st = (st + GOLDEN) & M
    return st, mix(st)


def draw_seed(seed, d, v):
    x = seed ^ (((d + 1) * 0xA24BAED4963EE407) & M) ^ (((v + 1) * GOLDEN) & M)
    return splitmix(x)[1]


def number(base, row):
    return splitmix((base + row * GOLDEN) & M)[1]


def draw(items, need, pool, base, rev=False):
    """items: [(id, row, stratum)] in pool order; returns the taken ids in pool order. `rev` (TK-1117, a `fo=lo` entry): the rows with the LARGEST numbers, i.e. the smallest of the complement."""
    by = {}
    for i, r, s in items:
        by.setdefault(s, []).append(((M ^ number(base, r)) if rev else number(base, r), i))
    taken = set()
    for s, lst in by.items():
        n = min(need.get(s, 0), pool.get(s, 0))
        lst.sort()
        taken.update(i for _, i in lst[:n])
    return [i for i, _, _ in items if i in taken]


def main():
    path = sys.argv[1]
    negative = "--negative" in sys.argv[2:]
    p = json.load(open(path))
    shift = 1 if negative else 0
    n_draw = n_cmp = n_bad = n_items = n_shared = 0
    for dr in p["draws"]:
        d = dr["draw"]
        n_draw += 1
        by_window = {}  # window -> [(key, items, need, pool, picks)]
        for rec in dr["picks"]:
            key, w = rec["key"], rec["window"]
            kinfo = next(k for k in p["keys"] if k["key"] == key)
            win = kinfo["windows"][w]
            seed = kinfo.get("seed", p["seed"]) + shift  # TK-1117: a filter entry draws from the stream of its feature (code identity, column); an older panel has the run's seed only
            rev = bool(kinfo.get("rev", False))
            items = [(i, r, s) for i, r, s in win["items"]]
            need = {s: n for s, n in win["need"]}
            pool = {s: n for s, n in win["pool"]}
            got = draw(items, need, pool, draw_seed(seed, d, w), rev)
            n_cmp += 1
            n_items += len(got)
            if got != rec["picks"]:
                n_bad += 1
                if n_bad <= 5:
                    print(f"DIFFERENT draw {d} key {key} window {w}: reference {got[:12]}… vs stored {rec['picks'][:12]}…")
            # what a same-count draw is (checked on the STORED subset, not on the reference's)
            strat = {i: s for i, _, s in items}
            by = {}
            for i in rec["picks"]:
                by[strat[i]] = by.get(strat[i], 0) + 1
            for s in set(by) | set(need):
                if by.get(s, 0) != min(need.get(s, 0), pool.get(s, 0)):
                    n_bad += 1
                    print(f"COUNT draw {d} key {key} window {w} stratum {s}: {by.get(s, 0)} vs min(need {need.get(s, 0)}, pool {pool.get(s, 0)})")
            if len(set(rec["picks"])) != len(rec["picks"]) or not set(rec["picks"]) <= set(strat):
                n_bad += 1
                print(f"SUBSET draw {d} key {key} window {w}: an item twice or outside the pool")
            by_window.setdefault((w, seed, rev), []).append((key, items, need, pool, rec["picks"]))
        # F2: the same row sees the same number in every key of the window and draw — two keys with the same need in a stratum: a row both pools hold is taken by both or by neither
        # when the pools are the same set in that stratum (nested pools: a row taken by the key with the larger pool is taken by the other when it is in its pool)
        for (w, _seed, _rev), recs in by_window.items():  # numbers are shared by the keys of one stream and one end only
            for a in range(len(recs)):
                for b in range(a + 1, len(recs)):
                    ka, ia, na, pa, ta = recs[a]
                    kb, ib, nb, pb, tb = recs[b]
                    rows_a = {i: (r, s) for i, r, s in ia}
                    rows_b = {i: (r, s) for i, r, s in ib}
                    by_row_a = {r: (i, s) for i, (r, s) in rows_a.items()}
                    by_row_b = {r: (i, s) for i, (r, s) in rows_b.items()}
                    for s in set(na) & set(nb):
                        want_a, want_b = min(na.get(s, 0), pa.get(s, 0)), min(nb.get(s, 0), pb.get(s, 0))
                        pool_a = {r for r, (i, st) in by_row_a.items() if st == s}
                        pool_b = {r for r, (i, st) in by_row_b.items() if st == s}
                        # the smaller of two pools with equal wants: rows both hold that the larger-pool key took are taken by the smaller-pool key
                        if want_a == want_b and pool_b <= pool_a and want_a < len(pool_a):
                            taken_a = {rows_a[i][0] for i in ta if rows_a[i][1] == s}
                            taken_b = {rows_b[i][0] for i in tb if rows_b[i][1] == s}
                            n_shared += 1
                            if not (taken_a & pool_b) <= taken_b:
                                n_bad += 1
                                print(f"SHARED draw {d} window {w} stratum {s}: keys {ka} and {kb} see different numbers on the same rows")
    print(f"{n_draw} draws, {n_cmp} (draw, key, window) subsets compared, {n_items} rows drawn, {n_shared} (key pair, stratum) checks of shared numbers, {n_bad} differences")
    if negative:
        print("negative control: " + ("the difference was found" if n_bad else "NOT FOUND"))
        sys.exit(0 if n_bad else 3)
    print("EQUAL" if n_bad == 0 else "DIFFERENT")
    sys.exit(0 if n_bad == 0 else 1)


main()
