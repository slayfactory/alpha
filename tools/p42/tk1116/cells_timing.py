#!/usr/bin/env python3
"""TK-1116: paired timing of `breakout grid` — the full pass against the cell list, per level set and window, from the grid's own per-set lines.

  cells_timing.py <bin> <out dir> [windows, default y08,n1,wb,fwd] [reps, default 2]

Per window: ONE warm-up run (list `base`, discarded: page cache, tick store), then `reps` rounds of {full, base, neigh} (the order rotates per round so no mode is always first);
every run is `breakout grid --threads 7` alone on the box (the caller holds the exclusive engine lock; MemoryMax and systemd-run are the caller's) over the same 8 level sets as `grid_gate.py`.
`base` = the lane base cell (1 cell a set), `neigh` = base + 4 e + 3 e2 neighbours (8 cells a set), `full` = all 19 200 cells. Output: `timing.tsv` (per run, per set: rows s, cells s, total s, outcomes, cells),
`timing-summary.tsv` (per window and set: median total of each mode over the rounds, ratios full / base and full / neigh; per window: the sum over the sets and the process wall). The first set of a run pays the
cold tick reads in every mode (flagged `first`). Wall numbers are measured here (one box, load of other users on the box is not controlled but the lock is exclusive).
"""
import os
import re
import resource
import statistics
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grid_gate as gg  # noqa: E402
import screen_pass as sp  # noqa: E402


def busy_jiffies():
    """System busy CPU seconds (all cores, /proc/stat: user + nice + system + irq + softirq + steal)."""
    f = open("/proc/stat").readline().split()[1:]
    v = [int(x) for x in f]
    return (sum(v[:3]) + v[5] + v[6] + (v[7] if len(v) > 7 else 0)) / os.sysconf("SC_CLK_TCK")


def main(a):
    if len(a) < 2:
        print(__doc__)
        return 2
    binp, out = a[0], a[1]
    wins = a[2].split(",") if len(a) > 2 else ["y08", "n1", "wb", "fwd"]
    reps = int(a[3]) if len(a) > 3 else 2
    os.makedirs(out, exist_ok=True)
    sets = gg.SETS
    lv = "".join(f"{sid} {lk} {fk}\n".replace("  ", " ") for sid, lk, fk in sets)
    open(f"{out}/levels.txt", "w").write(lv)
    for mode in ("base", "neigh"):
        with open(f"{out}/cells-{mode}.txt", "w") as f:
            for sid, lk, fk in sets:
                for c in sp.cell_list(mode, "fh=" in lk):
                    f.write(f"{sid} " + " ".join(map(str, c)) + "\n")
    rows = []   # (window, mode, rep, set, rows_s, cells_s, total_s, outcomes, cells)
    walls = {}
    foreign_pct = {}
    for w in wins:
        we = gg.win_env(w)
        segs = gg.seg_days(w, we["t0"])
        env = f"P42_T0={we['t0']} P42_SIDES=short"
        common = (f"--cache {we['cache']} --trades {we['trades']} --symbols '{we['syms']}' --threads 7 --cap-gb 8 "
                  f"--tick-store {we['ticks']} --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph {gg.GRAPH} --ftab @hot")
        segargs = " ".join(f"--seg {x}:{y}" for x, y in segs)

        def one(mode, rep):
            extra = "" if mode == "full" else f"--cells {out}/cells-{mode}.txt"
            d = f"{out}/{w}-{mode}-{rep}"
            subprocess.run(f"rm -rf {d}", shell=True, check=True)
            t = time.time()
            j0, c0 = busy_jiffies(), resource.getrusage(resource.RUSAGE_CHILDREN)
            rc = subprocess.run(f"{env} {binp} breakout grid {common} --levels {out}/levels.txt {segargs} --e-axis {','.join(map(str, gg.E_AXIS))} {extra} --out {d} > {d}.log 2>&1", shell=True).returncode
            wall = time.time() - t
            j1, c1 = busy_jiffies(), resource.getrusage(resource.RUSAGE_CHILDREN)
            ours = (c1.ru_utime + c1.ru_stime) - (c0.ru_utime + c0.ru_stime)
            foreign = max(0.0, (j1 - j0) - ours) / max(ours, 1e-9) * 100.0   # CPU of everything else on the box over ours; over 6 % = CONTAMINATED (as win-par's timing)
            foreign_pct[(w, mode, rep)] = foreign
            if rc != 0:
                print(f"RUN FAILED {w} {mode} {rep}")
                sys.exit(1)
            for ln in open(f"{d}.log", errors="replace"):
                m = sp.LINE.search(ln)
                if m:
                    g = m.groups()
                    rows.append((w, mode, rep, g[0], float(g[6]), float(g[8]), float(g[9]), int(g[4]), int(g[5])))
            walls[(w, mode, rep)] = wall
            subprocess.run(f"rm -rf {d}", shell=True)   # cells.bin of a full pass is 13 MB a set: keep the logs only
            print(f"{w} {mode} round {rep}: wall {wall:.1f} s, our CPU {ours:.0f} s, foreign CPU {foreign:.1f} % of ours{' CONTAMINATED' if foreign > 6 else ''}", flush=True)

        one("base", 0)   # warm-up, kept in walls under round 0, excluded from the medians
        rows[:] = [r for r in rows if r[2] != 0]
        order = ["full", "base", "neigh"]
        for rep in range(1, reps + 1):
            k = (rep - 1) % 3
            for mode in order[k:] + order[:k]:
                one(mode, rep)
    with open(f"{out}/timing.tsv", "w") as f:
        f.write("window\tmode\trep\tset\trows_s\tcells_s\ttotal_s\toutcomes\tcells\n")
        for r in rows:
            f.write("\t".join(map(str, r)) + "\n")
    with open(f"{out}/timing-summary.tsv", "w") as f:
        f.write("window\tset\tfirst\tfull_s\tbase_s\tneigh_s\tfull_over_base\tfull_over_neigh\n")
        for w in wins:
            tot = {"full": 0.0, "base": 0.0, "neigh": 0.0}
            for si, (sid, _, _) in enumerate(sets):
                med = {}
                for mode in tot:
                    v = [r[6] for r in rows if r[0] == w and r[1] == mode and r[3] == sid]
                    med[mode] = statistics.median(v)
                    tot[mode] += med[mode]
                f.write(f"{w}\t{sid}\t{'first' if si == 0 else ''}\t{med['full']:.2f}\t{med['base']:.2f}\t{med['neigh']:.2f}\t{med['full'] / max(med['base'], 1e-9):.2f}\t{med['full'] / max(med['neigh'], 1e-9):.2f}\n")
            wm = {m: statistics.median([walls[(w, m, r)] for r in range(1, reps + 1)]) for m in tot}
            f.write(f"{w}\tSUM of medians\t\t{tot['full']:.2f}\t{tot['base']:.2f}\t{tot['neigh']:.2f}\t{tot['full'] / max(tot['base'], 1e-9):.2f}\t{tot['full'] / max(tot['neigh'], 1e-9):.2f}\n")
            f.write(f"{w}\tprocess wall (median)\t\t{wm['full']:.1f}\t{wm['base']:.1f}\t{wm['neigh']:.1f}\t{wm['full'] / wm['base']:.2f}\t{wm['full'] / wm['neigh']:.2f}\n")
            f.write(f"{w}\tforeign CPU % of ours (max over runs)\t\t" + "\t".join(f"{max(foreign_pct[(w, m, r)] for r in range(1, reps + 1)):.1f}" for m in tot) + "\t\t\n")
    print(open(f"{out}/timing-summary.tsv").read())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
