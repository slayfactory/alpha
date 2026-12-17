#!/usr/bin/env python3
"""TK-1125 H3: write the H3 positions as a RUN DIRECTORY the wick page / the Trades-tab exporter read (`wick_page_runs.run_fills`): fills.csv.gz (the entered H3 positions, setting 4 as the v2 headline of the other runs),
windows.csv.gz (the v3 windows of the same frozen entries), per-coin-last-2-months.csv (the per-coin $ the exporter reconciles to the cent, column `h3_usd`).
Entry = the touch fill or the virtual taker entry (t_e / p_e); exit = the v2 exit (maker at the live centre / end of the tape) or the profile target (maker, `how` 0). Usage: python wick_h3_layer.py <h3 out dir> <v3 kb dir> <run dir>"""
import os
import sys

import numpy as np
import pandas as pd

MK = 1.4


def main():
    h3d, v3kb, outd = sys.argv[1:4]
    os.makedirs(outd, exist_ok=True)
    d = pd.read_csv(f"{h3d}/h3-fills.csv.gz", float_precision="round_trip")
    d = d[d.taken].copy()
    virt = d["mode"] > 0
    f = pd.DataFrame({"coin": d.coin.astype(int), "D": d.D, "setting": 4, "vid": d.vid, "sd": d.sd, "rung": d.rung, "d_sig": d.d_sig,
                      "t_in": np.where(virt, d.t_e, d.t_in), "p_in": np.where(virt, d.p_e, d.p_in), "t_out": d.t_x, "p_out": d.p_x,
                      "how": np.where(d.fee_x == MK, 0, 3), "net": d.net_h3, "level": np.where(virt, d.p_e, d.level), "centre": d.centre, "usd": d.net_h3 * 500.0 / 1e4,
                      "sym": d.sym, "k": d.k})
    f.to_csv(f"{outd}/fills.csv.gz", index=False)
    w = pd.read_csv(f"{v3kb}/windows.csv.gz")
    w.to_csv(f"{outd}/windows.csv.gz", index=False)
    t = pd.read_csv(f"{h3d}/kb/per-coin-last-2-months.csv")
    t.to_csv(f"{outd}/per-coin-last-2-months.csv", index=False)
    print("layer fills", len(f), "coins", f.sym.nunique())


if __name__ == "__main__":
    main()
