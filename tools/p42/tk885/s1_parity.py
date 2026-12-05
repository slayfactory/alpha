#!/usr/bin/env python3
"""TK-885 gate: the engine's live S1 columns (`breakout tick --ftab @hot` -> <out>/ftab-live.csv: sym, sig_ms, n60, nc24, h3, m3, s1, zm) against the TK-881 table (`ftab_ctx.py`: sym, sig_ms, m3, rg3, ..., s1)
on the same candidates, cell by cell (m3 to 1e-9 relative: the python table prints 10 significant digits; s1 exact, an empty cell = an empty cell), and the sized line: the trades of the engine run (c5) with
net x zm against the same trades with net x (1.5 if the TK-881 s1 == 1). Exit 1 on any difference.

  python3 s1_parity.py <ftab-live.csv> <ctx csv> <c5 short-trades.csv (this run)> [<c5 short-trades.csv of TK-878: the trades must be the same rows>]
"""
import csv
import sys

SIZE = 1.5


def load(p):
    return {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(p))}


def num(x):
    return None if x in ("", None) else float(x)


def main(live, ctx, trades, ref=None):
    a, b = load(live), load(ctx)
    only_live = [k for k in a if k not in b]
    only_ctx = [k for k in b if k not in a]
    bad, nflag = [], 0
    for k in a:
        if k not in b:
            continue
        x, y = num(a[k]["m3"]), num(b[k]["m3"])
        if (x is None) != (y is None) or (x is not None and abs(x - y) > 1e-9 * max(1.0, abs(y))):
            bad.append((k, "m3", a[k]["m3"], b[k]["m3"]))
        if (a[k]["s1"] or "") != (b[k]["s1"] or ""):
            bad.append((k, "s1", a[k]["s1"], b[k]["s1"]))
        nflag += a[k]["s1"] == "1"
        if float(a[k]["zm"]) != (SIZE if b[k]["s1"] == "1" else 1.0):
            bad.append((k, "zm", a[k]["zm"], b[k]["s1"]))
    rows = list(csv.DictReader(open(trades)))
    tot = tot_ref = 0.0
    nsz = miss = 0
    for r in rows:
        k = (r["sym"], int(r["sig_ms"]))
        if k not in a or k not in b:
            miss += 1
            continue
        zm = float(a[k]["zm"])
        f = SIZE if b[k]["s1"] == "1" else 1.0
        tot += float(r["net"]) * zm
        tot_ref += float(r["net"]) * f
        nsz += zm != 1.0
    same = ""
    if ref:
        same = ", trades rows == TK-878 c5: " + str(open(trades, "rb").read() == open(ref, "rb").read())
    print(f"S1 parity: live rows {len(a)}, ctx rows {len(b)}, only in live {len(only_live)}, only in ctx {len(only_ctx)}, S1 flags {nflag}, differing cells {len(bad)}; "
          f"c5 trades {len(rows)} ({nsz} sized x{SIZE}, no key {miss}), sized net sum {tot:.6f} vs table {tot_ref:.6f}{same}")
    for x in bad[:20]:
        print("DIFF", x)
    return 1 if bad or only_live or only_ctx or miss or abs(tot - tot_ref) > 1e-9 else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:5]))
