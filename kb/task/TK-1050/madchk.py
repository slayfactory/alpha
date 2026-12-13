import sys, os, time, datetime as dt
import numpy as np
sys.path.insert(1, "/data/tk1001/code")
import bars42
STORE = "/data/bars/m42"
EPOCH = dt.date(1970, 1, 1)
d0 = (dt.date(2026, 10, 1) - EPOCH).days
d1 = (dt.date(2026, 10, 31) - EPOCH).days
names = sorted(f[:-4] for f in os.listdir(STORE) if f.endswith(".m42"))
pick = [n for n in ("BTCUSDT", "ETHUSDT", "SOLUSDT") if n in names] + names[::16][:36]
rows = []
t_sort = t_part = 0.0
for n in pick:
    b, ds, fu = bars42.read_store(f"{STORE}/{n}.m42")
    idx = {d: (off, ln) for d, off, ln in ds}
    parts = []
    for d in range(d0, d1 + 1):
        if d in idx:
            off, ln = idx[d]
            parts.append(bars42.decode_day(b[off:off + ln]))
        else:
            parts.append(np.zeros((5, 1440), np.int64))
    x = np.concatenate(parts, axis=1)
    o, h, l, c = x[0], x[1], x[2], x[3]
    ok = (o > 0)
    nbar = int(ok.sum())
    if nbar < 20000:
        continue
    ok2 = ok[1:] & ok[:-1]
    r = (c[1:][ok2].astype(np.float64) / c[:-1][ok2] - 1.0)
    zero = float((r == 0).mean())
    med = np.median(r)
    mad = np.median(np.abs(r - med))
    mad0 = np.median(np.abs(r))
    # timing: sort-based vs partition-based median of |r|
    a = np.abs(r - med)
    t = time.perf_counter()
    for _ in range(10):
        np.sort(a)[a.size // 2]
    t_sort += (time.perf_counter() - t) / 10
    t = time.perf_counter()
    for _ in range(10):
        k = a.size // 2
        np.partition(a, k)[k]
    t_part += (time.perf_counter() - t) / 10
    # NATR of 60 minutes (engine rule: mean TR over window / close), month median
    pc = np.where(ok, c, 0)
    prev = np.concatenate(([0], pc[:-1]))
    prevfill = np.maximum.accumulate(np.where(pc > 0, np.arange(pc.size), 0))
    lastc = pc[prevfill]
    lastc_prev = np.concatenate(([0], lastc[:-1]))
    tr = np.where(ok, h - l, 0).astype(np.float64)
    m = ok & (lastc_prev > 0)
    tr[m] = np.maximum(tr[m], np.maximum(np.abs(h[m] - lastc_prev[m]), np.abs(l[m] - lastc_prev[m])))
    cs = np.concatenate(([0.0], np.cumsum(tr)))
    cn = np.concatenate(([0], np.cumsum(ok)))
    p = 60
    t_idx = np.arange(p - 1, tr.size)
    kk = cn[t_idx + 1] - cn[t_idx + 1 - p]
    good = ok[t_idx] & (kk * 2 >= p)
    natr = (cs[t_idx + 1] - cs[t_idx + 1 - p])[good] / (kk[good] * c[t_idx][good])
    natr_med = float(np.median(natr))
    rows.append((n, nbar / ok.size, zero, mad * 1e4, mad0 * 1e4, mad / mad0 if mad0 > 0 else float("nan"), natr_med * 1e4,
                 (mad * 1e4) / (natr_med * 1e4) if natr_med > 0 else float("nan"), float(np.std(r) * 1e4)))
print("coins", len(rows), "per coin-month sort ms %.2f partition ms %.2f" % (t_sort / len(rows) * 1e3, t_part / len(rows) * 1e3))
print("n  bars  zero%  MADbps  MAD0bps  MAD/MAD0  NATR60bps(med)  MAD/NATR  std_bps")
for r_ in rows[:3] + rows[len(rows) // 2:len(rows) // 2 + 3] + rows[-3:]:
    print("%-14s %.2f %.1f %.2f %.2f %.3f %.2f %.3f %.1f" % (r_[0], r_[1], r_[2] * 100, r_[3], r_[4], r_[5], r_[6], r_[7], r_[8]))
arr = np.array([r_[1:] for r_ in rows], dtype=float)
print("zero-return share: min %.1f%% med %.1f%% max %.1f%%; MAD==0 coins: %d" % (arr[:, 1].min() * 100, np.median(arr[:, 1]) * 100, arr[:, 1].max() * 100, int((arr[:, 2] == 0).sum())))
print("MAD/MAD0: min %.3f med %.3f max %.3f" % (np.nanmin(arr[:, 4]), np.nanmedian(arr[:, 4]), np.nanmax(arr[:, 4])))
print("MAD/NATR60: min %.3f med %.3f max %.3f" % (np.nanmin(arr[:, 6]), np.nanmedian(arr[:, 6]), np.nanmax(arr[:, 6])))
from scipy.stats import spearmanr
print("spearman(MAD, NATR60) %.3f ; spearman(std, NATR60) %.3f" % (spearmanr(arr[:, 2], arr[:, 5]).correlation, spearmanr(arr[:, 7], arr[:, 5]).correlation))
print("MAD bps quantiles 10/50/90: %.2f %.2f %.2f" % tuple(np.percentile(arr[:, 2], [10, 50, 90])))
