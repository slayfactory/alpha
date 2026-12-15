#!/usr/bin/env python3
"""TK-1108 part B: N entry-config variant lines for the batch bench (signal keys nc24 / e and the feature filter fa / fo / fv / fu over the K0N entry of the grid engine).
   python3 batch_cfgs.py <N: 2|8|32> > variants.txt
N = 2 is the pair of the lead's tables (night `s0004`, hot-or-night `h3n`); 8 = nc24 x e x filter; 32 = nc24 x e x filter (4 filters, one of them `fu = 0`)."""
import sys

BASE = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 s=2.5"
FILTERS = {  # name -> keys
    "none": "",
    "night": "fa=s0004 fo=hi fv=0.5 fu=1",
    "hot": "fa=h3n fo=hi fv=0.5 fu=1",
    "nightfu0": "fa=s0004 fo=hi fv=0.5 fu=0",
}


def line(nc24: int, e: str, f: str) -> str:
    ident = f"c{nc24 // 1000}k_e{e.replace('.', '')}_{f}"
    return f"{ident} {BASE} e={e} nc24={nc24} {FILTERS[f]}".rstrip()


def main() -> None:
    n = int(sys.argv[1])
    if n == 2:
        print(f"x_e25_cn {BASE} e=0.25 nc24=190000 {FILTERS['night']}")
        print(f"k5n_e25 {BASE} e=0.25 nc24=190000 {FILTERS['hot']}")
        return
    if n == 8:
        axes = [(nc, e, f) for nc in (190000, 300000) for e in ("0.25", "0.3") for f in ("night", "hot")]
    elif n == 32:
        axes = [(nc, e, f) for nc in (100000, 190000, 300000, 450000) for e in ("0.2", "0.25") for f in ("none", "night", "hot", "nightfu0")]
    else:
        sys.exit("N: 2, 8 or 32")
    for nc, e, f in axes:
        print(line(nc, e, f))


main()
