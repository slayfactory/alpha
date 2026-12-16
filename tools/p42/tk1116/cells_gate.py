#!/usr/bin/env python3
"""TK-1116: gate of `breakout grid --cells` against the FULL pass of the same binary (cells listed = the same cells of the full pass, byte for byte).

  cells_gate.py <bin> <window> <out dir> [cells per set, 24] [seed]

One window. The same 8 level sets as `grid_gate.py` (K0N + e base, level values tf / d / k / n_bounce, fu = 0, no filter, the fresh-level pair) go through
  (full)   `breakout grid --dump dump.txt`                       — all 19 200 cells a set, the reference;
  (listA)  `breakout grid --cells cellsA.txt --dump dump.txt`    — the gate's 24 cells a set drawn over all axes (soft thresholds, wide e);
  (listB)  `breakout grid --cells cellsB.txt --dump dump.txt`    — the screen's own list: the lane base cell + its e and e2 neighbours (8 cells a set; strict floors natr_min 0.4, t1h 0.6);
  (listC)  `--cells cellsC.txt`                                 — ONE level set only (L3): the other seven are skipped, `axes.json` lists one set.
Checks: (1) every listed cell's record in `cells.bin` (key + all segments, the set ordinal apart) equals the full pass's record byte for byte; (2) the number of records
equals the number of listed cells (nothing else is computed); (3) `short-trades.csv` of every dumped listed cell equals the full pass's byte for byte; (4) `axes.json` of a list run
names the sets of the list only; (5) negative controls: an unknown set id, an index off its axis and an empty list refuse with a non-zero exit and no `cells.bin`.
Only on srv (paths /data/…); the caller holds the engine lock. Exit 1 on any difference.
"""
import json
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grid_gate as gg  # noqa: E402


def run_grid(binp, env, common, out, extra, log):
    """`breakout grid` with extra args; returns (exit code, wall seconds)."""
    import time
    t = time.time()
    r = subprocess.run(f"{env} {binp} breakout grid {common} --out {out} {extra} > {log} 2>&1", shell=True)
    return r.returncode, time.time() - t


def records(path, nseg, ids):
    """cells.bin -> {(set id, ix): record bytes without the set ordinal}."""
    data = open(path, "rb").read()
    rec = 8 + nseg * gg.SEG_BYTES
    assert len(data) % rec == 0, "cells.bin: size is not a multiple of the record"
    out = {}
    for o in range(0, len(data), rec):
        ls = int.from_bytes(data[o:o + 2], "little")
        ix = tuple(data[o + 2:o + 8])
        key = (ids[ls], ix)
        assert key not in out, f"duplicate record {key}"
        out[key] = data[o + 2:o + rec]
    return out


def gate(binp, w, out, ncell=24, seed=1116):
    rnd = random.Random(seed)
    we = gg.win_env(w)
    segs = gg.seg_days(w, we["t0"])
    os.makedirs(out, exist_ok=True)
    sets = gg.SETS
    listA, listB = [], []   # (set no, ix)
    for si, (sid, lk, fk) in enumerate(sets):
        win0 = "fh=" in lk
        for ix in gg.pick_cells(rnd, ncell, win0=win0):
            listA.append((si, ix))
        base = gg.BASE_CELL[:5] + (0,) if win0 else gg.BASE_CELL
        listB.append((si, base))
        listB += [(si, (e,) + base[1:]) for e in range(5) if e != base[0]]
        listB += [(si, base[:1] + (e2,) + base[2:]) for e2 in range(4) if e2 != base[1]]
    union = []
    for c in listA + listB:
        if c not in union:
            union.append(c)

    def label(c):
        si, ix = c
        return f"{sets[si][0]}_" + "".join(str(x) if x < 10 else chr(87 + x) for x in ix)

    def cells_text(lst):
        return "".join(f"{label(c)} {sets[c[0]][0]} " + " ".join(map(str, c[1])) + "\n" for c in lst)

    open(f"{out}/levels.txt", "w").write("".join(f"{sid} {lk} {fk}\n".replace("  ", " ") for sid, lk, fk in sets))
    open(f"{out}/dump.txt", "w").write(cells_text(union))
    open(f"{out}/cellsA.txt", "w").write(cells_text(listA))
    open(f"{out}/cellsB.txt", "w").write(cells_text(listB))
    c3 = [c for c in listA + listB if sets[c[0]][0] == "L3"]
    c3 = [c for i, c in enumerate(c3) if c not in c3[:i]]
    open(f"{out}/cellsC.txt", "w").write(cells_text(c3))
    env = f"P42_T0={we['t0']} P42_SIDES=short"
    common = (f"--cache {we['cache']} --trades {we['trades']} --symbols '{we['syms']}' --threads {os.environ.get('GATE_THREADS', 6)} --cap-gb 8 "
              f"--tick-store {we['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {gg.GRAPH} --ftab @hot")
    segargs = " ".join(f"--seg {a}:{b}" for a, b in segs)
    base_args = f"--levels {out}/levels.txt {segargs} --e-axis {','.join(map(str, gg.E_AXIS))} --dump {out}/dump.txt"
    subprocess.run(f"rm -rf {out}/full {out}/listA {out}/listB {out}/listC", shell=True, check=True)
    walls = {}
    runs = [("full", ""), ("listA", f"--cells {out}/cellsA.txt"), ("listB", f"--cells {out}/cellsB.txt"), ("listC", f"--cells {out}/cellsC.txt")]
    for name, extra in runs:
        rc, wall = run_grid(binp, env, common, f"{out}/{name}", f"{base_args} {extra}", f"{out}/{name}.log")
        walls[name] = wall
        if rc != 0:
            print(f"RUN FAILED {name} rc={rc}; tail:")
            subprocess.run(f"tail -n 5 {out}/{name}.log | cut -c1-300", shell=True)
            return 1
    ids_full = json.load(open(f"{out}/full/axes.json"))["levels"]
    full = records(f"{out}/full/cells.bin", len(segs), ids_full)
    bad = 0
    stats = []
    for name, lst in (("listA", listA), ("listB", listB), ("listC", c3)):
        ax = json.load(open(f"{out}/{name}/axes.json"))
        want_ids = sorted({sets[si][0] for si, _ in lst})
        if sorted(ax["levels"]) != want_ids:
            print(f"AXES {name}: levels {ax['levels']} != {want_ids}")
            bad += 1
        got = records(f"{out}/{name}/cells.bin", len(segs), ax["levels"])
        want = {(sets[si][0], ix) for si, ix in lst}
        if set(got) != want:
            print(f"{name}: records {len(got)} != listed {len(want)}; extra {sorted(set(got) - want)[:3]} missing {sorted(want - set(got))[:3]}")
            bad += 1
        nd = 0
        ntr = 0
        for key in want:
            if got.get(key) != full.get(key):
                print(f"{name}: RECORD DIFFERS {key}")
                bad += 1
        for c in lst:
            a = f"{out}/{name}/dump/{label(c)}/short-trades.csv"
            b = f"{out}/full/dump/{label(c)}/short-trades.csv"
            if not (os.path.exists(a) and os.path.exists(b)):
                print(f"{name}: NO CSV {label(c)} {os.path.exists(a)} {os.path.exists(b)}")
                bad += 1
                continue
            da, db = open(a, "rb").read(), open(b, "rb").read()
            nd += 1
            ntr += max(0, db.count(b"\n") - 1)
            if da != db:
                print(f"{name}: TRADES DIFFER {label(c)}")
                bad += 1
        stats.append(f"{name} cells {len(want)} sets {len(want_ids)} csv {nd} trades {ntr}")
    # negative controls: refusals before any work
    neg = []
    for tag, text in (("unknown set", "NOPE 0 0 0 0 0 0\n"), ("index off axis", "L0 5 0 0 0 0 0\n"), ("empty list", "# nothing\n")):
        open(f"{out}/neg.txt", "w").write(text)
        subprocess.run(f"rm -rf {out}/neg", shell=True, check=True)
        rc, _ = run_grid(binp, env, common, f"{out}/neg", f"{base_args} --cells {out}/neg.txt", f"{out}/neg.log")
        ok = rc != 0 and not os.path.exists(f"{out}/neg/cells.bin")
        neg.append(f"{tag}: {'refused' if ok else 'NOT REFUSED'}")
        bad += 0 if ok else 1
    print(f"cells gate {w}: {'; '.join(stats)}; negative controls {', '.join(neg)}; differences {bad}; walls " +
          " ".join(f"{k} {v:.1f}s" for k, v in walls.items()) + f"; segs {segs}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        sys.exit(2)
    sys.exit(1 if gate(a[0], a[1], a[2], int(a[3]) if len(a) > 3 else 24, int(a[4]) if len(a) > 4 else 1116) else 0)
