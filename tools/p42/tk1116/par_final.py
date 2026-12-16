#!/usr/bin/env python3
"""TK-1116: the FINAL binary on the lists of a finished `par_equiv.py` run, byte comparison against the OLD binary's outputs of the same run.

  par_final.py <final bin> <gate root> <window>...

`<gate root>/<window>/old-listA`, `old-listB` are the base binary's outputs (par_equiv.py; the item-1 gate root, `/data/tk1116/par/out/item1/gate`); the final binary runs the same lists into
`final-listA`, `final-listB` with the same arguments; trees compared file by file (names and md5). ONE key differs by design: the final `axes.json` carries `"side"` (item 3), the base's does not;
the comparison view `final-listX-cmp` holds hard links of every final file except `axes.json`, which is the final one with the single `"side"` line removed (nothing else touched, byte for byte after that).
`PAIR <old dir> <cmp view>` lines for `guard.py equiv`. A missing gate input is a loud failure (no shell redirect into a missing directory). Exit 1 on any difference. Only on srv; the caller holds the engine lock.
"""
import json
import os
import re
import shutil
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cells_gate as cg  # noqa: E402
import grid_gate as gg  # noqa: E402
from par_equiv import tree  # noqa: E402


SIDE_LINE = re.compile(rb'^[ \t]*"side"[ \t]*:[ \t]*"[a-z]+",?\r?\n', re.M)


def strip_side(raw):
    """axes.json bytes without the `"side"` line and nothing else; the line must occur exactly once, the rest must still parse to the same keys."""
    hits = SIDE_LINE.findall(raw)
    assert len(hits) == 1, f"axes.json: {len(hits)} `side` lines, expected 1"
    out = SIDE_LINE.sub(b"", raw, count=1)
    want = json.loads(raw)
    want.pop("side")
    assert json.loads(out) == want, "axes.json: removing the side line changed another key"
    return out


def cmp_view(final_dir, view_dir):
    """Hard links of every file of the final tree, `axes.json` replaced by the `side`-less copy; returns the view path."""
    shutil.rmtree(view_dir, ignore_errors=True)
    for dp, _, fs in os.walk(final_dir):
        for f in fs:
            src = os.path.join(dp, f)
            rel = os.path.relpath(src, final_dir)
            dst = os.path.join(view_dir, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            if rel == "axes.json":
                with open(src, "rb") as fh:
                    open(dst, "wb").write(strip_side(fh.read()))
            else:
                os.link(src, dst)
    return view_dir


def main(final, root, wins):
    bad = 0
    for w in wins:
        g = f"{root}/{w}"
        need = [f"{g}/old-listA", f"{g}/old-listB", f"{g}/levels.txt", f"{g}/dump.txt", f"{g}/cellsA.txt", f"{g}/cellsB.txt"]
        miss = [x for x in need if not os.path.exists(x)]
        if miss:
            print(f"NO GATE INPUT {w}: {miss[:2]} (gate root {root})")
            bad += 1
            continue
        we = gg.win_env(w)
        segs = gg.seg_days(w, we["t0"])
        env = f"P42_T0={we['t0']} P42_SIDES=short"
        common = (f"--cache {we['cache']} --trades {we['trades']} --symbols '{we['syms']}' --threads {os.environ.get('GATE_THREADS', 6)} --cap-gb 8 "
                  f"--tick-store {we['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {gg.GRAPH} --ftab @hot")
        segargs = " ".join(f"--seg {a}:{b}" for a, b in segs)
        base_args = f"--levels {g}/levels.txt {segargs} --e-axis {','.join(map(str, gg.E_AXIS))} --dump {g}/dump.txt"
        for name in ("listA", "listB"):
            shutil.rmtree(f"{g}/final-{name}", ignore_errors=True)
            rc, wall = cg.run_grid(final, env, common, f"{g}/final-{name}", f"{base_args} --cells {g}/cells{name[-1]}.txt", f"{g}/final-{name}.log")
            if rc != 0:
                print(f"FINAL RUN FAILED {w} {name} rc={rc}")
                bad += 1
                continue
            view = cmp_view(f"{g}/final-{name}", f"{g}/final-{name}-cmp")
            a, b = tree(f"{g}/old-{name}"), tree(view)
            same = a == b and len(a) > 0
            print(f"{w} {name}: old {len(a)} files, final {len(b)} files (axes.json without `side`), {'EQUAL' if same else 'DIFFERENT'} (final wall {wall:.1f} s)")
            if not same:
                bad += 1
                print("  e.g.", sorted(set(a) ^ set(b))[:3] or sorted(k for k in a if a[k] != b.get(k))[:3])
            print(f"PAIR {g}/old-{name} {view}")
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 3:
        print(__doc__)
        sys.exit(2)
    sys.exit(1 if main(a[0], a[1], a[2:]) else 0)
