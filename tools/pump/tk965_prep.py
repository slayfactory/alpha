"""TK-965 prep: Binance aggTrades / bookDepth / metrics / funding of one symbol → minute features (sources strictly < t) and exact trade labels.

Usage (srv): python3 tk965_prep.py --raw /data/tk965/raw --sym FIGHTUSDT --lead 2026-11-28T10:00 --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --out /data/tk965/prep
Protocol P-TK965 PS-1247 §5. Output: prep/feat.parquet (row = decision minute t; `t_ms`, features, `src_max_ms` = newest source timestamp used),
prep/labels.npz (per barrier triplet and side: net return, exit fill ms, exit kind), prep/meta.json.
"""
from __future__ import annotations

import argparse
import datetime as dt
import io
import json
import os
import zipfile

import numpy as np
import pandas as pd
from numba import njit

MIN = 60_000
FEE = 3.15e-4          # taker 3.5 bps × 0.9 (п. 12), per side
SLIP = 2e-4            # per side
LAT = 200              # ms
FLOOR = 20e-4          # barrier floor 20 bps
K_TP = (1.0, 1.5, 2.0)
K_SL = (0.75, 1.0, 1.5)
HS = (5, 15, 30)       # minutes
KIND_TP, KIND_SL, KIND_TO, KIND_NA = 1, 2, 3, 0


def ms(s: str) -> int:
    return int(dt.datetime.fromisoformat(s).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def days(a_ms: int, b_ms: int):
    d = dt.datetime.utcfromtimestamp(a_ms / 1000).date()
    while dt.datetime(d.year, d.month, d.day, tzinfo=dt.timezone.utc).timestamp() * 1000 <= b_ms:
        yield d.isoformat()
        d += dt.timedelta(days=1)


def read_zip(path: str) -> pd.DataFrame:
    with zipfile.ZipFile(path) as zf:
        name = zf.namelist()[0]
        return pd.read_csv(io.BytesIO(zf.read(name)))


def load_trades(raw, sym, a, b):
    parts = []
    for d in days(a, b):
        p = f"{raw}/{sym}-aggTrades-{d}.zip"
        df = read_zip(p)[["price", "quantity", "transact_time", "is_buyer_maker"]]
        parts.append(df)
    df = pd.concat(parts, ignore_index=True)
    t = df["transact_time"].to_numpy(np.int64)
    o = np.argsort(t, kind="stable")
    t = t[o]
    p = df["price"].to_numpy(np.float64)[o]
    q = df["quantity"].to_numpy(np.float64)[o]
    col = df["is_buyer_maker"]
    maker = (col.to_numpy() if col.dtype == bool else col.astype(str).str.lower().eq("true").to_numpy())[o]
    keep = (t >= a) & (t < b + 3600_000)  # +1 h tail for exits of the last trades
    return t[keep], p[keep], q[keep], ~maker[keep]


def load_book(raw, sym, a, b):
    """Per snapshot: ts ms, notional depth at -1,-2,-5,+1,+2,+5 %."""
    parts = [read_zip(f"{raw}/{sym}-bookDepth-{d}.zip") for d in days(a, b)]
    df = pd.concat(parts, ignore_index=True)
    df["ts"] = pd.to_datetime(df["timestamp"]).astype("int64") // 10**6
    pv = df.pivot_table(index="ts", columns="percentage", values="notional", aggfunc="last").sort_index()
    cols = {}
    for k in (1, 2, 5):
        bid = pv[[c for c in pv.columns if -k <= c < 0]].sum(axis=1)
        ask = pv[[c for c in pv.columns if 0 < c <= k]].sum(axis=1)
        cols[f"imb{k}"] = ((bid - ask) / (bid + ask)).to_numpy()
        if k == 1:
            cols["dep1"] = (bid + ask).to_numpy()
    return pv.index.to_numpy(np.int64), cols


def load_metrics(raw, sym, a, b):
    parts = [read_zip(f"{raw}/{sym}-metrics-{d}.zip") for d in days(a, b)]
    df = pd.concat(parts, ignore_index=True)
    df["ts"] = pd.to_datetime(df["create_time"]).astype("int64") // 10**6
    df = df.sort_values("ts")
    return df["ts"].to_numpy(np.int64), df["sum_open_interest_value"].to_numpy(float), df["sum_taker_long_short_vol_ratio"].to_numpy(float)


def load_funding(raw):
    js = json.load(open(f"{raw}/funding.json"))
    return np.array([x["fundingTime"] for x in js], np.int64), np.array([float(x["fundingRate"]) for x in js])


# ───────────────────────────── bars and features ─────────────────────────────

def minute_bars(t, p, q, buy, g0, n):
    """Bars of minutes [g0 + i·MIN, g0 + (i+1)·MIN): close, high, low, vol $, buy vol $, count, vwap num, big (≥ $10k) count, last tick ms."""
    k = (t - g0) // MIN
    ok = (k >= 0) & (k < n)
    k, pp, v, b, tt = k[ok], p[ok], (p * q)[ok], buy[ok], t[ok]
    vol = np.bincount(k, v, n)
    bvol = np.bincount(k, v * b, n)
    cnt = np.bincount(k, None, n)
    big = np.bincount(k, (v >= 10_000).astype(float), n)
    qs = np.bincount(k, v / pp, n)  # Σ qty
    last_idx = np.full(n, -1, np.int64)
    last_idx[k] = np.arange(len(k))  # later index wins → last tick of the minute
    close = np.full(n, np.nan)
    has = last_idx >= 0
    close[has] = pp[last_idx[has]]
    close = pd.Series(close).ffill().to_numpy()
    hi = pd.Series(pp).groupby(k).max().reindex(range(n)).to_numpy()
    lo = pd.Series(pp).groupby(k).min().reindex(range(n)).to_numpy()
    hi = np.where(np.isnan(hi), close, hi)
    lo = np.where(np.isnan(lo), close, lo)
    last_ms = np.full(n, -1, np.int64)
    last_ms[has] = tt[last_idx[has]]
    return dict(close=close, hi=hi, lo=lo, vol=vol, bvol=bvol, cnt=cnt.astype(float), big=big, qs=qs, last_ms=last_ms)


def rsum(x, w):
    c = np.concatenate([[0.0], np.cumsum(x)])
    out = np.full(len(x), np.nan)
    out[w - 1:] = c[w:] - c[:-w]
    return out


def features(B, g0, n, i_w0, book, met, fund):
    """Row j = decision time t_j = g0 + j·MIN; uses bars 0 … j-1 only (each bar's ticks are < its end ≤ t_j)."""
    close, vol, bvol, cnt = B["close"], B["vol"], B["bvol"], B["cnt"]
    lc = np.log(close)
    r1 = np.concatenate([[np.nan], np.diff(lc)])
    F = {}
    # value at bar j-1 → feature row j (shift by one)
    sh = lambda x: np.concatenate([[np.nan], x[:-1]])  # noqa: E731
    for w in (1, 5, 15, 60):
        F[f"ret{w}"] = sh(lc - np.concatenate([np.full(w, np.nan), lc[:-w]]))
    for w in (5, 15, 60):
        F[f"rv{w}"] = sh(pd.Series(r1).rolling(w).std().to_numpy())
    for w in (1, 5, 15):
        F[f"bshare{w}"] = sh(rsum(bvol, w) / np.maximum(rsum(vol, w), 1e-9))
    c60 = rsum(cnt, 60) / 60
    v60 = rsum(vol, 60) / 60
    F["cnt1_r"] = sh(cnt / np.maximum(c60, 1e-9))
    F["cnt5_r"] = sh(rsum(cnt, 5) / 5 / np.maximum(c60, 1e-9))
    F["vol1_r"] = sh(vol / np.maximum(v60, 1e-9))
    F["vol5_r"] = sh(rsum(vol, 5) / 5 / np.maximum(v60, 1e-9))
    for w in (15, 60):
        vwap = rsum(vol, w) / np.maximum(rsum(B["qs"], w), 1e-12)  # Σ p·q / Σ q
        F[f"vwapdev{w}"] = sh(close / vwap - 1)
    F["big5"] = sh(rsum(B["big"], 5) / np.maximum(rsum(cnt, 5), 1))
    # pump state since W start (bars ≥ i_w0)
    j = np.arange(n)
    hi = np.where(j >= i_w0, B["hi"], -np.inf)
    lo = np.where(j >= i_w0, B["lo"], np.inf)
    run_hi = np.maximum.accumulate(hi)
    run_lo = np.minimum.accumulate(lo)
    idx_hi = np.zeros(n)
    best, bi = -np.inf, 0
    for i in range(n):
        if hi[i] > best:
            best, bi = hi[i], i
        idx_hi[i] = bi
    F["t_since_w0"] = (j - i_w0).astype(float)
    F["dist_hi"] = sh(np.where(j >= i_w0, (close / run_hi - 1) * 1e4, np.nan))
    F["dist_lo"] = sh(np.where(j >= i_w0, (close / run_lo - 1) * 1e4, np.nan))
    F["t_since_hi"] = sh(np.where(j >= i_w0, j - idx_hi, np.nan))
    t_dec = g0 + j * MIN
    # book: last snapshot with ts < t
    bts, bc = book
    bi_ = np.searchsorted(bts, t_dec, side="left") - 1
    okb = bi_ >= 0
    for k in ("imb1", "imb2", "imb5"):
        F[k] = np.where(okb, bc[k][np.maximum(bi_, 0)], np.nan)
    dep = np.where(okb, bc["dep1"][np.maximum(bi_, 0)], np.nan)
    # mean of depth over snapshots of the last 60 min (by time) — approximate via the minute series of `dep`
    F["dep1_r"] = dep / pd.Series(dep).rolling(60, min_periods=10).mean().to_numpy()
    # metrics: row with create_time ≤ t − 5 min
    mts, oi, tls = met
    mi = np.searchsorted(mts, t_dec - 5 * MIN, side="right") - 1
    okm = mi >= 0
    F["oi_c5"] = np.full(n, np.nan)
    F["oi_c60"] = np.full(n, np.nan)
    for w, name in ((5, "oi_c5"), (60, "oi_c60")):
        mj = np.searchsorted(mts, mts[np.maximum(mi, 0)] - w * MIN, side="right") - 1
        ok2 = okm & (mj >= 0)
        F[name] = np.where(ok2, oi[np.maximum(mi, 0)] / oi[np.maximum(mj, 0)] - 1, np.nan)
    F["taker_ls"] = np.where(okm, tls[np.maximum(mi, 0)], np.nan)
    fts, frate = fund
    fi = np.searchsorted(fts, t_dec, side="left") - 1
    F["fund"] = np.where(fi >= 0, frate[np.maximum(fi, 0)], np.nan)
    # newest source timestamp actually used by row j (leak guard): last tick of bars < j, book snapshot, metrics row, funding
    last_tick = np.maximum.accumulate(np.where(B["last_ms"] >= 0, B["last_ms"], -1))
    src = np.concatenate([[-1], last_tick[:-1]])
    src = np.maximum(src, np.where(okb, bts[np.maximum(bi_, 0)], -1))
    src = np.maximum(src, np.where(okm, mts[np.maximum(mi, 0)], -1))
    src = np.maximum(src, np.where(fi >= 0, fts[np.maximum(fi, 0)], -1))
    df = pd.DataFrame(F)
    df.insert(0, "t_ms", t_dec)
    df["src_max_ms"] = src
    # σ for barriers: std of 1-min log returns of the last 60 bars (< t)
    df["sigma"] = F["rv60"]
    return df


TAPE = ["ret1", "ret5", "ret15", "ret60", "rv5", "rv15", "rv60", "bshare1", "bshare5", "bshare15", "cnt1_r", "cnt5_r", "vol1_r", "vol5_r",
        "vwapdev15", "vwapdev60", "big5", "t_since_w0", "dist_hi", "dist_lo", "t_since_hi"]
BOOK = ["imb1", "imb2", "imb5", "dep1_r"]
DERIV = ["oi_c5", "oi_c60", "taker_ls", "fund"]


# ───────────────────────────── labels (exact trade outcomes) ─────────────────────────────

@njit(cache=True)
def first_side_at(ts_side, t):
    """Index into ts_side of the first trade with time ≥ t (len → none)."""
    lo, hi = 0, len(ts_side)
    while lo < hi:
        m = (lo + hi) // 2
        if ts_side[m] < t:
            lo = m + 1
        else:
            hi = m
    return lo


@njit(cache=True)
def label_one(t, p, sec0, sec_first, sec_hi, sec_lo, tb, pb, tsl, psl, t_dec, side, tp, sl, H_ms):
    """side +1 long / −1 short. Returns (net, exit fill ms, kind, entry ms, entry px, exit px)."""
    # entry: long buys at the ask = first taker-buy trade ≥ t+LAT; short = first taker-sell trade
    if side > 0:
        k = first_side_at(tb, t_dec + 200)
        if k >= len(tb):
            return np.nan, -1, 0, -1, np.nan, np.nan
        te, pe = tb[k], pb[k]
        pe = pe * (1 + 2e-4)
        up, dn = pe * (1 + tp), pe * (1 - sl)
    else:
        k = first_side_at(tsl, t_dec + 200)
        if k >= len(tsl):
            return np.nan, -1, 0, -1, np.nan, np.nan
        te, pe = tsl[k], psl[k]
        pe = pe * (1 - 2e-4)
        up, dn = pe * (1 + sl), pe * (1 - tp)
    t_end = te + H_ms
    # scan for the first trade crossing up or dn in (te, t_end]: tick level inside a second, second level otherwise
    i = first_side_at(t, te + 1)
    n = len(t)
    tau, hit = -1, 0
    while i < n and t[i] <= t_end:
        s = (t[i] - sec0) // 1000
        # if at the first trade of second s and the whole second is inside the window and does not cross → skip it
        if i == sec_first[s] and s + 1 < len(sec_first) and sec0 + (s + 1) * 1000 - 1 <= t_end and sec_hi[s] < up and sec_lo[s] > dn:
            i = sec_first[s + 1] if sec_first[s + 1] >= 0 else i + 1
            continue
        if p[i] >= up:
            tau, hit = t[i], 1
            break
        if p[i] <= dn:
            tau, hit = t[i], -1
            break
        i += 1
    if hit == 0:
        tx = t_end + 200
        kind = 3
    else:
        tx = tau + 200
        if side > 0:
            kind = 1 if hit > 0 else 2
        else:
            kind = 1 if hit < 0 else 2
    # exit fill: long sells at the bid = first taker-sell trade ≥ tx; short buys at the ask = first taker-buy trade
    if side > 0:
        k2 = first_side_at(tsl, tx)
        if k2 >= len(tsl):
            return np.nan, -1, 0, te, pe, np.nan
        px = psl[k2] * (1 - 2e-4)
        net = px / pe - 1 - 2 * 3.15e-4
        return net, tsl[k2], kind, te, pe, px
    k2 = first_side_at(tb, tx)
    if k2 >= len(tb):
        return np.nan, -1, 0, te, pe, np.nan
    px = pb[k2] * (1 + 2e-4)
    net = 1 - px / pe - 2 * 3.15e-4
    return net, tb[k2], kind, te, pe, px


@njit(cache=True)
def label_all(t, p, sec0, sec_first, sec_hi, sec_lo, tb, pb, tsl, psl, t_decs, sig, k_tp, k_sl, H):
    n = len(t_decs)
    net = np.full((2, n), np.nan)
    ex = np.full((2, n), -1, np.int64)
    kind = np.zeros((2, n), np.int8)
    for j in range(n):
        s = sig[j]
        if not (s > 0):
            continue
        sc = s * np.sqrt(H)
        tp = max(k_tp * sc, 20e-4)
        sl = max(k_sl * sc, 20e-4)
        for si in range(2):
            side = 1 if si == 0 else -1
            r = label_one(t, p, sec0, sec_first, sec_hi, sec_lo, tb, pb, tsl, psl, t_decs[j], side, tp, sl, H * 60_000)
            net[si, j], ex[si, j], kind[si, j] = r[0], r[1], r[2]
    return net, ex, kind


def second_index(t, p, sec0, nsec):
    s = (t - sec0) // 1000
    first = np.full(nsec + 1, -1, np.int64)
    u, fi = np.unique(s, return_index=True)
    ok = (u >= 0) & (u < nsec)
    first[u[ok]] = fi[ok]
    # seconds without trades: point to the next trade (so the skip jumps forward)
    nxt = len(t)
    for k in range(nsec, -1, -1):
        if first[k] >= 0:
            nxt = first[k]
        else:
            first[k] = nxt
    hi = pd.Series(p).groupby(s).max().reindex(range(nsec)).to_numpy()
    lo = pd.Series(p).groupby(s).min().reindex(range(nsec)).to_numpy()
    hi = np.where(np.isnan(hi), -np.inf, hi)
    lo = np.where(np.isnan(lo), np.inf, lo)
    return first, hi, lo


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--raw", required=True)
    ap.add_argument("--sym", required=True)
    ap.add_argument("--lead", required=True)
    ap.add_argument("--w0", required=True)
    ap.add_argument("--w1", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    g0, w0, w1 = ms(a.lead), ms(a.w0), ms(a.w1)
    n = (w1 - g0) // MIN
    i_w0 = (w0 - g0) // MIN
    t, p, q, buy = load_trades(a.raw, a.sym, g0, w1)
    B = minute_bars(t, p, q, buy, g0, n)
    book = load_book(a.raw, a.sym, g0, w1)
    met = load_metrics(a.raw, a.sym, g0, w1)
    fund = load_funding(a.raw)
    F = features(B, g0, n, i_w0, book, met, fund)
    assert (F["src_max_ms"] < F["t_ms"]).all(), "leak: a feature source timestamp ≥ decision time"
    F.to_parquet(f"{a.out}/feat.parquet")
    sec0 = g0
    nsec = int((t[-1] - sec0) // 1000) + 2
    sec_first, sec_hi, sec_lo = second_index(t, p, sec0, nsec)
    tb, pb = t[buy], p[buy]
    tsl, psl = t[~buy], p[~buy]
    sig = F["sigma"].to_numpy()
    t_decs = F["t_ms"].to_numpy(np.int64)
    out = {}
    for ktp in K_TP:
        for ksl in K_SL:
            for H in HS:
                net, ex, kind = label_all(t, p, sec0, sec_first, sec_hi, sec_lo, tb, pb, tsl, psl, t_decs, sig, ktp, ksl, H)
                key = f"{ktp}_{ksl}_{H}"
                out[f"net_{key}"], out[f"ex_{key}"], out[f"kind_{key}"] = net, ex, kind
                print(key, "labels", np.isfinite(net).sum(), "mean long bps", np.nanmean(net[0]) * 1e4, "short", np.nanmean(net[1]) * 1e4, flush=True)
    np.savez_compressed(f"{a.out}/labels.npz", **out)
    json.dump(dict(sym=a.sym, g0=g0, w0=w0, w1=w1, n=int(n), i_w0=int(i_w0), trades=int(len(t))), open(f"{a.out}/meta.json", "w"))
    print("done trades", len(t), "minutes", n)


if __name__ == "__main__":
    main()
