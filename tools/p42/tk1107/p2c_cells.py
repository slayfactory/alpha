#!/usr/bin/env python3
"""TK-1107 wave 2C: the cell file of the P-SIG dump (one per window; stdlib only).

  python3 p2c_cells.py <cells3.txt> <window T0 yyyy-mm-dd> > cells_<w>.txt

Six cells; the two base key lines are read from the stored TK-985 cell file, never retyped:
  x_e25_cn  K0N + e   the stored base (byte gate against TK-1024)         k5n_e25  K5N + e (its `h3n` column makes the engine write n60 / nc24 / h3 per signal to ftab-live.csv)
  raw       the base signal config WITHOUT the activity gate (nc24 = 0) and WITHOUT the feature filter (fa / fo / fv / fu off): every phase-1 candidate of the pivot levels
  lxD / lxW / lxP   the same base keys with the level source D (yesterday high / low), W (last UTC week, lw = days to the first Monday from T0), P (volume-profile centre): R10 families.
                    Source levels need tf = 60 and no pivot-only keys (lm / lz / li / lr = 0); the filters nc24 / s0004 stay as in the base.
Every cell is dumped with P42_SIGSX (sigsx.csv: one row per phase-1 signal), the trades are the cell's own portfolio.
"""
import datetime as dt
import sys


def parse(line):
    d = {}
    for t in line.split()[1:]:
        k, v = t.split("=", 1)
        d[k] = v
    return d


def render(name, d):
    return name + " " + " ".join(f"{k}={v}" for k, v in d.items())


def main(cells3, t0):
    lines = {ln.split()[0]: ln.strip() for ln in open(cells3, encoding="utf-8") if ln.strip() and not ln.startswith("#")}
    base, k5n = parse(lines["x_e25_cn"]), parse(lines["k5n_e25"])
    lw = (7 - dt.date.fromisoformat(t0).weekday()) % 7
    out = [lines["x_e25_cn"], lines["k5n_e25"]]
    raw = dict(base)
    raw["nc24"] = "0"
    for k in ("fa", "fo", "fv", "fu"):
        raw.pop(k, None)
    out.append(render("raw", raw))
    src = dict(base)
    src.update(tf="60", lm="0", lz="0", li="0", lr="0")
    for name, lx in (("lxD", 1), ("lxW", 2), ("lxP", 3)):
        d = dict(src)
        d["lx"] = str(lx)
        if lx == 2:
            d["lw"] = str(lw)
        out.append(render(name, d))
    del k5n
    print("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
