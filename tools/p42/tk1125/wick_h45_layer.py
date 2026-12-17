#!/usr/bin/env python3
"""TK-1125 H4 / H5: write the positions of a run as the RUN DIRECTORY the wick page / the Trades-tab exporter read (`wick_page_runs.run_fills`): fills.csv.gz (setting 4, the headline of the other runs), windows.csv.gz (the v3 windows of the same
frozen entries) and per-coin-last-2-months.csv (the per-coin $ the exporter reconciles to the cent, column `h4_usd` / `h5_usd`). A position is given by its ENTRY (t_in / p_in: the touch or the virtual taker entry) and its EXIT (t_out / p_out,
`how` 0 = a maker at the target, 3 = the end of the tape); `net` in bps after fees, `usd` = net x 500 / 1e4 (as `wick_h3_layer.py`)."""
import os

import pandas as pd

COLS = ["coin", "D", "setting", "vid", "sd", "rung", "d_sig", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "usd", "sym", "k"]


def write_layer(fills, v3kb, outd, col, per_coin):
    """fills: DataFrame with COLS (setting forced to 4); per_coin: DataFrame with a column `coin` (symbol) and `col` = the per-coin $ of the last two months."""
    os.makedirs(outd, exist_ok=True)
    f = fills.copy()
    f["setting"] = 4
    f["coin"] = f["coin"].astype(int)
    f[COLS].sort_values(["coin", "t_in"]).to_csv(f"{outd}/fills.csv.gz", index=False)
    pd.read_csv(f"{v3kb}/windows.csv.gz").to_csv(f"{outd}/windows.csv.gz", index=False)
    per_coin.to_csv(f"{outd}/per-coin-last-2-months.csv", index=False)
    return len(f), int(f.sym.nunique())
