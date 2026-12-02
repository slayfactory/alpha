#!/usr/bin/env python3
"""TK-832: sanity of new (sweep) trades - entry price against E (bps) and minutes from the return minute to the entry; per variant of regime E0, p=3."""
import sys

import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
from lib824 import L  # noqa: E402

for vid in ("x0_v1", "x0_v2", "x0_v3"):
    fr = []
    for w in L.WIN:
        tr = pd.read_csv(f"/data/p42-tk832/batch/{w}/{vid}/short-trades.csv")
        st = pd.read_csv(f"/data/p42-tk832/batch/{w}/{vid}/short-setup.csv", keep_default_na=False)
        sw = st[st.role == "sweep"][["sym", "sig_ms", "px_e8", "from_ms", "to_ms"]].astype({"px_e8": "int64", "from_ms": "int64", "to_ms": "int64"})
        x = tr.merge(sw, on=["sym", "sig_ms"])
        x["win"] = w
        fr.append(x)
    x = pd.concat(fr)
    x["bps"] = (x.entry_px_e8 - x.px_e8) / x.px_e8 * 1e4
    x["delay_min"] = (x.entry_ms - x.to_ms) / 60000
    x["net_usd"] = x.net * 3.0
    print(vid, len(x), "entry-E bps q10/50/90:", x.bps.quantile([.1, .5, .9]).round(1).tolist(), "delay min q10/50/90:", x.delay_min.quantile([.1, .5, .9]).round(1).tolist(),
          "share entered within 5 min of return:", round(float((x.delay_min <= 5).mean()), 2), "net by delay <=5 / >5:", round(float(x[x.delay_min <= 5].net_usd.sum()), 2), round(float(x[x.delay_min > 5].net_usd.sum()), 2))
