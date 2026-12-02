#!/usr/bin/env python3
"""TK-827 (PS-1124 "mechanism next to the outcome", item B1): takes moved to a round number by `rnt`, engine mode.

A take is "moved" when the same (win, sym, sig_ms, lot, role) take order has another placed price in b_v1 than in b_v0 (short-orders.csv, event place).
Money: lots that own >= 1 moved take - sum of lot $ in b_v1 vs the same lots in b_v0 (short-lots.csv, net1 / net2 x 3). Entry day inside the window, periods A / B.
Output: sqlite table ps1124_mech_rnt (period, takes_moved, takes_filled_v1, lots, usd_v1, usd_v0, diff_usd) in /data/p42-tk827/tk827.sqlite. Run on srv after the batch (needs --keep-orders).
  python3 mech_rnt.py [batch-root] [variant-id, default b_v1]
"""
import os
import sys

import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
import lib824 as G  # noqa: E402
from lib824 import L  # noqa: E402

D = L.D
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk827/batch"
VID = sys.argv[2] if len(sys.argv) > 2 else "b_v1"
BASE = "b_v0"
DB = "/data/p42-tk827/tk827.sqlite"


def lots_usd(w, vid):
    """(sym, sig_ms, lot 0/1) -> $ of the lot; lot index as in short-orders.csv (0 = first, 1 = second)."""
    lt = pd.read_csv(f"{ROOT}/{w}/{vid}/short-lots.csv", keep_default_na=False)
    a = lt[["sym", "sig_ms", "net1"]].rename(columns={"net1": "net"})
    a["lot"] = 0
    b = lt[lt.lot2 == 1][["sym", "sig_ms", "net2"]].rename(columns={"net2": "net"})
    b["lot"] = 1
    x = pd.concat([a, b], ignore_index=True)
    x["usd"] = x.net * G.MULT
    return x[["sym", "sig_ms", "lot", "usd"]]


def main():
    rows = []
    for w, (t0, lo, hi, _) in L.WIN.items():
        k = ["sym", "sig_ms", "lot", "role"]
        o = {}
        for vid in (VID, BASE):
            p = f"{ROOT}/{w}/{vid}/short-orders.csv"
            if not os.path.exists(p):
                raise SystemExit(f"missing {p} (the batch must run with keep)")
            o[vid] = pd.read_csv(p, keep_default_na=False)
        pl = {vid: x[(x.event == "place") & x.role.str.startswith("take")].drop_duplicates(k, keep="first")[k + ["px_e8"]] for vid, x in o.items()}
        j = pl[VID].merge(pl[BASE], on=k, how="inner", suffixes=("", "_b"))
        mv = j[j.px_e8 != j.px_e8_b][k]
        fl = o[VID][(o[VID].event == "fill") & o[VID].role.str.startswith("take")][k].drop_duplicates()
        mvf = mv.merge(fl, on=k, how="inner")
        lots = mv[["sym", "sig_ms", "lot"]].drop_duplicates()
        tr = pd.read_csv(f"{ROOT}/{w}/{VID}/short-trades.csv")
        tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
        own = tr[(tr.day >= D.fromisoformat(lo)) & (tr.day <= D.fromisoformat(hi))][["sym", "sig_ms", "day"]]
        own["period"] = own.day.map(L.period_of)
        a, b = lots_usd(w, VID), lots_usd(w, BASE)
        x = lots.merge(own, on=["sym", "sig_ms"]).merge(a, on=["sym", "sig_ms", "lot"], how="left").merge(b, on=["sym", "sig_ms", "lot"], how="left", suffixes=("_v1", "_v0"))
        x["usd_v1"] = x.usd_v1.fillna(0.0)
        x["usd_v0"] = x.usd_v0.fillna(0.0)
        mvo = mv.merge(own, on=["sym", "sig_ms"])
        mvfo = mvf.merge(own, on=["sym", "sig_ms"])
        for p in ("A", "B"):
            xs = x[x.period == p]
            rows.append({"win": w, "period": p, "takes_moved": int((mvo.period == p).sum()), "takes_filled_v1": int((mvfo.period == p).sum()),
                         "lots": len(xs), "usd_v1": float(xs.usd_v1.sum()), "usd_v0": float(xs.usd_v0.sum())})
    r = pd.DataFrame(rows)
    g = r.groupby("period")[["takes_moved", "takes_filled_v1", "lots", "usd_v1", "usd_v0"]].sum().reset_index()
    g["diff_usd"] = g.usd_v1 - g.usd_v0
    G.put("ps1124_mech_rnt", g, DB)
    pd.set_option("display.width", 200, "display.float_format", "{:.2f}".format)
    print(g.to_string(index=False))


if __name__ == "__main__":
    main()
