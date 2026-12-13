#!/usr/bin/env python3
"""TK-1040 R1: the cell file of the S6 candidate dump = the stored control `x_e25_cn` (verbatim, byte gate G2) + `x_e25_k0` = the same key line with the night-skip filter keys removed
(`fa fo fv fu`): every candidate of the base cell before the night skip, no first-come cut (the reader's `fc` is a post-hoc flag), same exits. Protocol §6.2 S6, §1.4.
  python3 cells.py /data/tk1024/cells1024.txt > cells1040.txt        (stdlib only)
"""
import sys

lines = {ln.split()[0]: ln.rstrip("\n") for ln in open(sys.argv[1]) if ln.strip()}
base = lines["x_e25_cn"]
toks = base.split()
k0 = " ".join(t for t in toks[1:] if t.split("=")[0] not in ("fa", "fo", "fv", "fu"))
assert len(k0.split()) == len(toks) - 1 - 4, "expected exactly the 4 filter keys to drop"
print(base)
print(f"x_e25_k0 {k0}")
