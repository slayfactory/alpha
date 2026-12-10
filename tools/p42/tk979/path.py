#!/usr/bin/env python3
"""TK-979 critic review 3 R2: the price path of the read's trades against the DECISION print (no new outcome model, records only).

  path.py <out_dir> <path.md> [x_star $] [tk977 coin-days txt]

Per row (V2 primary, V1t at X* and at every X — one position per coin as in the read, cell P; the causal no-burst pool unfiltered):
slip = entry fill vs the decision print (bps, adverse > 0); gross of the fixed holds 2 s / 1 / 5 / 30 min after the fill (the first
exit-side aggressor print, vs the fill); «from the decision print» = slip + hold gross (≈ the exit-side price vs the decision print);
wait = the fill print time − (t0 + latency). Mean and median, per year. Entry variant: env TK979_ENT (read.py).
"""
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import read as R  # noqa: E402

HOLDS = ("2 s", "1 min", "5 min", "30 min")


def main(src, dst, x_star=12500.0, cd977="/data/tk979/tk977-cd.txt"):
    A, syms, _lost = R.load(src)
    sym_a = np.array(syms)
    excl = set()
    for ln in open(cd977).read().split():
        s, d_ = ln.split("/")
        excl.add((s, (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days))
    fresh = np.array([x not in excl for x in zip(sym_a[A["coin"]], A["day"])])
    yr = np.array([x[:4] for x in R.month_of(A["day"])])
    s_, nat = A["src"], A["natr"]
    xi = R.XS.index(x_star)
    hv = nat >= 1.0
    rows = [("V2 primary (approach)", R.one_pos(A, (s_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & hv & fresh, 0))]
    for j, X in enumerate(R.XS):
        rows.append((f"V1t taker burst X {X:,.0f} $" + (" (X*)" if j == xi else ""), R.one_pos(A, (s_ == 1) & (A["zx"] == j) & fresh, 0)))
    rows.append(("pool, causal no-burst (unfiltered)", (s_ == 2) & fresh & (A["dprev"][:, xi] > 10_000)))
    wait = A["t_e"] - (A["t0"] + int(R.ENTS[R.ENT].split()[1]))
    out = ["# TK-979 path table (critic review 3 R2; appendix, analyst's diagnostic — audit D1: the zero point of a trade is the fill) — records of `/data/tk979/out`, cell P selection, fresh coin-days\n",
           "| row | year | n | slip mean / median / p90 | wait to fill ms median / p90 | hold gross after the fill, mean (median): "
           + " · ".join(HOLDS) + " | from the decision print = «недостижимая цена» (slip + hold), mean (median): " + " · ".join(HOLDS) + " |",
           "|---|---|---|---|---|---|---|"]
    for nm, m in rows:
        for y in ("all", "2025", "2026"):
            mm = m & ((yr == y) if y != "all" else True)
            if not mm.any():
                continue
            sl = A["slip"][mm]
            fx = A["fix"][mm].astype(np.float64)
            tot = sl[:, None] + fx

            def mm_(x):
                x = x[np.isfinite(x)]
                return f"{x.mean():+.1f} ({np.median(x):+.1f})" if len(x) else "—"
            out.append(f"| {nm} | {y} | {int(mm.sum())} | {sl.mean():+.1f} / {np.median(sl):+.1f} / {np.percentile(sl, 90):+.1f} | "
                       f"{np.median(wait[mm]):.0f} / {np.percentile(wait[mm], 90):.0f} | "
                       + " · ".join(mm_(fx[:, i]) for i in range(4)) + " | " + " · ".join(mm_(tot[:, i]) for i in range(4)) + " |")
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], float(a[3]) if len(a) > 3 else 12500.0, *(a[4:5]))
