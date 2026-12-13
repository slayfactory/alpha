#!/usr/bin/env python3
"""TK-1044 cell lines of the engine passes (protocol section 6.3, section 16 items 1 and 3). One source for the base keys: line 1 of tools/p42/tk985/cells3.txt (`x_e25_cn`, no `sw*` key).
  python mkcells44.py bt <out cells file>                       -> the BT pass: control, g0_xk9, the comparator without e2, BT0, BT1, BT2, BT-D1, BTg1
  python mkcells44.py xk <out cells file> <name:cell> ...       -> the skip-confirm pass: control, g0_xk9 and one `xk=<cell>` line per name:cell
  python mkcells44.py btd2 <out cells file>                     -> control, g0_xk9, comparator, BT-D2 (xe=6)
`xe` cells exclude `e2`, so every BT line is the base line with e2=0 (the comparator is the same line without the xe keys)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "tk985", "cells3.txt")
if not os.path.exists(SRC):
    SRC = os.path.join(HERE, "cells3.txt")            # srv copy
base = open(SRC).readline().strip().split(" ", 1)
assert base[0] == "x_e25_cn" and "e2=0.05" in base[1] and " sw" not in " " + base[1], base
B = base[1]
NAE = B.replace("e2=0.05", "e2=0")
head = [("x_e25_cn", B), ("g0_xk9", B + " xk=9")]
if __name__ == "__main__":
    mode, out = sys.argv[1], sys.argv[2]
    if mode == "bt":
        L = head + [("cmp_e20", NAE), ("bt0", NAE + " xe=1 xea=1"), ("bt1", NAE + " xe=2 xea=1"), ("bt2", NAE + " xe=3 xea=1"), ("btd1", NAE + " xe=4 xea=1"), ("btg1", NAE + " xe=5")]
    elif mode == "btd2":
        L = head + [("cmp_e20", NAE), ("btd2", NAE + " xe=6 xea=1")]
    else:
        L = head + [(f"xk_{n.split(':')[0]}", f"{B} xk={n.split(':')[1]}") for n in sys.argv[3:]]
    assert not any(" sw" in " " + v for _, v in L)
    open(out, "w", newline="\n").write("\n".join(f"{n} {v}" for n, v in L) + "\n")
    print(len(L), "cells ->", out)
