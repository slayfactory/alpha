#!/usr/bin/env python3
"""TK-875 part A (H10): Binance USD-M `bookDepth` bands as a «wall below the level» feature on the 436 base trades. Features are built WITHOUT P&L; the join with P&L is a separate step.
  python3 -I tk875_book.py need   — coin-days needed (signal day, ±5 min days, day of sig−24 h−10 min) → /data/tk875/need.csv
  python3 -I tk875_book.py dl     — fetch missing coin-days from data.binance.vision into /data/tk875/book (existing /data/p42-book/zip files are reused) → cov.csv
  python3 -I tk875_book.py feat   — causal features per trade → /data/tk875/feat.csv (no P&L read)
  python3 -I tk875_book.py trunc  — gate: snapshots later than sig−30 s physically dropped → the same features
Definitions (fixed before any P&L was read):
  snapshot = rows of one `timestamp` (UTC, ≈ 30 s), 12 cumulative bands ±0.2/1/2/3/4/5 % of the mid, `notional` in USDT (minus = bid, plus = ask).
  causal rule (TK-595 G-B2): the last snapshot with ts + 30 s <= sig; its age sig − ts > 600 s → feature NaN.
  C(x) = cumulative bid notional down to x % below the mid, linear in x between the measured edges 0 / 0.2 / 1 / 2 / 3 / 4 / 5 % (MODEL: uniform inside a band; the book has no levels).
  dL = (entry_px − L) / entry_px, % (distance mid → level; the mid is proxied by the lot-1 entry price, 4 ms after the signal).
  W = C(dL + 1) − C(dL): bid notional in the 1 % below the level (MODEL, interpolated).  B1 = C(1) − C(0.2): bid notional 0.2…1 % below the mid (MEASURED).
  R_W = W / median over the coin's snapshots in [sig − 24 h, sig − 30 s] of the same W (same dL); R_B1 likewise.  dW5 = W / W 10 snapshots (≈ 5 min) earlier − 1.
  imb1 = (B1 − A1) / (B1 + A1), A1 = ask notional 0.2…1 % above the mid.  wall = R_W >= 2 (fixed).
"""
import csv, datetime as dt, io, os, sys, zipfile
import numpy as np
import pandas as pd

ROOT = "/data/tk875"
ZIPS = ("/data/p42-book/zip", ROOT + "/book/zip")
BASE = "https://data.binance.vision/data/futures/um/daily/bookDepth"
BANDS = [-5.0, -4.0, -3.0, -2.0, -1.0, -0.2, 0.2, 1.0, 2.0, 3.0, 4.0, 5.0]
EDGES = np.array([0.0, 0.2, 1.0, 2.0, 3.0, 4.0, 5.0])
LAG, MAXAGE, DAY = 30.0, 600.0, 86400.0


def trades():
    return list(csv.DictReader(open(ROOT + "/in/trades.csv", encoding="utf-8")))


def day_of(s):
    return dt.datetime.fromtimestamp(s, dt.timezone.utc).strftime("%Y-%m-%d")


def need_days(sig_s):
    return sorted({day_of(sig_s + 300), day_of(sig_s), day_of(sig_s - 300), day_of(sig_s - DAY - MAXAGE)})


def zpath(sym, day):
    for z in ZIPS:
        p = "%s/%s/%s-bookDepth-%s.zip" % (z, sym, sym, day)
        if os.path.exists(p) and os.path.getsize(p) > 0:
            return p
    return None


def cmd_need():
    pairs = set()
    for r in trades():
        for d in need_days(int(r["sig_ms"]) / 1000.0):
            pairs.add((r["sym"], d))
    with open(ROOT + "/need.csv", "w") as f:
        f.write("sym,day\n")
        for s, d in sorted(pairs):
            f.write("%s,%s\n" % (s, d))
    have = sum(1 for s, d in pairs if zpath(s, d))
    print("need pairs", len(pairs), "already on disk", have)


def cmd_dl():
    import concurrent.futures as cf, urllib.request, urllib.error, urllib.parse
    pairs = [tuple(r) for r in csv.reader(open(ROOT + "/need.csv"))][1:]

    def one(p):
        sym, day = p
        z = zpath(sym, day)
        if z:
            return sym, day, "ok", os.path.getsize(z)
        name = "%s-bookDepth-%s.zip" % (sym, day)
        path = "%s/book/zip/%s/%s" % (ROOT, sym, name)
        url = "%s/%s/%s" % (BASE, urllib.parse.quote(sym), urllib.parse.quote(name))
        err = "err"
        for _ in range(3):
            try:
                with urllib.request.urlopen(url, timeout=60) as r:
                    data = r.read()
                os.makedirs(os.path.dirname(path), exist_ok=True)
                open(path + ".part", "wb").write(data)
                os.replace(path + ".part", path)
                return sym, day, "ok", len(data)
            except urllib.error.HTTPError as e:
                if e.code == 404:
                    return sym, day, "404", 0
                err = "err:%d" % e.code
            except Exception as e:
                err = "err:%s" % type(e).__name__
        return sym, day, err, 0

    with cf.ThreadPoolExecutor(6) as ex, open(ROOT + "/cov.csv", "w") as f:
        f.write("sym,day,status,bytes\n")
        for i, r in enumerate(ex.map(one, pairs), 1):
            f.write("%s,%s,%s,%d\n" % r)
            if i % 200 == 0:
                print(i, len(pairs), flush=True)
                if os.statvfs(ROOT).f_bavail * os.statvfs(ROOT).f_frsize < 8e9:
                    raise SystemExit("free < 8 GB")
    print("dl done")


def load_day(sym, day):
    p = zpath(sym, day)
    if not p:
        return None
    with zipfile.ZipFile(p) as z:
        df = pd.read_csv(io.BytesIO(z.read(z.namelist()[0])))
    ts = pd.to_datetime(df["timestamp"], utc=True)
    df["ts"] = (ts - pd.Timestamp("1970-01-01", tz="UTC")).dt.total_seconds()
    w = df.pivot_table(index="ts", columns="percentage", values="notional", aggfunc="last").reindex(columns=BANDS)
    miss = w[-0.2].isna().values.astype(np.float64)       # the ±0.2 % band row is absent when the book has no order inside 0.2 % of the mid: treated as 0 (assumption, flagged z02)
    w[-0.2] = w[-0.2].fillna(0.0); w[0.2] = w[0.2].fillna(0.0)
    return w.index.values.astype(np.float64), np.column_stack([w.values.astype(np.float64), miss])


def load_sym(sym, days):
    parts = [p for p in (load_day(sym, d) for d in days) if p is not None]
    if not parts:
        return None
    t = np.concatenate([p[0] for p in parts]); m = np.vstack([p[1] for p in parts])
    o = np.argsort(t, kind="stable")
    return t[o], m[o]       # m: 12 cumulative bands + column 12 = «±0.2 % band row was absent» flag


def cum_bid(m, x):
    """C(x) for every snapshot row of m (rows × 12): bid notional down to x % below the mid, piecewise linear between the edges."""
    c = np.column_stack([np.zeros(len(m)), m[:, 5], m[:, 4], m[:, 3], m[:, 2], m[:, 1], m[:, 0]])  # edges 0, .2, 1, 2, 3, 4, 5
    x = min(max(x, 0.0), 5.0)
    j = int(np.searchsorted(EDGES, x, side="right")) - 1
    j = min(j, len(EDGES) - 2)
    f = (x - EDGES[j]) / (EDGES[j + 1] - EDGES[j])
    return c[:, j] + f * (c[:, j + 1] - c[:, j])


def feats(t, m, sig, dl, trunc=False):
    nan = dict(age_s=np.nan, W=np.nan, R_W=np.nan, B1=np.nan, R_B1=np.nan, dW5=np.nan, imb1=np.nan, A1=np.nan, B2=np.nan, n24=0, z02=np.nan)
    if trunc:
        k = t <= sig - LAG
        t, m = t[k], m[k]
    i = int(np.searchsorted(t, sig - LAG, side="right")) - 1
    if i < 0 or sig - t[i] > MAXAGE:
        return nan
    lo = int(np.searchsorted(t, sig - DAY, side="left"))
    seg = m[lo:i + 1]
    out = dict(nan); out["age_s"] = sig - t[i]; out["n24"] = len(seg); out["z02"] = float(seg[:, 12].mean())
    W = cum_bid(seg, dl + 1.0) - cum_bid(seg, dl)
    B1 = cum_bid(seg, 1.0) - cum_bid(seg, 0.2)
    B2 = cum_bid(seg, 2.0) - cum_bid(seg, 1.0)
    out["W"], out["B1"], out["B2"] = float(W[-1]), float(B1[-1]), float(B2[-1])
    if len(seg) >= 120:   # >= 1 h of snapshots for the coin's own median
        mw, mb = np.nanmedian(W), np.nanmedian(B1)
        if mw > 0:
            out["R_W"] = float(W[-1] / mw)
        if mb > 0:
            out["R_B1"] = float(B1[-1] / mb)
    if len(seg) > 10 and W[-11] > 0:
        out["dW5"] = float(W[-1] / W[-11] - 1.0)
    a1 = m[i, 7] - m[i, 6]
    out["A1"] = float(a1)
    if np.isfinite(a1) and np.isfinite(B1[-1]) and a1 + B1[-1] > 0:
        out["imb1"] = float((B1[-1] - a1) / (B1[-1] + a1))
    return out


COLS = ["i", "sym", "sig_ms", "L", "e_px", "dL_pct", "natr30", "dL_natr", "age_s", "n24", "W", "R_W", "B1", "R_B1", "B2", "A1", "dW5", "imb1", "z02", "wall", "status"]


def build(trunc=False):
    rows = []
    for k, r in enumerate(trades(), 1):
        sig = int(r["sig_ms"]) / 1000.0
        L, ep = float(r["L"]), float(r["e_px"])
        dl = max((ep - L) / ep * 100.0, 0.0)
        nat = float(r["natr30"])
        tm = load_sym(r["sym"], need_days(sig))
        if tm is None:
            f = dict(age_s=np.nan, W=np.nan, R_W=np.nan, B1=np.nan, R_B1=np.nan, dW5=np.nan, imb1=np.nan, A1=np.nan, B2=np.nan, n24=0, z02=np.nan); st = "no_file"
        else:
            f = feats(tm[0], tm[1], sig, dl, trunc); st = "ok" if np.isfinite(f["age_s"]) else "no_snapshot"
        f.update(i=r["i"], sym=r["sym"], sig_ms=r["sig_ms"], L=L, e_px=ep, dL_pct=dl, natr30=nat, dL_natr=dl / nat if nat > 0 else np.nan,
                 wall=int(f["R_W"] >= 2.0) if np.isfinite(f["R_W"]) else -1, status=st)
        rows.append(f)
    return rows


def cmd_feat():
    rows = build()
    with open(ROOT + "/feat.csv", "w", newline="") as f:
        w = csv.DictWriter(f, COLS, extrasaction="ignore"); w.writeheader(); w.writerows(rows)
    ok = sum(r["status"] == "ok" for r in rows); rw = sum(np.isfinite(r["R_W"]) for r in rows)
    print("rows", len(rows), "snapshot ok", ok, "R_W defined", rw)


def cmd_trunc():
    a, b = build(False), build(True)
    bad = 0
    for x, y in zip(a, b):
        for k in ("W", "R_W", "B1", "R_B1", "dW5", "imb1"):
            u, v = x[k], y[k]
            if not ((np.isnan(u) and np.isnan(v)) or u == v):
                bad += 1
    print("trunc gate: rows %d, differing values %d" % (len(a), bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    {"need": cmd_need, "dl": cmd_dl, "feat": cmd_feat, "trunc": cmd_trunc}[sys.argv[1]]()
