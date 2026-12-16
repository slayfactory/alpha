#!/usr/bin/env python3
"""TK-1116 win-par-builds: summary of the CELL lines of winpar_timing.sh (stdin or files): per mode and WIN_PAR the walls, median, mean,
the paired ratio per round (WIN_PAR=1 wall / this wall in the same round), peak memory, md5 result. Only uncontaminated cells count.
  python3 winpar_summary.py full.out full-warm.out
"""
import re
import statistics as st
import sys

CELL = re.compile(
    r"^CELL (?P<mode>[cw])(?P<round>\d+)_(?P<wp>\d+) wp=\d+ (?P<name>\w+) rc=(?P<rc>\d+) wall (?P<wall>[\d.]+) s; our CPU (?P<cpu>[\d.]+) s = (?P<cores>[\d.]+) cores,"
    r" idle share of 8 (?P<idle>\d+) %; foreign CPU (?P<foreign>[\d.]+) s \((?P<state>\w+)\); peak anon (?P<anon>[\d.]+) GB, RSS-sum (?P<rss>[\d.]+) GB, cgroup (?P<cg>[\d.]+) GB;"
    r" md5 equal (?P<eq>\d+) of (?P<n>\d+)"
)


def main(paths):
    lines = []
    for p in paths or ["-"]:
        lines += (sys.stdin if p == "-" else open(p, encoding="utf-8")).read().splitlines()
    cells = {}  # (mode, round, wp) -> dict, the LAST clean try wins
    for ln in lines:
        m = CELL.match(ln)
        if m and m["state"] == "alone" and m["rc"] == "0":
            d = m.groupdict()
            cells[(d["name"], int(d["round"]), int(d["wp"]))] = d
    out = []
    for mode in ("cold", "warm"):
        rows = {wp: {r: c for (nm, r, w), c in cells.items() if nm == mode and w == wp} for wp in (1, 2, 4)}
        if not any(rows.values()):
            continue
        out.append(f"## {mode} signal cache")
        out.append("| WIN_PAR | runs | walls, s | median s | mean s | vs WIN_PAR=1 (median) | paired ratio per round | our CPU, cores | idle share % | peak anon GB | md5 equal |")
        out.append("|---|---|---|---|---|---|---|---|---|---|---|")
        base = rows[1]
        for wp in (1, 2, 4):
            rs = rows[wp]
            if not rs:
                continue
            walls = [float(rs[r]["wall"]) for r in sorted(rs)]
            med, mean = st.median(walls), st.mean(walls)
            vs = st.median([float(base[r]["wall"]) for r in base]) / med if base else float("nan")
            paired = " / ".join(f"{float(base[r]['wall']) / float(rs[r]['wall']):.2f}" for r in sorted(rs) if r in base)
            cores = st.mean(float(rs[r]["cores"]) for r in rs)
            idle = st.mean(float(rs[r]["idle"]) for r in rs)
            anon = max(float(rs[r]["anon"]) for r in rs)
            eq = ", ".join(f"{rs[r]['eq']}/{rs[r]['n']}" for r in sorted(rs))
            out.append(f"| {wp} | {len(rs)} | {', '.join(f'{w:.1f}' for w in walls)} | {med:.1f} | {mean:.1f} | {vs:.2f}x | {paired or '-'} | {cores:.2f} | {idle:.0f} | {anon:.1f} | {eq} |")
        out.append("")
    print("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1:])
