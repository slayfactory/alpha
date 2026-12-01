"""TK-807: context (past only) + reaction (tick path after the signal) for every R2 breakout signal (short side), 01.01-29.11. srv, numpy + numba + pandas.
Inputs: <sigs>/<window>/R2/short-sigsx.csv (tools/p42/tk807/run_sigs.py), tick store /data/p42-tk599/tick-store (+ zips 23-29.11).
  python3 sigs_feat.py <out dir> [procs] [sym,sym,...]    -> <out>/sig.csv (one row per signal), <out>/hourly.npz (hourly close of every coin, for the market median)
Context at signal minute m (m = abs_sig // 60000): last complete minute m-1; move_H = close[m-1] / close[m-1-H] - 1 (H = 60, 240, 360, 720, 1440, 4320, 10080, 43200 min);
range_W = (max high - min low) / close[m-1] over minutes m-W..m-1; eff_W = |net move| / (max high - min low).
Reaction (short): P0 = last trade price <= signal + 4 ms (lat); MAE_H = max(0, max p / P0 - 1), MFE_H = max(0, 1 - min p / P0) over ticks in (signal+4 ms, signal+H min], H = 15, 60, 240;
race (240 min): +4 % (stop, s_pm 4000) vs -1 NATR (first take, t_low 1.0) - which comes first."""
import sys, os, datetime as dt
import numpy as np, pandas as pd
from multiprocessing import Pool
sys.path.insert(0, "/data/p42-tk816/code")
import tape as T
T.ZIP_DIRS = ["/data/p42-tk621/n1/aggtrades", "/data/p42-tk621/wc/aggtrades", "/data/p42-tk794/n2/tree/aggtrades"]
import numba

DAY_MS = 86_400_000
EPOCH = dt.date(1970, 1, 1)
M0DAY = (dt.date(2025, 12, 12) - EPOCH).days      # first day of the tick store
M0 = M0DAY * 1440                                  # minute index base
ND = (dt.date(2026, 11, 29) - dt.date(2025, 12, 12)).days + 1
NM = ND * 1440
HORIZ = [60, 240, 360, 720, 1440, 4320, 10080, 43200]
HN = {60: "1h", 240: "4h", 360: "6h", 720: "12h", 1440: "24h", 4320: "3d", 10080: "7d", 43200: "30d"}
RH = [15, 60, 240]
SIGS = "/data/p42-tk807/sigs"
WIN = {  # window: (T0, first signal day, last signal day) - as tools/p42/tk817/v2_table.py
    "m01": ("2025-12-12", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28"), "m03": ("2026-02-09", "2026-03-01", "2026-03-31"),
    "m04": ("2026-03-12", "2026-04-01", "2026-04-30"), "m05": ("2026-04-11", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
    "wa": ("2026-06-17", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24"), "wc": ("2026-09-01", "2026-09-25", "2026-11-13"),
    "n1": ("2026-10-25", "2026-11-14", "2026-11-24"), "n2": ("2026-11-05", "2026-11-25", "2026-11-30"),
}


def load_sigs():
    rows = []
    for w, (t0, lo, hi) in WIN.items():
        d0 = (dt.date.fromisoformat(t0) - EPOCH).days
        df = pd.read_csv(f"{SIGS}/{w}/R2/short-sigsx.csv", usecols=["sym", "level", "sig_ms", "dist_e8", "level_px_e8", "born", "natr_e8"])
        df["win"] = w
        df["abs_sig"] = d0 * DAY_MS + df.sig_ms
        df["date"] = pd.to_datetime(df.abs_sig, unit="ms").dt.strftime("%Y-%m-%d")
        df = df[(df.date >= lo) & (df.date <= hi)]
        rows.append(df)
    return pd.concat(rows, ignore_index=True)


@numba.njit(cache=True)
def _agg(t, p, close, high, low, qusd, q, m0):
    for k in range(t.shape[0]):
        i = t[k] // 60000 - m0
        if i < 0 or i >= close.shape[0]:
            continue
        px = p[k] / 1e8
        close[i] = px
        if np.isnan(high[i]) or px > high[i]:
            high[i] = px
        if np.isnan(low[i]) or px < low[i]:
            low[i] = px
        qusd[i] += px * q[k]


def ffill(a):
    """Forward fill; leading nan (before the first trade) stays nan."""
    idx = np.where(~np.isnan(a), np.arange(len(a)), -1)
    np.maximum.accumulate(idx, out=idx)
    r = np.where(idx >= 0, a[np.maximum(idx, 0)], np.nan)
    return r


def react(t, p, S, natr):
    """Reaction fields from ticks (t, p arrays, abs ms) after signal S."""
    out = {}
    i0 = np.searchsorted(t, S + 4, "right") - 1
    if i0 < 0 or t[i0] < S - 2000:
        return out
    P0 = p[i0] / 1e8
    out["p0"] = P0
    last_t = t[-1] if len(t) else 0
    for H in RH:
        i1 = np.searchsorted(t, S + H * 60000, "right")
        seg = p[i0 + 1:i1] / 1e8
        out[f"cov{H}"] = 1 if last_t >= S + H * 60000 else 0
        if len(seg) == 0:
            out[f"mae{H}"] = 0.0
            out[f"mfe{H}"] = 0.0
            continue
        out[f"mae{H}"] = max(0.0, seg.max() / P0 - 1) * 100
        out[f"mfe{H}"] = max(0.0, 1 - seg.min() / P0) * 100
    i1 = np.searchsorted(t, S + 240 * 60000, "right")
    seg = p[i0 + 1:i1] / 1e8
    if len(seg) and natr > 0:
        stop_px = P0 * 1.04
        take_px = P0 * (1 - natr)
        a = np.flatnonzero(seg >= stop_px)
        b = np.flatnonzero(seg <= take_px)
        fa = a[0] if len(a) else 1 << 60
        fb = b[0] if len(b) else 1 << 60
        out["race"] = "stop" if fa < fb else ("take" if fb < fa else "none")
    elif len(seg):
        out["race"] = "nonatr"
    return out


def one(args):
    sym, sg = args
    close = np.full(NM, np.nan)
    high = np.full(NM, np.nan)
    low = np.full(NM, np.nan)
    qusd = np.zeros(NM)
    tp = T.Tape(sym, keep=3)
    sg = sg.reset_index(drop=True)
    sday = (sg.abs_sig // DAY_MS).values
    res = [dict() for _ in range(len(sg))]
    prev = None
    d_first = M0DAY
    d_last = M0DAY + ND - 1
    ok_days = 0
    for d in range(d_first, d_last + 1):
        x = tp.day(d)
        if x is not None:
            t, p, q, bm = x
            _agg(t, p, close, high, low, qusd, q, M0)
            ok_days += 1
        want = np.flatnonzero(sday == d - 1)   # reactions of the previous day's signals: prev + current ticks
        if len(want):
            parts = [z for z in (prev, x) if z is not None]
            if parts:
                tt = np.concatenate([z[0] for z in parts])
                pp = np.concatenate([z[1] for z in parts])
                for k in want:
                    res[k] = react(tt, pp, int(sg.abs_sig[k]), float(sg.natr_e8[k]) / 1e8)
        prev = x
    want = np.flatnonzero(sday == d_last)
    if len(want) and prev is not None:
        for k in want:
            res[k] = react(prev[0], prev[1], int(sg.abs_sig[k]), float(sg.natr_e8[k]) / 1e8)
    close = ffill(close)
    hi = np.where(np.isnan(high), close, high)
    lo = np.where(np.isnan(low), close, low)
    hourly = close[59::60].astype(np.float32)
    out = []
    for k in range(len(sg)):
        m = int(sg.abs_sig[k] // 60000 - M0)
        f = {}
        c1 = close[m - 1] if m >= 1 else np.nan
        for h in HORIZ:
            j = m - 1 - h
            f[f"mv_{HN[h]}"] = (c1 / close[j] - 1) * 100 if j >= 0 and not np.isnan(c1) and not np.isnan(close[j]) else np.nan
        for w, nm in ((4320, "3d"), (10080, "7d")):
            j = m - 1 - w
            if j >= 0 and not np.isnan(close[j]) and not np.isnan(c1):
                rg = np.nanmax(hi[j + 1:m]) - np.nanmin(lo[j + 1:m])
                f[f"rng_{nm}"] = rg / c1 * 100
                f[f"eff_{nm}"] = abs(c1 - close[j]) / rg if rg > 0 else np.nan
            else:
                f[f"rng_{nm}"] = np.nan
                f[f"eff_{nm}"] = np.nan
        j = m - 1440
        f["t24"] = qusd[j:m].sum() if j >= 0 else np.nan
        r = dict(sg.iloc[k].to_dict())
        r.update(f)
        r.update(res[k])
        out.append(r)
    return sym, out, hourly, ok_days


if __name__ == "__main__":
    outd = sys.argv[1]
    procs = int(sys.argv[2]) if len(sys.argv) > 2 else 6
    only = sys.argv[3].split(",") if len(sys.argv) > 3 else None
    os.makedirs(outd, exist_ok=True)
    sigs = load_sigs()
    store = set(os.listdir(T.STORE))
    syms = sorted(set(sigs.sym) | {"BTCUSDT"})
    syms = [s for s in syms if s in store]
    if only:
        syms = [s for s in syms if s in only]
    print("signals", len(sigs), "coins", sigs.sym.nunique(), "in store", len(syms), "missing from store", sorted(set(sigs.sym) - store)[:20], flush=True)
    jobs = [(s, sigs[sigs.sym == s]) for s in syms]
    rows, hourly = [], {}
    with Pool(procs) as pl:
        for n, (s, out, hr, ok) in enumerate(pl.imap_unordered(one, jobs, chunksize=1)):
            hourly[s] = hr
            rows += out
            if n % 20 == 0:
                print(n, s, ok, len(rows), flush=True)
    df = pd.DataFrame(rows)
    df.to_csv(f"{outd}/sig.csv", index=False)
    np.savez(f"{outd}/hourly.npz", syms=np.array(list(hourly)), h=np.stack([hourly[s] for s in hourly]))
    print("done", len(df), "signals")
