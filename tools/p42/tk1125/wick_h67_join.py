#!/usr/bin/env python3
"""TK-1125 H6 / H7: the per-coin comparison of every variant side by side (the brief's table): base, v2, H6 (rung rule on), v2r (v2 recounted under the H7 size rule), H7 (sized), fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026.
No pooled sum, no average: one row a coin; a coin with no fill in a variant has 0 / +0. Usage: python wick_h67_join.py <h6 kb dir> <h7 kb dir> <out dir>"""
import os
import sys

import pandas as pd

PERIODS = ("last-month", "last-2-months")


def main():
    h6d, h7d, outd = sys.argv[1:4]
    os.makedirs(outd, exist_ok=True)
    for per in PERIODS:
        a = pd.read_csv(f"{h6d}/per-coin-{per}.csv")[["coin", "base_fills", "base_usd", "v2_fills", "v2_usd", "v10_fills", "v10_usd", "h6all_fills", "h6all_usd", "h6_fills", "h6_usd", "h6_worst"]]
        b = pd.read_csv(f"{h7d}/per-coin-{per}.csv")[["coin", "base_fills", "base_usd", "v2_fills", "v2_usd", "v2r_a10_fills", "v2r_a10_usd", "h7_a10_fills", "h7_a10_usd", "h7_a10_worst", "h7_a10_size_med", "P_med"]]
        m = a.merge(b, on="coin", how="outer", suffixes=("", "_h7side"))
        for c in ("base_fills", "base_usd", "v2_fills", "v2_usd"):                      # the two sides read the same v3 kb: the columns must agree where both have the coin
            x, y = m[c], m[c + "_h7side"]
            ok = x.isna() | y.isna() | ((x - y).abs() < 1e-6)
            assert ok.all(), (per, c, m.loc[~ok, ["coin", c, c + "_h7side"]].head())
            m[c] = x.fillna(y)
        m = m.drop(columns=[c for c in m.columns if c.endswith("_h7side")])
        num = [c for c in m.columns if c not in ("coin", "h7_a10_size_med", "P_med")]
        m[num] = m[num].fillna(0)
        m = m.rename(columns={"v2r_a10_fills": "v2r_fills", "v2r_a10_usd": "v2r_usd", "h7_a10_fills": "h7_fills", "h7_a10_usd": "h7_usd", "h7_a10_worst": "h7_worst", "h7_a10_size_med": "h7_size_med"})
        m = m.sort_values("v2_usd", ascending=False)
        m.to_csv(f"{outd}/per-coin-compare-{per}.csv", index=False)
        with open(f"{outd}/per-coin-compare-{per}.md", "w", encoding="utf-8") as fh:
            cols = ["coin", "base_fills", "base_usd", "v2_fills", "v2_usd", "h6_fills", "h6_usd", "v2r_fills", "v2r_usd", "h7_fills", "h7_usd", "h7_size_med"]
            fh.write(f"### {per}: base | v2 | H6 | v2 recounted (H7 rule) | H7 - fills and $ per coin (entries UTC, no pooled sum)\n\n| " + " | ".join(cols) + " |\n|" + "---|" * len(cols) + "\n")
            for _, r in m.iterrows():
                if all(r[c] == 0 for c in ("base_fills", "v2_fills", "h6_fills", "v2r_fills", "h7_fills")):
                    continue
                fh.write("| " + " | ".join([str(r["coin"])] + [("-" if pd.isna(r[c]) else (f"{r[c]:.0f}" if c.endswith("fills") or c == "h7_size_med" else f"{r[c]:+.0f}")) for c in cols[1:]]) + " |\n")
        print(per, len(m), "coins")


if __name__ == "__main__":
    main()
