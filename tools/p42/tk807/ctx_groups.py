"""TK-807 v1: aggregated groups (fall / flat / rise; very strong fall / very strong rise; abs-move, range, efficiency low / mid / high) — reaction + R2 trades by half.
srv, pandas. Reads tk807.sqlite (sig), writes table grp_all and prints a compact view. Groups merge the 7 fixed quantile buckets (B1-3 / B4 / B5-7, B1-2 / B6-7, B1-2 / B3-5 / B6-7)."""
import sqlite3
import numpy as np, pandas as pd

OUT = "/data/p42-tk807"
c = sqlite3.connect(f"{OUT}/tk807.sqlite")
s = pd.read_sql("select * from sig", c)
s["net240"] = s.mfe240n - s.mae240n
s["hit4"] = np.where(s.mae240.isna(), np.nan, (s.mae240 >= 4).astype(float))
SIGNED = [f"mv_{h}" for h in ("1h", "4h", "6h", "12h", "24h", "3d", "7d", "30d")] + ["dmk_24h", "dmk_7d"]
ABSAX = ["abs_7d", "abs_3d", "rng_7d", "rng_3d", "eff_7d", "eff_3d"]
G = {
    "S": {"strong fall B1-2": [0, 1], "fall B3": [2], "flat B4": [3], "rise B5": [4], "strong rise B6-7": [5, 6], "ANY fall B1-3": [0, 1, 2], "ANY rise B5-7": [4, 5, 6]},
    "A": {"low B1-2": [0, 1], "mid B3-5": [2, 3, 4], "high B6-7": [5, 6]},
}
rows = []
for ax in SIGNED + ABSAX:
    kind = "S" if ax in SIGNED else "A"
    for name, ids in G[kind].items():
        for half in ("H1", "H2"):
            g = s[(s.half == half) & s["b_" + ax].isin(ids)]
            t = g[g.net.notna()]
            w = t[t.grp == "win"]
            sm = t[t.grp == "small"]
            st = t[t.grp == "stop"]
            rows.append(dict(axis=ax, grp=name, half=half, n=len(g), ncd=g[["sym", "date"]].drop_duplicates().shape[0], hit4=g.hit4.mean() * 100,
                             med_mfe240_pct=g.mfe240.median(), med_mae240_pct=g.mae240.median(), med_net240n=g.net240.median(), natr_med=g.natr_pct.median(),
                             tr_n=len(t), tr_sum=t.net.sum(), tr_mean=t.net.mean() if len(t) else np.nan, win_n=len(w), win_avg=w.net.mean() if len(w) else np.nan,
                             small_n=len(sm), small_avg=sm.net.mean() if len(sm) else np.nan, stop_n=len(st), stop_sum=st.net.sum(),
                             stop_share=len(st) / len(t) * 100 if len(t) else np.nan, win_share=len(w) / len(t) * 100 if len(t) else np.nan,
                             rr_all=w.net.mean() / abs(t[t.net < 0].net.mean()) if len(w) and (t.net < 0).any() else np.nan))
gt = pd.DataFrame(rows)
gt.to_sql("grp_all", c, if_exists="replace", index=False)
c.commit()
gt.to_csv(f"{OUT}/report/grp_all.csv", index=False)
pd.set_option("display.width", 250)
pd.set_option("display.max_rows", 500)


def view(axes):
    x = gt[gt.axis.isin(axes)]
    h1 = x[x.half == "H1"].set_index(["axis", "grp"])
    h2 = x[x.half == "H2"].set_index(["axis", "grp"])
    o = pd.DataFrame({"n": h1.n.astype(str) + "/" + h2.n.astype(str), "hit4%": h1.hit4.round(0).astype(int).astype(str) + "/" + h2.hit4.round(0).astype(int).astype(str),
                      "tr n": h1.tr_n.astype(str) + "/" + h2.tr_n.astype(str), "Σ$": h1.tr_sum.round(0).astype(int).astype(str) + "/" + h2.tr_sum.round(0).astype(int).astype(str),
                      "mean$": h1.tr_mean.round(2).astype(str) + "/" + h2.tr_mean.round(2).astype(str),
                      "stops n": h1.stop_n.astype(str) + "/" + h2.stop_n.astype(str), "stop%tr": h1.stop_share.round(0).astype(int).astype(str) + "/" + h2.stop_share.round(0).astype(int).astype(str),
                      "avg win": h1.win_avg.round(1).astype(str) + "/" + h2.win_avg.round(1).astype(str), "small avg": h1.small_avg.round(2).astype(str) + "/" + h2.small_avg.round(2).astype(str),
                      "MFE240%": h1.med_mfe240_pct.round(1).astype(str) + "/" + h2.med_mfe240_pct.round(1).astype(str), "MAE240%": h1.med_mae240_pct.round(1).astype(str) + "/" + h2.med_mae240_pct.round(1).astype(str),
                      "natr%": h1.natr_med.round(2).astype(str) + "/" + h2.natr_med.round(2).astype(str)})
    print(o.to_string())


import sys
view(sys.argv[1].split(",") if len(sys.argv) > 1 else SIGNED + ABSAX)
