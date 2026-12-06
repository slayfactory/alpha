#!/usr/bin/env python3
"""TK-902: decide which cold /data dirs may move to the box and whether /data/klines, /data/aggtrades may go.

Inputs (srv): du-data.tsv (KiB, name, newest mtime, newest atime), scan dir of link_scan.py, protect list
(names referenced by running / recent tasks). A candidate stays on srv if any kept tree links into it
(symlink, chains resolved) or a running thing reaches it by name (live_trace.py); closure to a fixed point.
usage: cold_closure.py DU_TSV SCAN_DIR PROTECT_TXT CUTOFF OUT_DIR   (SCAN_DIR has links.tsv, live-names.txt)
"""
import collections, sys

du, scan, protect_f, cut, out = sys.argv[1:6]
size, mtime = {}, {}
for line in open(du):
    k, n, m, a = line.rstrip("\n").split("\t")
    size[n] = int(k) / 1048576
    mtime[n] = m
FIXED_KEEP = {"perf", "p42-live", "p42-review", "tk855", "chron", "collect", "pages", "tk901", "p42-tk599",
              "turbo-probe", "box-cache", "tk902", "health", "netwatch", "stallwatch", "registry", "lanes"}
RAW = {"klines", "aggtrades"}
protect = {l.strip().removeprefix("/data/").split("/")[0] for l in open(protect_f) if l.strip()}
cand = {n for n in size if mtime[n] < cut} - FIXED_KEEP - RAW - protect
why = collections.defaultdict(set)
for n in {n for n in size if mtime[n] < cut} & (protect - RAW):
    why[n].add("named by a running/recent task")


def top(p):
    if not p.startswith("/data/"):
        return None
    return p[6:].split("/")[0]


links = []  # (src_top, dst_top, path, real)
for line in open(f"{scan}/links.tsv"):
    p, raw, real, ok = line.rstrip("\n").split("\t")
    links.append((top(p), top(real), p, real))
# names reachable from running things (live_trace.py) stay; text in old repo copies does not count
live = {l.strip() for l in open(f"{scan}/live-names.txt") if l.strip()}
for n in cand & live:
    why[n].add("reached by live_trace (running unit / bot chain / TK-903)")
cand_live = cand & live
refs = []

moving = set(cand) - cand_live
changed = True
while changed:
    changed = False
    for s, d, p, real in links:
        if d in moving and s != d and s not in moving:
            moving.discard(d); why[d].add(f"symlink {p} -> {real}"); changed = True
    for s, name, p in refs:
        if name in moving and s != name and s not in moving:
            moving.discard(name); why[name].add(f"named in {p}"); changed = True

with open(f"{out}/move.txt", "w") as f:
    for n in sorted(moving, key=lambda n: -size[n]):
        f.write(n + "\n")
with open(f"{out}/stay.tsv", "w") as f:
    for n in sorted(set(why) | (cand - moving), key=lambda n: -size.get(n, 0)):
        r = sorted(why[n])
        f.write(f"{n}\t{size.get(n, 0):.2f}\t{len(r)}\t{' | '.join(r[:3])}\n")
with open(f"{out}/raw.tsv", "w") as f:
    for s, d, p, real in links:
        if d in RAW and s != d:
            f.write(f"link\t{p}\t{real}\n")
    for s, name, p in refs:
        if name in RAW and s != name:
            f.write(f"ref\t{p}\t/data/{name}\n")
print(f"candidates={len(cand)} {sum(size[n] for n in cand):.2f}G  move={len(moving)} "
      f"{sum(size[n] for n in moving):.2f}G  stay={len(cand - moving)}")
