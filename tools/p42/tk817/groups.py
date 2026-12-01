"""TK-817: losing groups of R2 on development 01.01-30.06 (x3 = 1 500 $ position); terciles P&L-blind (quantiles of all dev trades)."""
import pandas as pd, numpy as np
f = pd.read_csv("/data/p42-tk817/feat.csv")
d = f[f.day < "2026-07-01"].copy()
d["liq"] = 750 / d.t1h * 100  # lot share of last-hour turnover, %
d["g"] = np.where(d.kind == "stop", "stop", np.where(d.net < 0, "loss", "win"))
print("dev n", len(d), "sum", round(d.net.sum(), 2))
print(d.groupby("g").net.agg(["count", "sum", "mean"]).round(2))
print(d.groupby("kind").net.agg(["count", "sum", "mean"]).round(2))
print("month", d.groupby(d.day.str[:7]).net.agg(["count", "sum"]).round(1).T)
feats = ["t24", "t1h", "t5m", "liq", "mv24", "rng1h", "rng4h", "app15", "app60", "btc24", "btc1h", "age_min", "n2000", "h2000_pm", "vol_m", "leg_pm", "casc_k", "hour"]
print("\nmedians by group")
print(d.groupby("g")[feats].median().round(3).T)
print("\nterciles (cut by quantiles of all dev trades): n / sum / avg / stops / stop$")
for c in feats + ["line"]:
    if c == "line":
        b = np.where(d.line_pm >= 0, "line", "noline")
    else:
        x = d[c]
        if x.nunique() < 4:
            b = x.astype(str)
        else:
            q = x.quantile([1/3, 2/3]).values
            b = np.where(x <= q[0], "T1<=%.3g" % q[0], np.where(x <= q[1], "T2<=%.3g" % q[1], "T3"))
    g = d.assign(b=b).groupby("b")
    t = pd.DataFrame({"n": g.net.count(), "sum": g.net.sum().round(1), "avg": g.net.mean().round(2),
        "stops": g.apply(lambda z: (z.kind == "stop").sum()), "stop$": g.apply(lambda z: z.net[z.kind == "stop"].sum()).round(0),
        "loss": g.apply(lambda z: (z.g == "loss").sum()), "loss$": g.apply(lambda z: z.net[z.g == "loss"].sum()).round(0)})
    print("--", c); print(t.to_string())
print("\nhour 4h buckets")
g = d.groupby(d.hour // 4 * 4).net; print(pd.DataFrame({"n": g.count(), "sum": g.sum().round(1), "avg": g.mean().round(2)}).T)
print("\nworst coins dev")
g = d.groupby("sym").net; t = pd.DataFrame({"n": g.count(), "sum": g.sum().round(1)}).sort_values("sum"); print(t.head(12).T)
print("coins n>=3 negative sum:", ((t.n >= 3) & (t["sum"] < 0)).sum(), "of", (t.n >= 3).sum())
print("\nstops dev:"); print(d[d.kind == "stop"][["day", "sym", "net", "t1h", "mv24", "rng1h", "app15", "btc24", "age_min", "leg_pm", "hour"]].round(2).to_string())
