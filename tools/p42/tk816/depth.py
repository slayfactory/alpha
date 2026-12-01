"""TK-816 (descriptive, PS-1110 p.4): lot size vs Binance bookDepth band (+-0.2 %) at the order arrival, 25.09-13.11 (bookDepth coverage). Writes table depth_check."""
import datetime as dt, io, os, sqlite3, sys, zipfile
import numpy as np, pandas as pd
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import recon as R
con = sqlite3.connect("/data/p42-tk816/tk816.sqlite")
od = pd.read_sql("select * from orders", con)
od = od[(od.day >= "2026-09-25") & (od.day <= "2026-11-13")].copy()
rows, cache = [], {}
def snaps(sym, date):
    k = (sym, date)
    if k not in cache:
        zp = f"/data/p42-book/zip/{sym}/{sym}-bookDepth-{date}.zip"
        if not os.path.exists(zp):
            cache[k] = None
        else:
            with zipfile.ZipFile(zp) as zf:
                df = pd.read_csv(zf.open(zf.namelist()[0]))
            df["ts"] = pd.to_datetime(df["timestamp"]).astype("int64") // 10**6
            cache[k] = df[df.percentage.isin([-0.2, 0.2, -1.0, 1.0])]
    return cache[k]
for r in od.itertuples():
    base = R.base_ms(r.win)
    A = base + r.trig_ms + 200
    date = dt.datetime.fromtimestamp(A / 1000, dt.timezone.utc).date().isoformat()
    df = snaps(r.sym, date)
    if df is None:
        continue
    pct = -0.2 if r.sell else 0.2
    pct1 = -1.0 if r.sell else 1.0
    s = df[(df.percentage == pct) & (df.ts <= A)]
    s1 = df[(df.percentage == pct1) & (df.ts <= A)]
    if not len(s):
        continue
    rows.append(dict(win=r.win, sym=r.sym, otype=r.otype, sell=r.sell, q_usd=r.q_usd, depth02=float(s.iloc[-1]["notional"]), depth1=float(s1.iloc[-1]["notional"]) if len(s1) else np.nan, snap_age_s=(A - int(s.iloc[-1]["ts"])) / 1000, bps_B1=r.bps_B1, bps_A4=r.bps_A4))
df = pd.DataFrame(rows)
df["r02"] = df.q_usd / df.depth02
df.to_sql("depth_check", con, index=False, if_exists="replace")
print("orders in coverage", len(df), "of", len(od))
for ty, g in df.groupby("otype"):
    print(ty, len(g), "Q/depth(+-0.2%%) median %.4f p90 %.3f p99 %.3f; share > 1%%: %.1f%%, > 10%%: %.1f%%, > 100%%: %.1f%%" % (g.r02.median(), g.r02.quantile(.9), g.r02.quantile(.99), 100 * (g.r02 > .01).mean(), 100 * (g.r02 > .1).mean(), 100 * (g.r02 > 1).mean()))
print("all", len(df), "median depth(+-0.2%) $ %.0f, p10 %.0f, min %.0f" % (df.depth02.median(), df.depth02.quantile(.1), df.depth02.min()))
big = df[df.r02 > 0.1].sort_values("r02", ascending=False)
print(big.head(10)[["win", "sym", "otype", "q_usd", "depth02", "r02", "bps_A4"]].to_string(index=False))
