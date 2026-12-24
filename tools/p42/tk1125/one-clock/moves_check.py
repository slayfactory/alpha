# Glue: TK-1125, the page's МПУ / МПП of every trade of every counting against the lot's own moves (`book stop-news`'s mended `mfe_bps` /
# `mae_bps`, cell 3404 of grid 0), the trade's costs taken out; off = over 2 cents. Exit 3 when any trade is off.
#   /data/tk592/venv/bin/python moves_check.py <index.json> <stop-news fills.tsv of grid 0>
import json
import sys

import pandas as pd

j = json.load(open(sys.argv[1], encoding="utf-8"))
F = pd.read_csv(sys.argv[2], sep="\t", float_precision="round_trip", na_values=["-"]).query("cell == 3404")
own = {(r.coin, 1 if r.sd > 0 else 0, int(r.t_in_ms)): r for r in F.itertuples()}
T = {r[0]: dict(zip(j["cols"], r)) for r in j["trades"]}
bad = 0
for k, rows in j["pairs"]["rows"].items():
    n = off = best = worst = late = 0
    for row in rows:
        x = dict(zip(j["pairs"]["cols"], row))
        t = T[x["i"]]
        r = own[(t["sym"], t["lg"], int(t["entry_ms"]))]
        sd = 1 if t["lg"] else -1
        fees = sd * (x["exit_px"] - t["entry_px"]) / t["entry_px"] * x["size"] - x["pnl"]
        db = abs(x["mfe"] - (r.mfe_bps * x["size"] / 1e4 - fees))
        dw = abs(x["mae"] - (r.mae_bps * x["size"] / 1e4 - fees))
        n += 1
        best += db > 0.02
        worst += dw > 0.02
        off += db > 0.02 or dw > 0.02
        late += int(t["exit_ms"]) != int(r.t_out_ms)
    bad += off
    print(f"{k}: trades {n}, off the lot's own moves by over 2 cents {off} (best {best}, worst {worst}), exit time unlike the lot's {late}")
sys.exit(3 if bad else 0)
