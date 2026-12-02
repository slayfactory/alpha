#!/usr/bin/env python3
"""TK-828 / PS-1141 T6: does s_hat of the ready TK-671 fit order the base's own rows (meta_base_pass = 1)? Table t6 -> tk828.sqlite."""
import sqlite3

import numpy as np
import pandas as pd

W, ROOT, DAY, START, NDAYS = "/data/p42-tk671", "/data/p42-tk828", 86_400_000, 1785542400000, 105


def rank(a):
    return pd.Series(a).rank().to_numpy()


def stat(df):
    """Weighted mean of within-month Spearman; upper half minus lower half of y_net by s_hat (median within the month)."""
    num = den = 0.0
    up, lo = [], []
    for _, g in df.groupby("month"):
        if len(g) < 10:
            continue
        s, y = g["s_hat"].to_numpy(float), g["y_net"].to_numpy(float)
        rs, ry = rank(s), rank(y)
        rs -= rs.mean()
        ry -= ry.mean()
        d = np.sqrt((rs * rs).sum() * (ry * ry).sum())
        if d > 0:
            num += len(g) * float((rs * ry).sum() / d)
            den += len(g)
        med = np.median(s)
        up.append(y[s >= med])
        lo.append(y[s < med])
    rho = num / den if den else np.nan
    u, l = np.concatenate(up), np.concatenate(lo)
    return rho, float(u.mean() - l.mean()), len(u), len(l), float(u.mean()), float(l.mean())


rows = []
rng = np.random.default_rng(828)
nb, block = 20000, 5
starts = rng.integers(0, NDAYS, size=(nb, NDAYS // block))
for side in ("long", "short"):
    d = pd.read_parquet("%s/data/%s.parquet.pre-f12" % (W, side), columns=["win", "row_id", "meta_abs_ms", "meta_base_pass", "y_has", "y_net"])
    d["win"] = d["win"].astype(str)
    p = pd.read_parquet("%s/fit/%s/pred.parquet" % (W, side), columns=["win", "row_id", "month", "s_hat"])
    p["win"] = p["win"].astype(str)
    m = p.merge(d, on=["win", "row_id"], how="inner")
    m = m[m["y_has"].fillna(False).astype(bool) & (m["meta_base_pass"].fillna(0).astype(float) > 0.5) & np.isfinite(m["y_net"].astype(float))].copy()
    m["day"] = ((m["meta_abs_ms"] - START) // DAY).astype(int)
    rho, dm, nu, nl, mu, ml = stat(m)
    byday = {k: g for k, g in m.groupby("day")}
    br, bd = [], []
    for b in range(2000):                      # 2 000 of the 20 000 index sets: the statistic is recomputed per resample (pandas), kept to ~1 min
        days = ((starts[b][:, None] + np.arange(block)[None, :]) % NDAYS).ravel()
        parts = [byday[x] for x in days if x in byday]
        if not parts:
            continue
        r, dd, *_ = stat(pd.concat(parts, ignore_index=True))
        br.append(r)
        bd.append(dd)
    br, bd = np.asarray(br), np.asarray(bd)
    p2 = lambda a: float(2 * min((a <= 0).mean(), (a >= 0).mean()))
    rows.append(dict(side=side, base_rows=int(len(m)), days_with_rows=int(m["day"].nunique()), rho=rho, rho_lo=float(np.nanpercentile(br, 2.5)), rho_hi=float(np.nanpercentile(br, 97.5)), p2_rho=p2(br[~np.isnan(br)]),
                     upper_minus_lower_usd=dm, d_lo=float(np.percentile(bd, 2.5)), d_hi=float(np.percentile(bd, 97.5)), p2_d=p2(bd), n_upper=nu, n_lower=nl, mean_upper=mu, mean_lower=ml, sum_y=float(m["y_net"].sum()), nboot=len(br)))
df = pd.DataFrame(rows)
db = sqlite3.connect(ROOT + "/tk828.sqlite")
df.to_sql("t6", db, if_exists="replace", index=False)
db.commit()
print(df.T.to_string(float_format=lambda x: "%.4f" % x))
