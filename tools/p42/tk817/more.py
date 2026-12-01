import pandas as pd, numpy as np, glob
f = pd.read_csv("feat.csv")
tr = pd.concat([pd.read_csv(p).assign(win=p.split("/")[-3]) for p in glob.glob("/data/p42-tk800/out-fix1/*/r2/short-trades.csv")])
f = f.merge(tr[["win","sym","sig_ms","gross","fees","takes"]], on=["win","sym","sig_ms"], how="left")
f["gross"] *= 3; f["fees"] *= 3
f["per"] = np.where(f.day < "2026-07-01", "dev", np.where(f.day < "2026-09-25", "c1", "c2"))
f["g"] = np.where(f.kind == "stop", "stop", np.where(f.net < 0, "loss", "win"))
d = f[f.per == "dev"]
L = d[d.g == "loss"]
print("small losers dev: n", len(L), "gross sum", L.gross.sum().round(1), "fees sum", L.fees.sum().round(1), "gross<0:", (L.gross < 0).sum(), "gross>=0:", (L.gross >= 0).sum())
print(L.kind.value_counts().to_dict(), "takes>0:", (L.takes > 0).sum())
print("all dev fees", d.fees.sum().round(1), "gross", d.gross.sum().round(1))
print("A4 by group", d.groupby("g").a4.sum().round(1).to_dict())
for c in ["t1h", "t24"]:
    q = d[c].quantile([1/3, 2/3]).values
    b = np.digitize(d[c], q)
    print(c, "A4 sum by tercile", d.groupby(b).a4.sum().round(1).to_dict(), "engine", d.groupby(b).net.sum().round(1).to_dict())
# per-period check of hour 16-24, rng1h T3, vol_m T3 by month (development only) and confirmations (description only, not selection)
for name, m in [("hour>=16", f.hour >= 16), ("rng1h>5.1", f.rng1h > 5.1), ("vol_m>903", f.vol_m > 903), ("age 29-82", (f.age_min > 29) & (f.age_min <= 82)), ("mv24<=4.85", f.mv24 <= 4.85)]:
    s = f[m]
    print(name, "dev", s[s.per=="dev"].net.agg(["count","sum"]).round(1).tolist(), "months", s[s.per=="dev"].groupby(s.day.str[:7]).net.sum().round(0).tolist())
