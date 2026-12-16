#!/usr/bin/env python3
"""TK-1116 item 1: the OLD binary on the lists of a finished `cells_gate.py` run of the NEW binary, byte comparison of the two outputs.

  par_equiv.py <old bin> <new bin> <gate root> <window>...

`<gate root>/<window>/` holds the gate's `levels.txt`, `dump.txt`, `cellsA.txt`, `cellsB.txt` and the NEW binary's `listA/`, `listB/` (cells.bin, axes.json, dump/<cell>/short-trades.csv).
The old binary runs the same two lists into `<gate root>/<window>/old-listA`, `old-listB` with the same arguments; the pairs (old dir, new dir) are printed as `PAIR <old> <new>` for `guard.py equiv`
(every file of both trees compared by md5 there) and compared here as well: same file names, same bytes. Exit 1 on any difference. Only on srv; the caller holds the engine lock.
"""
import hashlib
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cells_gate as cg  # noqa: E402
import grid_gate as gg  # noqa: E402


def tree(path):
    out = {}
    for dp, _, fs in os.walk(path):
        for f in fs:
            fp = os.path.join(dp, f)
            out[os.path.relpath(fp, path).replace(os.sep, "/")] = hashlib.md5(open(fp, "rb").read()).hexdigest()
    return out


def main(old, new, root, wins):
    bad = 0
    for w in wins:
        g = f"{root}/{w}"
        we = gg.win_env(w)
        segs = gg.seg_days(w, we["t0"])
        env = f"P42_T0={we['t0']} P42_SIDES=short"
        common = (f"--cache {we['cache']} --trades {we['trades']} --symbols '{we['syms']}' --threads {os.environ.get('GATE_THREADS', 6)} --cap-gb 8 "
                  f"--tick-store {we['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {gg.GRAPH} --ftab @hot")
        segargs = " ".join(f"--seg {a}:{b}" for a, b in segs)
        base_args = f"--levels {g}/levels.txt {segargs} --e-axis {','.join(map(str, gg.E_AXIS))} --dump {g}/dump.txt"
        for name in ("listA", "listB"):
            subprocess.run(f"rm -rf {g}/old-{name}", shell=True, check=True)
            rc, wall = cg.run_grid(old, env, common, f"{g}/old-{name}", f"{base_args} --cells {g}/cells{name[-1]}.txt", f"{g}/old-{name}.log")
            if rc != 0:
                print(f"OLD RUN FAILED {w} {name} rc={rc}")
                bad += 1
                continue
            a, b = tree(f"{g}/old-{name}"), tree(f"{g}/{name}")
            same = a == b and len(a) > 0
            print(f"{w} {name}: old {len(a)} files, new {len(b)} files, {'EQUAL' if same else 'DIFFERENT'} (old wall {wall:.1f} s)")
            if not same:
                bad += 1
                print("  e.g.", sorted(set(a) ^ set(b))[:3] or sorted(k for k in a if a[k] != b.get(k))[:3])
            print(f"PAIR {g}/old-{name} {g}/{name}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 4:
        print(__doc__)
        sys.exit(2)
    sys.exit(1 if main(a[0], a[1], a[2], a[3:]) else 0)
