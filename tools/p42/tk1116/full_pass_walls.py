#!/usr/bin/env python3
"""TK-1116: the wall table of the full screen pass from its output dirs (no trading number).

  full_pass_walls.py <out root> [halves, default A,B]

Per half and invocation (main / evar / long): the invocation wall (`WALL` lines of `<half>/<inv>.out`: the `SCREEN PASS ... wall X s` line), tasks, sum of the task walls; per block (grid384 / tf15 / values / long):
sum of the task walls (process-seconds of a 4-thread process) and that sum / procs (2) = the block's share of the pool wall (модель: tasks of different blocks overlap in the pool, so a block's own wall is not measured alone).
Also the foreign CPU, our CPU and the largest RSS of each invocation line. Reads `screen-walls.tsv` and the SCREEN PASS lines only.
"""
import collections
import csv
import re
import sys

PASS = re.compile(r"SCREEN PASS: inv (\S+) side (\S+), windows (\d+), level sets (\d+).*?tasks (\d+).*?wall ([\d.]+) s, our CPU (\d+) s, foreign CPU ([\d.]+) % of ours, largest process RSS ([\d.]+) GiB, failed tasks (\d+)")


def main(a):
    root = a[0]
    halves = a[1].split(",") if len(a) > 1 else ["A", "B"]
    blocks = collections.defaultdict(lambda: [0, 0.0])
    tot = 0.0
    print("half\tinvocation\twindows\tsets\ttasks\twall_s\tour_cpu_s\tforeign_cpu_pct\tmax_rss_gib\tfailed")
    for h in halves:
        hw = 0.0
        for inv in ("main", "evar", "long"):
            line = ""
            for ln in open(f"{root}/{h}/{inv}.out", errors="replace"):
                if ln.startswith("SCREEN PASS"):
                    line = ln
            m = PASS.search(line)
            if not m:
                print(f"{h}\t{inv}\tNO SCREEN PASS LINE")
                continue
            g = m.groups()
            print(f"{h}\t{inv}\t{g[2]}\t{g[3]}\t{g[4]}\t{g[5]}\t{g[6]}\t{g[7]}\t{g[8]}\t{g[9]}")
            hw += float(g[5])
            for r in csv.DictReader(open(f"{root}/{h}/{inv}/screen-walls.tsv"), delimiter="\t"):
                b = blocks[(h, r["block"])]
                b[0] += 1
                b[1] += float(r["wall_s"])
        print(f"{h}\tsum of the three invocation walls\t\t\t\t{hw:.1f}")
        tot += hw
    print(f"both halves, sum of invocation walls: {tot:.1f} s = {tot / 3600:.2f} h")
    print("\nhalf\tblock\ttasks\tsum_task_wall_s\tshare_of_pool_wall_s (sum / 2 procs)")
    allb = collections.defaultdict(lambda: [0, 0.0])
    for (h, b), (n, s) in sorted(blocks.items()):
        print(f"{h}\t{b}\t{n}\t{s:.1f}\t{s / 2:.1f}")
        allb[b][0] += n
        allb[b][1] += s
    for b, (n, s) in sorted(allb.items()):
        print(f"A+B\t{b}\t{n}\t{s:.1f}\t{s / 2:.1f}")


if __name__ == "__main__":
    main(sys.argv[1:]) if len(sys.argv) > 1 else print(__doc__)
