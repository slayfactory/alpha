#!/usr/bin/env python3
"""TK-1125 H1: the markdown tables of the README from the csv files of `wick_h1_agg.py` (per coin; no pooled sum, no average).
  python wick_h1_tables.py <kb dir> > tables.md"""
import sys

import numpy as np
import pandas as pd

FOUR = ("AINUSDT", "UAIUSDT", "ICNTUSDT", "AGTUSDT")


def md(df):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(str(v) for v in r.tolist()) + " |")
    return "\n".join(out)


def nd(n, u):
    return f"{int(n)} / {u:+.0f}" if n else "0 / 0"


def main(kb):
    print("## Per coin: base vs v2 vs H1 (fills / $ per coin; entries by UTC date)\n")
    print("Columns: base = the stored base layer (5 known rungs, always armed, 600-s exit); v2 = rule a of the wick-only v2 headline row; H1 = (a) no re-arm until the fade + (b) pulled target; H1c = (a) opens only after the coin's own fade time + (b). A coin that has a fill in none of the four columns in the period is not listed.\n")
    for pn, title in (("month", "14.10 – 13.11.2026"), ("2months", "14.09 – 13.11.2026 (two months)")):
        T = pd.read_csv(f"{kb}/per-coin-{pn}.csv")
        T = T[(T[["base_fills", "v2_fills", "h1_fills", "h1c_fills"]].sum(axis=1) > 0)]
        R = pd.DataFrame({"coin": T["coin"].str.replace("USDT", "", regex=False), "base n / $": [nd(a, b) for a, b in zip(T["base_fills"], T["base_usd"])], "v2 n / $": [nd(a, b) for a, b in zip(T["v2_fills"], T["v2_usd"])],
                          "H1 n / $": [nd(a, b) for a, b in zip(T["h1_fills"], T["h1_usd"])], "H1c n / $": [nd(a, b) for a, b in zip(T["h1c_fills"], T["h1c_usd"])],
                          "H1 − v2 $": T["h1_minus_v2_usd"].map(lambda x: f"{x:+.0f}"), "H1c − v2 $": T["h1c_minus_v2_usd"].map(lambda x: f"{x:+.0f}")})
        print(f"### {title}\n")
        print(md(R))
        print()
    C = pd.read_csv(f"{kb}/counts-of-coins.csv")
    print("### Counts of coins (coins with a v2 or H1 fill; $ difference larger than half a cent)\n")
    print(md(C.T.reset_index().rename(columns={"index": "count", 0: "month", 1: "two months"})))
    print()
    for pn, title in (("2months", "two months"), ("month", "14.10 – 13.11")):
        K = pd.read_csv(f"{kb}/classes-{pn}.csv")
        K = K[K["coin"].isin(FOUR)]
        R = pd.DataFrame({"coin": K["coin"].str.replace("USDT", "", regex=False), "burst life of the v2 fill": K["cls"], "v2 fills / $": [nd(a, b) for a, b in zip(K["v2_fills"], K["v2_usd"])],
                          "H1 kept: n, v2 $ → H1 $": [f"{int(a)}, {b:+.0f} → {c:+.0f}" for a, b, c in zip(K["h1_kept"], K["v2_usd_on_kept"], K["h1_usd_on_kept"])], "H1 not filled: n, v2 $ lost or saved": [f"{int(a)}, {b:+.0f}" for a, b in zip(K["h1_blocked"], K["v2_usd_on_blocked"])],
                          "H1c kept: n, v2 $ → H1c $": [f"{int(a)}, {b:+.0f} → {c:+.0f}" for a, b, c in zip(K["h1c_kept"], K["v2_usd_on_h1c_kept"], K["h1c_usd_on_kept"])], "H1c not filled: n, v2 $": [f"{int(a)}, {b:+.0f}" for a, b in zip(K["h1c_blocked"], K["v2_usd_on_h1c_blocked"])],
                          "pulled exits H1 / H1c": [f"{int(a)} / {int(b)}" for a, b in zip(K["h1_pulled_exits"], K["h1c_pulled_exits"])]})
        print(f"### AIN / UAI / ICNT / AGT by the life of the burst of each v2 fill ({title})\n")
        print("fast = the tape faded within 30 s of the fill; mid = 30 s – 2 min; alive = still alive after 2 min or never faded in the tape. 'Kept' = the same fill (coin, side, rung, entry time) exists under the variant; 'v2 $ → H1 $' is its $ before and after.\n")
        print(md(R))
        print()
    E = pd.read_csv(f"{kb}/bursts-AIN-UAI-ICNT-AGT.csv")
    rows = []
    for (sym, sd), g in E.sort_values("t_in").groupby(["sym", "sd"]):
        gap = g["t_in"].diff().fillna(1e18) > 600_000
        for _, b in g.groupby(gap.cumsum()):
            rows.append(dict(coin=sym.replace("USDT", ""), side="buy" if sd > 0 else "sell", start_utc=b["t_in_utc"].iloc[0], fills=len(b), fade_s=f"{b['fade_ms'].min() / 1000:.0f}–{b['fade_ms'].max() / 1000:.0f}" if b["fade_ms"].notna().any() else "never",
                             v2_usd=round(b["v2_usd"].sum(), 1), h1_fills=int(b["h1_usd"].notna().sum()), h1_usd=round(b["h1_usd"].sum(), 1), h1c_fills=int(b["h1c_usd"].notna().sum()), h1c_usd=round(b["h1c_usd"].sum(), 1), month=bool(b["in_month"].any()), two_months=bool(b["in_2months"].any())))
    B = pd.DataFrame(rows).sort_values(["coin", "start_utc"])
    B.to_csv(f"{kb}/bursts-AIN-UAI-ICNT-AGT-grouped.csv", index=False)
    print("### The AIN / UAI / ICNT / AGT bursts that stayed alive more than 2 min (v2 fills of one side, gaps < 10 min = one burst; all days 12.12.2025 – 13.11.2026)\n")
    print("Each row = one burst: its v2 fills / $, and the $ of the SAME fills under H1 / H1c (a fill that is not filled counts 0 $ and is not in the 'filled' count).\n")
    B2 = B.copy()
    B2["v2 fills / $"] = [f"{n} / {u:+.0f}" for n, u in zip(B["fills"], B["v2_usd"])]
    B2["H1 filled / $"] = [f"{n} / {u:+.0f}" for n, u in zip(B["h1_fills"], B["h1_usd"])]
    B2["H1c filled / $"] = [f"{n} / {u:+.0f}" for n, u in zip(B["h1c_fills"], B["h1c_usd"])]
    B2["in"] = ["month" if m else ("2 months" if t else "earlier") for m, t in zip(B["month"], B["two_months"])]
    print(md(B2[["coin", "side", "start_utc", "fade_s", "v2 fills / $", "H1 filled / $", "H1c filled / $", "in"]]))
    print()


if __name__ == "__main__":
    main(sys.argv[1])
