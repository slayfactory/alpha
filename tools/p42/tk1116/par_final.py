#!/usr/bin/env python3
"""TK-1116: the FINAL binary on the lists of a finished `par_equiv.py` run, byte comparison against the OLD binary's outputs of the same run.

  par_final.py <final bin> <gate root> <window>...

`<gate root>/<window>/old-listA`, `old-listB` are the base binary's outputs (par_equiv.py); the final binary runs the same lists into `final-listA`, `final-listB` with the same arguments;
trees compared file by file (names and md5); `PAIR <old dir> <final dir>` lines for `guard.py equiv`. Exit 1 on any difference. Only on srv; the caller holds the engine lock.
"""
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cells_gate as cg  # noqa: E402
import grid_gate as gg  # noqa: E402
from par_equiv import tree  # noqa: E402


def main(final, root, wins):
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
            subprocess.run(f"rm -rf {g}/final-{name}", shell=True, check=True)
            rc, wall = cg.run_grid(final, env, common, f"{g}/final-{name}", f"{base_args} --cells {g}/cells{name[-1]}.txt", f"{g}/final-{name}.log")
            if rc != 0:
                print(f"FINAL RUN FAILED {w} {name} rc={rc}")
                bad += 1
                continue
            a, b = tree(f"{g}/old-{name}"), tree(f"{g}/final-{name}")
            same = a == b and len(a) > 0
            print(f"{w} {name}: old {len(a)} files, final {len(b)} files, {'EQUAL' if same else 'DIFFERENT'} (final wall {wall:.1f} s)")
            if not same:
                bad += 1
                print("  e.g.", sorted(set(a) ^ set(b))[:3] or sorted(k for k in a if a[k] != b.get(k))[:3])
            print(f"PAIR {g}/old-{name} {g}/final-{name}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        sys.exit(2)
    sys.exit(1 if main(a[0], a[1], a[2:]) else 0)
