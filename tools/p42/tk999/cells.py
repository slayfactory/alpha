#!/usr/bin/env python3
"""TK-999: the 32-cell list of the stuck-busy run = 8 stored `off` cells (the byte-equal gate) + 24 rule cells (`sk=60`, `sre` 0 / 1 / 2).

  python3 cells.py /data/tk985/code/cells3.txt > /data/tk999/cells999.txt        (srv; stdlib)

The stored lines are taken verbatim from the TK-985 part-3 cell file (same key strings, so `off` must reproduce the stored cells byte for byte);
a rule cell = the stored line + ` sk=60 sre=<0|1|2>` under the name `<cell>_sk` / `_sk1` / `_sk2`. The key `skf` stays at its default (busy flag required).
"""
import sys

OFF = ["x_e25_cn", "cn_s2p5_m2", "cn_s10p0_m1", "cn_s10p0_m2", "k5n_e25", "k5_s2p5_m2", "k5_s10p0_m1", "k5_s10p0_m2"]
RULE = [("_sk", 0), ("_sk1", 1), ("_sk2", 2)]


def main(src: str) -> None:
    lines = {ln.split()[0]: ln.rstrip("\n") for ln in open(src) if ln.strip()}
    for c in OFF:
        if c not in lines:
            sys.exit(f"cell {c} not in {src}")
    for c in OFF:
        print(lines[c])
        name, rest = lines[c].split(" ", 1)
        for suf, sre in RULE:
            print(f"{name}{suf} {rest} sk=60 sre={sre}")


if __name__ == "__main__":
    main(sys.argv[1])
