#!/usr/bin/env python3
"""TK-1112 part D: the reference implementation of the draws of the critic's null (`src/breakout/xgrid/signull.rs`), written independently from the pools of a STORED panel.

The panel (`signull-panel.json`, written by `breakout xgrid --signal-null-panel N`) holds, per action key and window, the pool of rows (item id, stratum) and the counts of the real action per stratum
(`need`, `pool`), and the subsets the Rust code drew for the first N draws. This script draws the same subsets from the pools alone — splitmix64, the seed of (seed, draw, window, key), selection sampling
(Algorithm S) over the pool in order, one number per pool row, `floor(x * left / 2**64)` — and compares them draw by draw. Exit 0 and «EQUAL» when every subset of every draw of every window and key is
identical; 1 otherwise. It also checks what a same-count draw must be: the count taken per stratum is min(need, pool), and every item is a pool row taken once.

  python3 signull_reference.py <signull-panel.json> [--negative]     (--negative flips the seed of the reference: the comparison must then report a difference, exit 3 when it does not)
"""
import json
import sys

M = (1 << 64) - 1


def splitmix(st):
    st = (st + 0x9E3779B97F4A7C15) & M
    z = st
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
    return st, z ^ (z >> 31)


def draw_seed(seed, d, v, key):
    return (seed
            ^ (((d + 1) * 0xA24BAED4963EE407) & M)
            ^ (((v + 1) * 0x9E3779B97F4A7C15) & M)
            ^ (((key + 1) * 0xD6E8FEB86659FD93) & M))


def draw(items, need, pool, seed):
    left = dict(pool)
    want = {s: min(n, pool.get(s, 0)) for s, n in need.items()}
    st = seed
    taken = []
    for item, s in items:
        st, x = splitmix(st)
        k = (x * left[s]) >> 64
        if k < want.get(s, 0):
            want[s] -= 1
            taken.append(item)
        left[s] -= 1
    return taken


def main():
    path = sys.argv[1]
    negative = "--negative" in sys.argv[2:]
    p = json.load(open(path))
    seed = p["seed"] + (1 if negative else 0)
    n_draw = n_cmp = n_bad = n_items = 0
    for dr in p["draws"]:
        d = dr["draw"]
        n_draw += 1
        for rec in dr["picks"]:
            key, w = rec["key"], rec["window"]
            win = p["keys"][key]["windows"][w]
            items = [(i, s) for i, s in win["items"]]
            need = {s: n for s, n in win["need"]}
            pool = {s: n for s, n in win["pool"]}
            got = draw(items, need, pool, draw_seed(seed, d, w, key))
            n_cmp += 1
            n_items += len(got)
            if got != rec["picks"]:
                n_bad += 1
                if n_bad <= 5:
                    print(f"DIFFERENT draw {d} key {key} window {w}: reference {got[:12]}… vs stored {rec['picks'][:12]}…")
            # what a same-count draw is (checked on the STORED subset, not on the reference's)
            strat = {i: s for i, s in items}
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
    print(f"{n_draw} draws, {n_cmp} (draw, key, window) subsets compared, {n_items} rows drawn, {n_bad} differences")
    if negative:
        print("negative control: " + ("the difference was found" if n_bad else "NOT FOUND"))
        sys.exit(0 if n_bad else 3)
    print("EQUAL" if n_bad == 0 else "DIFFERENT")
    sys.exit(0 if n_bad == 0 else 1)


main()
