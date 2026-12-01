#!/usr/bin/env python3
"""TK-824 step 2-3: which trades make the difference between a variant and R2 of the same execution regime.

  python3 mech.py       -> table `mech` (variant, period, group, n, base $, variant $, delta $) (+ print)

Trades are matched by (window, coin, level, signal minute). Groups: `<base kind> -> <variant kind>` for common trades,
`lost` (only in the base), `new` (only in the variant). Money: $ on the 1 500 $ position. History only (PS-1120).
"""
import os

import pandas as pd

import lib824 as G
import eval as E

K = ["win", "sym", "level", "sig_min"]


def main():
    names = [f"{r}_{i}" for i in E.IDEAS for r in "blp" if os.path.exists(E.src(f"{r}_{i}")("m01"))]
    base = {b: E.load(b) for b in E.BASE.values()}
    rows = []
    for v in names:
        b = base[E.BASE[v[0]]]
        t = E.load(v)
        m = b[K + ["period", "kind", "usd", "takes"]].merge(t[K + ["period", "kind", "usd", "takes"]], on=K, how="outer", suffixes=("_b", "_v"))
        m["period"] = m.period_b.fillna(m.period_v)
        m["group"] = m.kind_b.fillna("") + " -> " + m.kind_v.fillna("")
        m.loc[m.kind_v.isna(), "group"] = "lost"
        m.loc[m.kind_b.isna(), "group"] = "new"
        for (p, g), d in m.groupby(["period", "group"]):
            ub, uv = d.usd_b.fillna(0.0), d.usd_v.fillna(0.0)
            rows.append({"variant": v, "period": p, "group": g, "n": len(d), "base_usd": float(ub.sum()), "var_usd": float(uv.sum()),
                         "delta_usd": float((uv - ub).sum()), "up_n": int((uv - ub > 1e-9).sum()), "down_n": int((uv - ub < -1e-9).sum())})
    t = pd.DataFrame(rows)
    G.put("mech", t)
    pd.set_option("display.width", 250, "display.max_rows", 500, "display.float_format", "{:.2f}".format)
    print(t.to_string(index=False))


if __name__ == "__main__":
    main()
