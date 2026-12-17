#!/usr/bin/env python3
"""TK-1125 H1b: the markdown tables of the README from the csv files of `wick_h1b_agg.py` (per coin; no pooled sum, no average, no count over coins).
  python wick_h1b_tables.py <kb dir> > tables-body.md"""
import sys

import pandas as pd

NAMED = ("AGTUSDT", "AKEUSDT", "BRUSDT", "LYNUSDT", "UAIUSDT", "AINUSDT", "ICNTUSDT")


def md(df):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(str(v) for v in r.tolist()) + " |")
    return "\n".join(out)


def nd(n, u):
    return f"{int(n)} / {u:+.0f}" if n else "0 / 0"


def main(kb):
    print("## Per coin: base vs v2 vs H1 vs H1b (fills / $ per coin; entries by UTC date)\n")
    print("Columns: base = the stored base layer (5 known rungs, always armed, 600-s exit); v2 = rule a of the wick-only v2 headline row; H1 stored = H1 as in the H1 run (block reset at each window start; median reference); "
          "H1 = the same rule with the block carried across the windows of the coin; H1b = the under-water block + the pull at the coin's own p50 hold; H1b-age = H1b whose block also needs the oldest open position to be older than the coin's own p50 hold. "
          "A coin with a fill in none of the columns in the period is not listed.\n")
    for pn, title in (("month", "14.10 – 13.11.2026"), ("2months", "14.09 – 13.11.2026 (two months)")):
        T = pd.read_csv(f"{kb}/per-coin-{pn}.csv")
        T = T[(T[[c for c in T.columns if c.endswith("_fills")]].sum(axis=1) > 0)]
        R = pd.DataFrame({"coin": T["coin"].str.replace("USDT", "", regex=False), "base n / $": [nd(a, b) for a, b in zip(T["base_fills"], T["base_usd"])], "v2 n / $": [nd(a, b) for a, b in zip(T["v2_fills"], T["v2_usd"])],
                          "H1 stored n / $": [nd(a, b) for a, b in zip(T["h1s_fills"], T["h1s_usd"])], "H1 n / $": [nd(a, b) for a, b in zip(T["h1_fills"], T["h1_usd"])],
                          "H1b n / $": [nd(a, b) for a, b in zip(T["h1b_fills"], T["h1b_usd"])], "H1b-age n / $": [nd(a, b) for a, b in zip(T["h1bage_fills"], T["h1bage_usd"])],
                          "H1b − v2 $": T["h1b_minus_v2_usd"].map(lambda x: f"{x:+.0f}"), "H1b − H1 $": T["h1b_minus_h1_usd"].map(lambda x: f"{x:+.0f}"), "H1b-age − v2 $": T["h1bage_minus_v2_usd"].map(lambda x: f"{x:+.0f}")})
        print(f"### {title}\n")
        print(md(R))
        print()
    print("### The parts of H1b, per coin, two months (fills / $): pull at p50 hold only, under-water block only, both\n")
    T = pd.read_csv(f"{kb}/per-coin-2months.csv")
    T = T[(T[[c for c in T.columns if c.endswith("_fills")]].sum(axis=1) > 0)]
    R = pd.DataFrame({"coin": T["coin"].str.replace("USDT", "", regex=False), "v2 n / $": [nd(a, b) for a, b in zip(T["v2_fills"], T["v2_usd"])], "pull p50 only n / $": [nd(a, b) for a, b in zip(T["pull50_fills"], T["pull50_usd"])],
                      "block only n / $": [nd(a, b) for a, b in zip(T["blk_fills"], T["blk_usd"])], "H1b n / $": [nd(a, b) for a, b in zip(T["h1b_fills"], T["h1b_usd"])]})
    print(md(R))
    print()
    print("### What the under-water state can separate: the v2 fills of the named coins by the stack at their decision time (two months)\n")
    print("Under water = at the decision time (the fill time minus 4 ms) the coin has an open same-side position and the sum of the returns of the open same-side positions, marked to the last print before the decision, is negative (the v2 stack; the tape alive is not split out). "
          "'H1b not filled' = the same fill (coin, side, rung, entry time) is not taken by H1b; 'winning' = the v2 $ of the fill is positive.\n")
    S = pd.read_csv(f"{kb}/stack-state-2months.csv")
    S = S[S["coin"].isin(NAMED)]
    R = pd.DataFrame({"coin": S["coin"].str.replace("USDT", "", regex=False), "open stack under water": S["under_water_stack"].map({True: "yes", False: "no"}), "v2 n / $": [nd(a, b) for a, b in zip(S["v2_fills"], S["v2_usd"])],
                      "of them winning (v2 $ > 0)": S["v2_fills_winning"], "H1b not filled: n, v2 $": [f"{int(a)}, {b:+.0f}" for a, b in zip(S["h1b_not_filled"], S["v2_usd_on_h1b_not_filled"])], "not filled and winning": S["not_filled_winning"]})
    print(md(R))
    print()
    for pn, title in (("2months", "two months"), ("month", "14.10 – 13.11")):
        K = pd.read_csv(f"{kb}/classes-{pn}.csv")
        K = K[K["coin"].isin(NAMED)]
        R = pd.DataFrame({"coin": K["coin"].str.replace("USDT", "", regex=False), "burst life of the v2 fill": K["cls"], "v2 n / $": [nd(a, b) for a, b in zip(K["v2_fills"], K["v2_usd"])],
                          "H1 stored: n kept, v2 $ → H1 $": [f"{int(a)}, {b:+.0f} → {c:+.0f}" for a, b, c in zip(K["h1s_kept"], K["v2_usd_on_h1s_kept"], K["h1s_usd_on_kept"])], "H1 stored not filled: n, v2 $": [f"{int(a)}, {b:+.0f}" for a, b in zip(K["h1s_not_filled"], K["v2_usd_on_h1s_not_filled"])],
                          "H1b: n kept, v2 $ → H1b $": [f"{int(a)}, {b:+.0f} → {c:+.0f}" for a, b, c in zip(K["h1b_kept"], K["v2_usd_on_h1b_kept"], K["h1b_usd_on_kept"])], "H1b not filled: n, v2 $": [f"{int(a)}, {b:+.0f}" for a, b in zip(K["h1b_not_filled"], K["v2_usd_on_h1b_not_filled"])],
                          "H1b-age: n kept, v2 $ → $": [f"{int(a)}, {b:+.0f} → {c:+.0f}" for a, b, c in zip(K["h1bage_kept"], K["v2_usd_on_h1bage_kept"], K["h1bage_usd_on_kept"])], "H1b-age not filled: n, v2 $": [f"{int(a)}, {b:+.0f}" for a, b in zip(K["h1bage_not_filled"], K["v2_usd_on_h1bage_not_filled"])],
                          "pulled exits H1b / H1b-age": [f"{int(a)} / {int(b)}" for a, b in zip(K["h1b_pulled"], K["h1bage_pulled"])]})
        print(f"### The coins of the H1 reading (AGT, AKE, BR, LYN, UAI, AIN, ICNT) by the life of the burst of each v2 fill ({title})\n")
        print("fast = the tape faded within 30 s of the fill; mid = 30 s – 2 min; alive = still alive after 2 min or never faded in the tape. 'Kept' = the same fill (coin, side, rung, entry time) exists under the variant; 'v2 $ → H1b $' is its $ before and after.\n")
        print(md(R))
        print()


if __name__ == "__main__":
    main(sys.argv[1])
