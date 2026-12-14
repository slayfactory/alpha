#!/usr/bin/env python3
"""TK-1055 cell lines (13 engine cells, protocol v2 table): job A = base + p10k6 / p10h0 (replication gates G1-a) + the share dial p05 / p20; job B = far stop 3 / 4 %; job C = take dose k 4 / 8 / 10 and the maker take at 30 NATR.
FAR(s) = `fp=<s> fza=-1 fzf=-1 fzs=<stop> fzt=1440`; the base key line is the one of TK-1053 / TK-1045 (x_e25_cn).

  python cells55.py <out dir>      -> cells_A.txt cells_B.txt cells_C.txt (one line per cell: name + engine key line)
"""
import os
import sys

BL = ("tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1")


def far(fp, stop=6):
    return f"fp={fp} fza=-1 fzf=-1 fzs={stop} fzt=1440"


def jobs():
    a = [("x_e25_cn", BL), ("p10k6", f"{BL} {far(10)} fz=0 xx=41"), ("p10h0", f"{BL} {far(10)} fz=0 xx=42"),
         ("p05k6", f"{BL} {far(5)} fz=0 xx=41"), ("p20k6", f"{BL} {far(20)} fz=0 xx=41"), ("p05h0", f"{BL} {far(5)} fz=0 xx=42"), ("p20h0", f"{BL} {far(20)} fz=0 xx=42")]
    b = [("p10k6s3", f"{BL} {far(10, 3)} fz=0 xx=41"), ("p10k6s4", f"{BL} {far(10, 4)} fz=0 xx=41")]
    c = [("p10k4", f"{BL} {far(10)} fz=0 xx=43"), ("p10k8", f"{BL} {far(10)} fz=0 xx=44"), ("p10k10", f"{BL} {far(10)} fz=0 xx=45"), ("p10n30", f"{BL} {far(10)} fz=30000 xx=42")]
    return dict(A=a, B=b, C=c)


if __name__ == "__main__":
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for j, cells in jobs().items():
        open(f"{out}/cells_{j}.txt", "w").write("".join(f"{n} {l}\n" for n, l in cells))
    print({j: [n for n, _ in c] for j, c in jobs().items()})
