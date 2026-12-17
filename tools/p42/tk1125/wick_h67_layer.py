#!/usr/bin/env python3
"""TK-1125 H6 / H7: write the positions of H6 (rung rule on) or H7 (sized, 10 % share) as a RUN DIRECTORY the Trades-tab exporter reads (`wick_page_runs.run_fills`): fills.csv.gz (setting 4 as the headline of the other runs; `pos` = the counted size of a fill in $, 500 for H6),
windows.csv.gz (the windows of the same frozen entries), per-coin-last-2-months.csv (the per-coin $ the exporter reconciles to the cent: column `h6_usd` / `h7_usd`).
Exit kind: the stored `how` is 0 on every row, so the exit leg (maker at the live centre / taker at the end of the tape) is read from the net, as `wick_h3_layer.py`.
H6c (TK-1125, `wick_h6c.py`): the same fills as H6 with the per-coin rung rule NOT applied (the coin's own floor, every rung on = every setting-13 fill of the H6 run); per-coin $ column `h6c_usd` of the H6c tables.
Usage: python wick_h67_layer.py h6 <h6 out dir> <v3 kb dir> <run dir>  |  python wick_h67_layer.py h7 <h7 out dir> <v3 kb dir> <run dir>  |  python wick_h67_layer.py h6c <h6 out dir> <v3 kb dir> <run dir> <h6c kb dir>"""
import os
import sys

import numpy as np
import pandas as pd

MK, TK = 1.4, 3.5
POS = 500.0


def how_of(sd, p_in, p_out, net):
    """0 = the exit leg is a maker (the target), 3 = a taker (the end of the tape): the one whose fee reproduces the stored net."""
    gross = sd * (p_out - p_in) / p_in * 1e4
    return np.where(np.abs(gross - 2 * MK - net) <= np.abs(gross - MK - TK - net), 0, 3)


def h6(outd, v3kb, rund, rule=True, tabd=None, col="h6_usd"):
    H = pd.read_csv(f"{outd}/kb/h6-fills.csv.gz", float_precision="round_trip")
    H = (H[H.on] if rule else H).copy()
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": how_of(H.sd.to_numpy(), H.p_in.to_numpy(), H.p_out.to_numpy(), H.net.to_numpy()), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * POS / 1e4, "sym": H.sym, "k": 0, "pos": POS})
    t = pd.read_csv(f"{tabd or outd + '/kb'}/per-coin-last-2-months.csv")
    return f, t[["coin", col]] if col in t else t


def h6c(outd, v3kb, rund, tabd=None):
    """the same H6 fills, the rung rule not applied; the per-coin $ the exporter reconciles to = `h6c_usd` of the H6c tables (`coin` = the symbol there, as in the H6 table)."""
    return h6(outd, v3kb, rund, rule=False, tabd=tabd, col="h6c_usd")


def h7(outd, v3kb, rund):
    d = pd.read_csv(f"{outd}/h7-fills.csv.gz", float_precision="round_trip")
    d = d[d["h7_a10"] > 0].copy()
    f = pd.DataFrame({"coin": d.coin.astype(int), "D": d.D, "setting": 4, "vid": d.vid, "sd": d.sd, "rung": d.rung, "d_sig": d.d_sig, "t_in": d.t_in, "p_in": d.p_in, "t_out": d.t_out, "p_out": d.p_out,
                      "how": how_of(d.sd.to_numpy(), d.p_in.to_numpy(), d.p_out.to_numpy(), d.net.to_numpy()), "net": d.net, "level": d.level, "centre": d.centre, "usd": d.net * d["h7_a10"] / 1e4, "sym": d.sym, "k": d.k, "pos": d["h7_a10"]})
    t = pd.read_csv(f"{outd}/kb/per-coin-last-2-months.csv")
    t = t.rename(columns={"h7_a10_usd": "h7_usd"})
    return f, t[["coin", "h7_usd"]]


def main():
    which, outd, v3kb, rund = sys.argv[1:5]
    os.makedirs(rund, exist_ok=True)
    f, t = h6c(outd, v3kb, rund, sys.argv[5]) if which == "h6c" else (h6 if which == "h6" else h7)(outd, v3kb, rund)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(f"{v3kb}/windows.csv.gz").to_csv(f"{rund}/windows.csv.gz", index=False)
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(which, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


if __name__ == "__main__":
    main()
