"""TK-817: noise of the tercile scan — shuffle net across dev trades, max |tercile sum - n*mean| over all feature cells."""
import pandas as pd, numpy as np
f = pd.read_csv("feat.csv"); d = f[f.day < "2026-07-01"].copy(); d["liq"] = 750 / d.t1h
feats = ["t24","t1h","t5m","liq","mv24","rng1h","rng4h","app15","app60","btc24","btc1h","age_min","n2000","h2000_pm","vol_m","leg_pm","hour"]
B = np.stack([np.digitize(d[c].fillna(d[c].median()), d[c].quantile([1/3,2/3]).values, right=True) for c in feats])
y = d.net.values; mu = y.mean()
def stat(v):
    return max(abs(v[b == k].sum() - (b == k).sum() * mu) for b in B for k in range(3))
obs = stat(y); rng = np.random.default_rng(817)
null = np.array([stat(rng.permutation(y)) for _ in range(2000)])
print("cells", len(feats) * 3, "observed max dev $", round(obs, 1), "null p50/p95", np.percentile(null, [50, 95]).round(1), "p", (null >= obs).mean())
print("sd net/trade", y.std().round(2), "rng1h T1 dev", round(y[B[5]==0].sum() - (B[5]==0).sum()*mu,1), "btc1h T2", round(y[B[10]==1].sum()-(B[10]==1).sum()*mu,1))
