#!/usr/bin/env python3
"""TK-846 (PS-1142 step 8): the candidate-filter table (`--ftab`) of each test window and the engine batch script.
One CSV per window: sym, sig_ms, rej, pick, pick5 (the engine reads only the columns the variants name: fa=rej fo=hi fv=0.5 rejects the (b) flagged candidates; fa=pick fo=lo fv=0.5 keeps the model's picks).
Key = (sym, sig_ms) as the engine keys it; two candidates of one coin on one tick (different levels) share a key: the table takes the row first in the engine's signal order (sig_ms, dist_e8, sym, level), the count is printed.
Rows of the warm days (T0 .. first owned day) get pick = 0 / pick5 = 0 (from the warm dump of warm_dump.sh) so that the (a') run trades nothing before the owned days; rej = 0 there.
  python3 engine.py <decisions.npz> <outdir>      -> <outdir>/ftab_<w>.csv, <outdir>/variants.txt, <outdir>/ftab_stats.json
"""
import json
import os
import sys

import numpy as np
import pandas as pd

OUT = "/data/p42-tk846"
WINS = ["m04", "m05", "m06", "wa", "wb", "wc", "n1"]


def build(dec_path, outdir):
    M = pd.read_pickle(f"{OUT}/meta.pkl")
    z = np.load(dec_path)
    M["rej"] = z["flag_b"].astype(int)
    M["pick"] = z["pick_a100"].astype(int)
    M["pick5"] = z["pick_a5"].astype(int)
    os.makedirs(outdir, exist_ok=True)
    stats = {}
    for w in WINS:
        m = M[M.win == w].sort_values(["sig_ms", "dist_e8", "sym", "level"], kind="stable")
        dups = m.duplicated(["sym", "sig_ms"], keep="first")
        # rows of the table = the first row of each key; for rej only base_pass rows carry a flag, the rest 0
        t = m[~dups][["sym", "sig_ms", "rej", "pick", "pick5"]].copy()
        wm = pd.read_csv(f"{OUT}/warm/{w}/x2/short-sigsx.csv", usecols=["sym", "sig_ms"]).drop_duplicates(["sym", "sig_ms"])
        wm = wm.merge(t[["sym", "sig_ms"]], on=["sym", "sig_ms"], how="left", indicator=True)
        wm = wm[wm._merge == "left_only"][["sym", "sig_ms"]].copy()
        wm["rej"], wm["pick"], wm["pick5"] = 0, 0, 0
        tab = pd.concat([t, wm], ignore_index=True)
        tab.to_csv(f"{outdir}/ftab_{w}.csv", index=False)
        # dup keys whose rows disagree on the value that matters
        d = m[m.duplicated(["sym", "sig_ms"], keep=False)]
        dis_pick = int((d.groupby(["sym", "sig_ms"]).pick.nunique() > 1).sum())
        dis_rej = int((d[d.base_pass == 1].groupby(["sym", "sig_ms"]).rej.nunique() > 1).sum())
        stats[w] = {"rows": int(len(m)), "table_rows": int(len(tab)), "owned_keys": int(len(t)), "warm_keys": int(len(wm)), "dup_rows_dropped": int(dups.sum()), "dup_keys_pick_disagree": dis_pick,
                    "dup_keys_rej_disagree": dis_rej, "picks": int(t.pick.sum()), "rej": int(t.rej.sum()), "picks5": int(t.pick5.sum())}
    json.dump(stats, open(f"{outdir}/ftab_stats.json", "w"), indent=1)
    R2 = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 lat=200 latx=200 ew=200"
    CB = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0 t1h=0 t24=0 fw=0 fx=0 ft=1 fc=1 color=1 lat=200 latx=200 ew=200"
    lines = []
    for xp in (2, 0):
        for p in ("", " p=1"):
            sfx = "_p1" if p else ""
            lines.append(f"r2_x{xp}{sfx} {R2} xp={xp}{p}")
            lines.append(f"b_x{xp}{sfx} {R2} xp={xp}{p} fa=rej fo=hi fv=0.5")
            lines.append(f"a_x{xp}{sfx} {CB} xp={xp}{p} fa=pick fo=lo fv=0.5")
    lines.append(f"a5_x2 {CB} xp=2 fa=pick5 fo=lo fv=0.5")
    open(f"{outdir}/variants.txt", "w").write("\n".join(lines) + "\n")
    return stats


if __name__ == "__main__":
    st = build(sys.argv[1], sys.argv[2])
    for w, s in st.items():
        print(w, s)
