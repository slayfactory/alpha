import sys, os, time, datetime as dt
import numpy as np
sys.path.insert(1, "/data/tk1001/code")
import bars42
STORE = "/data/bars/m42"
EPOCH = dt.date(1970, 1, 1)
d0 = (dt.date(2026, 10, 1) - EPOCH).days
d1 = (dt.date(2026, 10, 31) - EPOCH).days
names = sorted(f[:-4] for f in os.listdir(STORE) if f.endswith(".m42"))[::40][:12]
tr = td = tc = tp = 0.0
n = 0
for nm in names:
    t = time.perf_counter()
    b, ds, fu = bars42.read_store(f"{STORE}/{nm}.m42")
    tr += time.perf_counter() - t
    idx = {d: (off, ln) for d, off, ln in ds}
    t = time.perf_counter()
    parts = [bars42.decode_day(b[idx[d][0]:idx[d][0] + idx[d][1]]) if d in idx else np.zeros((5, 1440), np.int64) for d in range(d0, d1 + 1)]
    td += time.perf_counter() - t
    t = time.perf_counter()
    x = np.concatenate(parts, axis=1)
    o, c = x[0], x[3]
    ok = o > 0
    ok2 = ok[1:] & ok[:-1]
    a = np.abs(c[1:][ok2].astype(np.float64) / c[:-1][ok2] - 1.0)
    tc += time.perf_counter() - t
    t = time.perf_counter()
    if a.size < 1000:
        continue
    k = a.size // 2
    np.partition(a, k)[k]
    tp += time.perf_counter() - t
    n += 1
print("coin-months", n, "ms each: read_store %.2f decode31d %.2f returns %.2f partition %.2f  total %.2f" % tuple(v / n * 1e3 for v in (tr, td, tc, tp, tr + td + tc + tp)))
