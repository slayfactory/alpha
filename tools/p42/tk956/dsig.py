#!/usr/bin/env python3
"""TK-956 amendment 9 check: price (last trade <= signal) vs L at the K5N signal, from the setstore; no outcome."""
import sys
sys.path.insert(0, "/data/tk956/code/tk956")
import pack, os, csv, numpy as np
rows = list(csv.DictReader(open("/data/tk956/set/setups.csv")))
out = []
for r in rows:
    p = "/data/tk956/setstore/%s/%s.t956" % (r["sym"], r["day"])
    if not os.path.exists(p):
        continue
    m, c = pack.read(p, only=["tr_t", "tr_k"])
    t = c["tr_t"]; k = c["tr_k"] + int(m["k0"]); sig = int(r["sig_abs"]); L = int(r["L_e8"]) / 1e8 / float(m["tick"])
    i = np.searchsorted(t, sig, side="right") - 1
    if i < 0:
        continue
    d = (k[i] - L) / L * 1e4
    j = np.searchsorted(t, sig - 60000)
    dm = (k[j:i + 1] - L) / L * 1e4
    out.append((d, dm.min() if len(dm) else np.nan, int(r["year"])))
a = np.array([o[0] for o in out]); b = np.array([o[1] for o in out])
print("n", len(a), "of", len(rows))
print("dist at signal bps p10/50/90", np.percentile(a, [10, 50, 90]).round(1), "share |d|<=30", (np.abs(a) <= 30).mean().round(3), "<=5", (np.abs(a) <= 5).mean().round(3))
print("min dist over last 60 s p10/50/90", np.nanpercentile(b, [10, 50, 90]).round(1))
