#!/usr/bin/env python3
"""TK-894 step 1b: causal open-interest features for the K5N (engine c5n) shorts.
  python3 tk894_oi.py <c5n-trades.csv> <out.csv>        (srv; numpy; reads /data/p42-metrics + /data/tk894/oi zips, Binance futures/um 5-min metrics)
Bar stamped T (00:00 … 23:55) is treated as OPEN time of a 5-min bar -> usable only when T + 5 min < t. For a time t the latest usable bar is Tc(t) = floor((t - 1 - 300 s) / 300 s) * 300 s.
Features at the signal (bp = (OI(Tc)/OI(Tc - k bars) - 1) * 1e4): d5 (k=1), d15 (3), d60 (12), d4h (48), d24h (288); lvl7 = OI(Tc) / mean(OI over the last 2016 bars up to Tc) - 1 (>= 1000 bars present).
oi_c1_701 = the TK-701 `oi_c1` (T* = floor((sig - 10 min)/5 min)*5 min, OI(T*)/OI(T* - 12) - 1, bp) — to reproduce the L-403 threshold -2.9 bp.
In the trade: dtr = OI(Tc(exit)) / OI(Tc(entry)) - 1 (bp), d15in = the same to min(exit, entry + 15 min), d60in = to min(exit, entry + 60 min), dur_min.
NaN when a bar is missing (the coin's first data day, a missing zip).
"""
import csv, datetime as dt, glob, io, os, sys, zipfile
import numpy as np

DIRS = ["/data/p42-metrics", "/data/tk894/oi"]
B = 300_000
DAY = 86_400_000


def load(sym, d_lo, d_hi):
    """dict ts_ms -> OI for UTC days d_lo..d_hi (date objects)."""
    out = {}
    d = d_lo
    while d <= d_hi:
        for root in DIRS:
            p = f"{root}/{sym}/{sym}-metrics-{d.isoformat()}.zip"
            if os.path.exists(p):
                z = zipfile.ZipFile(p)
                for line in z.read(z.namelist()[0]).decode().splitlines()[1:]:
                    f = line.split(",")
                    t = dt.datetime.strptime(f[0], "%Y-%m-%d %H:%M:%S").replace(tzinfo=dt.timezone.utc)
                    out[int(t.timestamp() * 1000)] = float(f[2])
                break
        d += dt.timedelta(days=1)
    return out


def main(trades, outp):
    rows = list(csv.DictReader(open(trades, newline="")))
    bysym = {}
    for r in rows:
        bysym.setdefault(r["sym"], []).append(r)
    cols = ["d5", "d15", "d60", "d4h", "d24h", "lvl7", "oi_c1_701", "dtr", "d15in", "d60in", "dur_min"]
    res = []
    for sym, rs in bysym.items():
        lo = min(int(r["sig_ms"]) for r in rs) - 8 * DAY
        hi = max(int(r["exit_ms"]) for r in rs)
        d_lo = dt.datetime.fromtimestamp(lo / 1000, dt.timezone.utc).date()
        d_hi = dt.datetime.fromtimestamp(hi / 1000, dt.timezone.utc).date()
        m = load(sym, d_lo, d_hi)
        if not m:
            for r in rs:
                res.append({**r, **{c: "" for c in cols}})
            continue
        g0 = (min(m) // B) * B
        n = (max(m) - g0) // B + 1
        oi = np.full(n, np.nan)
        for t, v in m.items():
            oi[(t - g0) // B] = v

        def tc(t):
            return ((t - 1 - B) // B) * B

        def at(T, back=0):
            i = (T - g0) // B - back
            return oi[i] if 0 <= i < n else np.nan

        def chg(a, b):
            return (a / b - 1) * 1e4 if a == a and b == b and b > 0 else np.nan

        for r in rs:
            sig, ent, ext = int(r["sig_ms"]), int(r["entry_ms"]), int(r["exit_ms"])
            T = tc(sig)
            o = at(T)
            f = {"d5": chg(o, at(T, 1)), "d15": chg(o, at(T, 3)), "d60": chg(o, at(T, 12)), "d4h": chg(o, at(T, 48)), "d24h": chg(o, at(T, 288))}
            i = (T - g0) // B
            w = oi[max(0, i - 2015): i + 1] if 0 <= i < n else np.array([])
            f["lvl7"] = (o / np.nanmean(w) - 1) * 1e4 if len(w) and np.sum(~np.isnan(w)) >= 1000 and o == o else np.nan
            Ts = ((sig - 10 * 60_000) // B) * B
            f["oi_c1_701"] = chg(at(Ts), at(Ts, 12))
            Te = tc(ent)
            f["dtr"] = chg(at(tc(ext)), at(Te))
            f["d15in"] = chg(at(tc(min(ext, ent + 15 * 60_000))), at(Te))
            f["d60in"] = chg(at(tc(min(ext, ent + 60 * 60_000))), at(Te))
            f["dur_min"] = (ext - ent) / 60_000
            res.append({**r, **{c: ("" if f[c] != f[c] else f"{f[c]:.4f}") for c in cols}})
    res.sort(key=lambda r: int(r["sig_ms"]))
    with open(outp, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()) + cols)
        w.writeheader()
        w.writerows(res)
    for c in cols:
        k = sum(1 for r in res if r[c] != "")
        print(f"{c}: defined {k}/{len(res)}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
