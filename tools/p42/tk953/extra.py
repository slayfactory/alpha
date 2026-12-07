#!/usr/bin/env python3
"""TK-953 extras (descriptive, after the prereg verdicts, post-hoc): (1) the causal comparator of the add-on — an add-on lot at a FIXED delay after the base entry
in EVERY setup (cells 101…140 × a100 / m0 over all setups, no selection by a later fire): where does the fire add-on stand among them, per year;
(2) lat 200 beside: c5n at lat 200 (cells file cells-l200.txt, run by run-l200.sh) vs m0 / a100 at lat 200.
  python3 extra.py <batch root> <join.csv> <xe dir> <outdir>"""
import sys

sys.path.insert(0, "/data/tk953/code")
import analyze as A  # noqa: E402
import csv  # noqa: E402
import json  # noqa: E402
import os  # noqa: E402


def main(root, join, xdir, outdir):
    J = list(csv.DictReader(open(join)))
    P = {(r["sym"], int(r["t"])): r for r in J}
    by_w = {}
    for k, r in P.items():
        by_w.setdefault(r["w"], set()).add(k)
    inm = lambda k, y: P[k]["day"][:4] == y and (y == "2026" or P[k]["day"][:7] >= "2025-08")  # noqa: E731

    def S(v, y):
        s = 0.0
        for w, keys in by_w.items():
            b0 = A.ms(A.T0[w])
            f = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}/short-trades.csv"
            if not os.path.exists(f):
                return None
            for r in csv.DictReader(open(f)):
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if k in keys and inm(k, y):
                    s += A.X * float(r["net"])
        return s

    grid = json.load(open(f"{xdir}/cells.json"))["null_grids_ms"]
    rep = []
    say = lambda s: (print(s), rep.append(s))  # noqa: E731
    for m in ("a100", "m0", "m2"):
        say(f"== {m}: fixed delay after the base entry, EVERY setup (causal, no fire selection) ==")
        vals = {}
        for fam, base_c in (("null-model", 101), ("null-eat", 121)):
            for i, d in enumerate(grid[fam]):
                vals[(fam, d)] = {y: S(f"{m}c{base_c + i}", y) for y in A.YEARS}
        for y in A.YEARS:
            look = {c: S(f"{m}c{c}", y) for c in (3, 4)}
            v = sorted(x[y] for x in vals.values())
            say(f"{y}: fixed-delay {m} over all setups: min {v[0]:+.0f} median {v[len(v) // 2]:+.0f} max {v[-1]:+.0f} (40 delays) · fire w2 {look[3]:+.0f} "
                f"(beats {sum(1 for x in v if x < look[3])} of 40) · fire pt2 {look[4]:+.0f} (beats {sum(1 for x in v if x < look[4])} of 40) · base {S('c5n', y):+.0f}")
        best = sorted(vals, key=lambda k: -vals[k]["2025"])[:3] + sorted(vals, key=lambda k: -vals[k]["2026"])[:3]
        for k in dict.fromkeys(best):
            say(f"  {k[0]} d {k[1] / 1000:.1f} s: 2025 {vals[k]['2025']:+.0f} · 2026 {vals[k]['2026']:+.0f}")
    say("== lat 200 ms (the whole trade at 200 ms: base too) ==")
    for v in ("c5n", "m0c3", "a100c3", "m0c4", "a100c4"):
        vv = f"{v}l200"
        say(f"{v} lat 200: 2025 {S(vv, '2025') or 0:+.0f} · 2026 {S(vv, '2026') or 0:+.0f}")
    open(f"{outdir}/extra.txt", "w").write("\n".join(rep) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
