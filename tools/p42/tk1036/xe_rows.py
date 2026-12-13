#!/usr/bin/env python3
"""TK-1036 producer cells C1 / C2a (protocol PS-1378 section 6.3; existing engine keys `x2 x2m=3 x2f=50` + the `P42_XE` rows, no new code).
Rows (cell, sym, sig_ms, t_ms; absolute ms; the engine adds its latency and places the add only while lot 1 is open; own exits of the add from its own entry):
  cell 1 (C1, the B1 event) = the first print >= L x 0.997 after the break (TK-1029 `t_in`), when it comes <= 15 min after the break (`t_break`);
  cell 2 (C2a on A1) / cell 3 (C2a on the base rt) = after the FIRST TAKE of the cell's own lot 0: running low m of the prints; the bounce = a print >= m x 1.005; then the running high h of the bounce;
      the fire = the first print <= h x 0.997; never in minus: the print must be below the lot's entry price (short in profit).
All prints <= the fire moment (causal). The first take = the first `take` fill of lot 0 in the cell's orders. Ticks: the proven store reader `collect.path` (tools/p42/tk1026).
Writes <out>/xe.csv and <out>/cells1036c.txt (2 controls + 4 cells).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python xe_rows.py <batch1/run> <retests.csv> <out dir>
"""
import csv
import os
import sys

import numpy as np

import collect as C
import lib as L

ROOT, RT, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
BOUNCE, TURN, W_MIN = 1.005, 0.003, 15
KEYS_ADD = "x2={c} x2m=3 x2f=50"


def c1_rows(rows):
    ev = {}
    for r in csv.DictReader(open(RT)):
        if r["t_in"] and r["t_break"] and int(r["t_in"]) - int(r["t_break"]) <= W_MIN * 60_000:
            ev[(r["w"], r["sym"], int(r["sig"]))] = int(r["t_in"])
    return [(1, r["sym"], r["sig"], ev[(r["w"], r["sym"], r["sig"])]) for r in rows if (r["w"], r["sym"], r["sig"]) in ev]


def c2a_rows(rows, cell):
    out, skipped = [], 0
    for r in rows:
        ft = [o[3] for o in r["orders"] if o[0] == 0 and o[1] == "take" and o[2] == "fill"]
        if not ft:
            continue
        a = min(ft)
        per = "2025" if r["mo"] < "2026" else "2026"
        t, p, okd = C.path(per, r["sym"], a, r["ext"] + 1)
        if len(t) == 0 or not C.full(okd, a, r["ext"] + 1):
            skipped += 1
            continue
        m, st, h, fire = int(p[0]), 0, 0, None
        for i in range(len(p)):
            x = int(p[i])
            if st == 0:
                m = min(m, x)
                if x * 1000 >= m * int(BOUNCE * 1000):
                    st, h = 1, x
            else:
                h = max(h, x)
                if x * 1000 <= h * int((1 - TURN) * 1000):
                    if x < r["ent_px"]:
                        fire = int(t[i])
                    break
        if fire is not None and fire < r["ext"]:
            out.append((cell, r["sym"], r["sig"], fire))
    return out, skipped


def main():
    os.makedirs(OUT, exist_ok=True)
    base, a1 = L.rows(ROOT, "x_e25_cn"), L.rows(ROOT, "a1_l1")
    r1 = c1_rows(base)
    r2, s2 = c2a_rows(a1, 2)
    r3, s3 = c2a_rows(base, 3)
    with open(f"{OUT}/xe.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for row in r1 + r2 + r3:
            f.write(",".join(str(x) for x in row) + "\n")
    cells = {ln.split()[0]: ln.rstrip("\n").split(" ", 1)[1] for ln in open("/data/tk1036/cells1036.txt") if ln.strip()}
    out = [f"x_e25_cn {cells['x_e25_cn']}", f"a1_l1 {cells['a1_l1']}"]
    for nm, src, c in (("c1_a1", "a1_l1", 1), ("c1_base", "x_e25_cn", 1), ("c2a_a1", "a1_l1", 2), ("c2a_base", "x_e25_cn", 3)):
        out.append(f"{nm} {cells[src]} " + KEYS_ADD.format(c=c))
    open(f"{OUT}/cells1036c.txt", "w").write("\n".join(out) + "\n")
    print(f"rows: C1 {len(r1)} of {len(base)} setups; C2a on A1 {len(r2)} (skipped {s2}); C2a on base {len(r3)} (skipped {s3}); the first-take trades: A1 {sum(1 for r in a1 if any(o[1] == 'take' for o in r['orders']))}")


if __name__ == "__main__":
    main()
