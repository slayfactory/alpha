#!/usr/bin/env python3
"""TK-824: prints stored tables for the card (no recomputation).

  python3 q.py <fwd|var|mech> [variant-substring ...]   forward / variants / mech rows (fwd adds 60- and 120-day detectable effect)
  python3 q.py trials                                   loads trials.tsv into table `trials` and prints it
"""
import sys

import pandas as pd

import lib824 as G

pd.set_option("display.width", 400, "display.max_columns", 80, "display.max_rows", 500, "display.float_format", "{:.2f}".format)
what, pat = sys.argv[1], sys.argv[2:]
if what == "trials":
    t = pd.read_csv("trials.tsv", sep="	", dtype=str, keep_default_na=False)
    G.put("trials", t)
    print(t.iloc[:, [0, 2, 3, 4]].to_string(index=False))
    sys.exit(0)
c = G.db()
t = pd.read_sql({"fwd": "select * from forward", "var": "select * from variants", "mech": "select * from mech"}[what], c)
if pat:
    t = t[t.variant.map(lambda v: any(p in v for p in pat))]
if what == "fwd":
    for h in (60, 120):
        for tag, z in (("a05", 1.645), ("holm2", 1.960)):
            t[f"mde{h}_{tag}"] = (z + 0.842) * t.sd_day_block / h ** 0.5
        t[f"pow{h}"] = t.apply(lambda r: G.power(abs(r.delta_day), r.sd_day_block, h, 1.960), axis=1)
    t = t[["variant", "days", "delta_sum", "delta_day", "sd_day_plain", "sd_day_block", "days_nonzero", "n80_a05_full", "n80_a05_2_full", "n80_a05_half",
           "mde60_a05", "mde60_holm2", "mde120_a05", "mde120_holm2", "pow60", "pow120", "power_365d", "delta_day_from_0107", "stops_n", "base_stops_n",
           "n_trades", "base_trades", "stop_usd_day_delta", "stop_sd_day_block", "n80_stop_a05_2"]]
elif what == "var":
    t = t[["variant", "period", "sum_usd", "ci_lo", "ci_hi", "pct_margin", "n_trades", "sharpe_day", "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail",
           "compound_pct", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd", "delta_usd", "d_lo", "d_hi", "p_two", "p_holm", "family", "d_mdd"]]
print(t.to_string(index=False))
