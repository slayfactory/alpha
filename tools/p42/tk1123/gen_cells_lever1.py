#!/usr/bin/env python3
"""TK-1123 lever 1: the 23 frozen cells of the protocol (PS-1414, § 6) -> tools/p42/tk1123/cells-lever1.txt (one line per cell: `<name> <key=value ...>`).
Base line = tools/p42/tk985/cells3.txt line 1 (`x_e25_cn`, s=2.5, return line from the graph: rf 0.2, rk 1); only `s`, `t_low`/`t_high` and (arm C) `rf=0 rk=0` change.
Names of arms A / A' / B = the TK-1024 stored names (lib.name: `cn_s<S>_m1` stop alone, `cn_s<S>_m2` stop + far take x2) so the stored cells can be compared; arm C / C' = `l1c_...`."""
import pathlib

BASE_HEAD = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000"
BASE_TAIL = "fa=s0004 fo=hi fv=0.5 fu=1"


def sv(s):  # value as in cells3.txt: 2.5, 4.0, 10 / 12 (whole numbers >= 10 without .0)
    return f"{s:g}" if s >= 10 or s == 2.5 else f"{s:.1f}"


def scode(s):
    return f"{float(s):.1f}".replace(".", "p")


def line(name, s, take=False, ret=True):
    extra = ""
    if take:
        extra += " t_low=2 t_high=10"
    if not ret:
        extra += " rf=0 rk=0"
    return f"{name} {BASE_HEAD} s={sv(s)}{extra} {BASE_TAIL}"


cells = []
# arm A: the lever alone (return line ON as the base, no far take); 2.5 is the base cell itself
for s in (2.5, 3, 3.5, 4, 5, 6, 7, 8, 10, 12):
    cells.append(line("x_e25_cn" if s == 2.5 else f"cn_s{scode(s)}_m1", s))
# arm A': opposite direction, tighter
for s in (1.5, 2.0):
    cells.append(line(f"cn_s{scode(s)}_m1", s))
# arm B: the ledger pair (far take t_low 2 t_high 10)
for s in (2.5, 4, 6, 8, 10):
    cells.append(line(f"cn_s{scode(s)}_m2", s, take=True))
# arm C: return line OFF (rf=0 rk=0), no take
for s in (4, 6, 8, 10):
    cells.append(line(f"l1c_s{scode(s)}_rf0", s, ret=False))
# arm C': RET shape of TK-1110 (return line OFF + far take)
for s in (6, 10):
    cells.append(line(f"l1c_s{scode(s)}_rf0_m2", s, take=True, ret=False))
assert len(cells) == 23 and len({c.split()[0] for c in cells}) == 23
out = pathlib.Path(__file__).with_name("cells-lever1.txt")
out.write_text("\n".join(cells) + "\n", encoding="utf-8", newline="\n")
print(len(cells), "cells ->", out)
