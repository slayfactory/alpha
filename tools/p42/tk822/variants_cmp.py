#!/usr/bin/env python3
"""TK-822 T4 / T5 (PS-1117): engine execution variants against the base R2 run - sum $, split into common / new / lost trades.

  variants_cmp.py <base-root> <variants-root> <id> [<id> ...]
Key of a trade = (window, sym, level, sig_ms). Money on the 1 500 $ position, periods by lot-1 entry day. Writes table
`variants` (env TK822_TABLE - another name) into /data/p42-tk822/tk822.sqlite.
"""
import json
import os
import sqlite3
import sys

import pandas as pd

sys.path.insert(0, __import__("os").path.dirname(__file__))
import lib822 as L

DB = "/data/p42-tk822/tk822.sqlite"
TABLE = os.environ.get("TK822_TABLE", "variants")
KEY = ["win", "sym", "level", "sig_ms"]


def main():
    base_root, var_root, ids = sys.argv[1], sys.argv[2], sys.argv[3:]
    base = L.load_trades(base_root, "r2")
    base["usd"] = base.net * L.MULT
    rows = []
    for vid in ids:
        v = L.load_trades(var_root, vid)
        v["usd"] = v.net * L.MULT
        lots2 = {}
        for w in L.WIN:
            m = json.load(open(f"{var_root}/{w}/{vid}/meta.json"))["short"]
            for k, x in m.items():
                if k.startswith(("lot2_", "entry_rej", "rej_")):
                    lots2[k] = [a + b for a, b in zip(lots2.get(k, [0] * len(x)), x)]
        for p, (lo, hi) in L.PERIODS.items():
            b, x = base[base.period == p], v[v.period == p]
            j = b[KEY + ["usd", "kind"]].merge(x[KEY + ["usd", "kind"]], on=KEY, how="outer", suffixes=("_b", "_v"), indicator=True)
            com, lost, new = j[j._merge == "both"], j[j._merge == "left_only"], j[j._merge == "right_only"]
            daily = L.daily_series(x.exit_date, x.usd, lo, hi)
            m = L.metrics(daily, x.usd.values)
            ci = L.block_boot_ci(daily.values)
            st = x[x.kind == "stop"]
            rows.append({
                "variant": vid, "period": p, "sum_usd": m["sum_usd"], "base_usd": float(b.usd.sum()), "delta_usd": m["sum_usd"] - float(b.usd.sum()),
                "ci95_lo": ci[0], "ci95_hi": ci[1], "n_trades": len(x), "n_base": len(b),
                "common_n": len(com), "d_common_usd": float((com.usd_v - com.usd_b).sum()),
                "lost_n": len(lost), "lost_usd": float(lost.usd_b.sum()), "new_n": len(new), "new_usd": float(new.usd_v.sum()),
                "d_cascade_usd": float(new.usd_v.sum() - lost.usd_b.sum()),
                "stops_n": len(st), "stops_usd": float(st.usd.sum()), "sharpe_day": m["sharpe_day"], "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"],
                "rehigh_longest_d": m["rehigh_longest_d"], "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"],
                "counters": json.dumps(lots2),
            })
    df = pd.DataFrame(rows)
    con = sqlite3.connect(DB)
    df.to_sql(TABLE, con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    print(df.drop(columns=["counters"]).round(2).to_string(index=False))
    for r in rows:
        if r["period"] == "A":
            print(r["variant"], r["counters"])


if __name__ == "__main__":
    main()
