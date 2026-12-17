#!/usr/bin/env python3
"""TK-1125 Step 0: the wick setups on history, per coin (owner words in `kb/task/TK-1125.md`; a DESCRIPTIVE catalogue of seen data, NOT a trial, nothing registered, no strategy, no engine).

Seen data only: the days of the tick store 2025-12-12 .. 2026-11-13 (a day after 13.11.2026 is never read; the asserts below). 1-min candles = the merged minute store `/data/bars/m42/<COIN>.m42`
(the Binance futures minute bars), candidates first; the tape (`/data/p42-tk599/tick-store`, one decode per coin-day) only for the coin-days that hold a primary event.

OURS (he named none), written BEFORE any count:
  TR(m)   = max(h - l, |h - c(m-1)|, |l - c(m-1)|) / c(m-1);  NATR(m) = mean of TR over the 180 candles BEFORE m (the last 3 hours, strictly before the candle);  rank(m) = share of the coins with a NATR at m below this coin's.
  down wick (price spiked DOWN, the buy side of the earlier passes): depth = (min(o,c) - l) / min(o,c);  up wick: depth = (h - max(o,c)) / max(o,c);  share = wick / (h - l);  z = wick / (NATR x c(m-1)), the wick in typical candle ranges.
  event = depth >= DEPTH and z >= Z and share >= 0.6 and wick >= 2 x body and rank >= RANK.
  Grid of definitions COUNTED (never selected by any outcome): DEPTH 1 / 2 / 4 / 8 %, Z 3 / 5 / 8, RANK 0 / 75 / 90 / 97.5 (%) = 48 definitions, both sides each.
  PRIMARY (fixed before the counts): DEPTH 2 %, Z 5, RANK 90 -> the catalogue below; the grid shows what a looser / stricter definition does to the count only.
The tape part (stage B): the centre = the causal EMA of the last price on a 100-ms grid, half-life 30 s (the centre of `wick_sample.py`), frozen 0.2 s before the extreme print; return to the centre / to half of (centre - extreme) by first
passage in 600 s from the extreme; the tape columns at fixed instants after the extreme (notional, prints a second, with-us taker share, the repeat ratio, the decay ratio).

  srv: PYTHONPATH=/data/tk1125/code-setups nice -n 19 /data/tk592/venv/bin/python setups.py bars <out dir>
"""
import datetime as dt
import glob
import multiprocessing as mp
import os
import struct
import sys
import time

import numpy as np

ROOT = "/data/p42-tk599/tick-store"
M42 = "/data/bars/m42"
EPOCH = dt.date(1970, 1, 1)
FIRST_DATE, LAST_DATE = "2025-12-12", "2026-11-13"     # seen data; the day after is never read
DAY0 = (dt.date.fromisoformat(FIRST_DATE) - EPOCH).days
DAY1 = (dt.date.fromisoformat(LAST_DATE) - EPOCH).days
assert DAY1 < (dt.date(2026, 11, 14) - EPOCH).days
D = 1440
LOOK = 180                                             # candles of the NATR window
NMIN = (DAY1 - DAY0 + 1) * D                           # candles of the window
DEPTHS = (0.01, 0.02, 0.04, 0.08)
ZS = (3.0, 5.0, 8.0)
RANKS = (0.0, 0.75, 0.90, 0.975)
PRIMARY = (0.02, 5.0, 0.90)
SHARE, WB = 0.6, 2.0


def abs_days_of(path):
    from bars42 import read_store
    b, days, _ = read_store(path)
    return b, days


def coin_bars(sym):
    """-> (NATR float32 (NMIN,) over the window, candidate dict) for one coin; None if the coin has no minute file or no candle in the window."""
    from bars42 import decode_day
    path = f"{M42}/{sym}.m42"
    if not os.path.exists(path):
        return None
    b, days = abs_days_of(path)
    n = (DAY1 - DAY0 + 2) * D                           # one more day in front for the NATR window
    base = (DAY0 - 1) * D
    cols = np.full((5, n), np.nan)
    got = False
    for d, off, ln in days:
        if d < DAY0 - 1 or d > DAY1:
            continue
        cols[:, (d - DAY0 + 1) * D:(d - DAY0 + 2) * D] = decode_day(b[off:off + ln]).astype(np.float64)
        got = True
    if not got:
        return None
    natr, out = bar_events(cols[0] / 1e8, cols[1] / 1e8, cols[2] / 1e8, cols[3] / 1e8, cols[4] / 1e5)
    for e in out.values():
        e["i"] = e["i"] + base
    return natr[D:].astype(np.float32), out


def bar_events(o, h, l, c, q):
    """The candle features of one coin: (NATR over the 180 candles before each candle, {side: candidate arrays of the loosest cell}); the first day (D candles) of the arrays is the NATR lookback only; indices are array positions."""
    n = len(o)
    pc = np.full(n, np.nan)
    pc[1:] = c[:-1]
    tr = np.maximum.reduce([h - l, np.abs(h - pc), np.abs(l - pc)]) / pc
    cs = np.concatenate([[0.0], np.cumsum(np.nan_to_num(tr))])
    bad = np.concatenate([[0], np.cumsum(~np.isfinite(tr))])
    natr = np.full(n, np.nan)
    idx = np.arange(LOOK, n)
    ok = (bad[idx] - bad[idx - LOOK]) == 0
    natr[idx[ok]] = (cs[idx[ok]] - cs[idx[ok] - LOOK]) / LOOK     # mean of TR over [m - 180, m - 1]
    qcs = np.concatenate([[0.0], np.cumsum(np.nan_to_num(q))])
    q60 = np.full(n, np.nan)
    q60[60:] = qcs[60:n] - qcs[:n - 60]                  # quote volume of the 60 candles before m
    top, bot = np.maximum(o, c), np.minimum(o, c)
    body = np.abs(c - o)
    rng = h - l
    out = {}
    for side, wick, ref in ((1, bot - l, bot), (-1, h - top, top)):          # side +1 = down wick (the buy side)
        with np.errstate(invalid="ignore", divide="ignore"):
            depth = wick / ref
            z = wick / (natr * pc)
            share = wick / rng
        m = np.isfinite(natr) & (depth >= DEPTHS[0]) & (z >= ZS[0]) & (share >= SHARE) & (wick >= WB * body)
        m[:D] = False                                    # the front day is the NATR lookback only
        i = np.nonzero(m)[0]
        if len(i):
            out[side] = dict(i=i, depth=depth[i], z=z[i], share=share[i], wb=np.where(body[i] > 0, wick[i] / np.maximum(body[i], 1e-30), np.inf), natr=natr[i], q=q[i], q60=q60[i],
                             ret=(c[i] / o[i] - 1), pc=pc[i], px=c[i], lo=l[i], hi=h[i], op=o[i])
    return natr, out


def stage_bars(outd):
    os.makedirs(outd, exist_ok=True)
    syms = sorted(s for s in os.listdir(ROOT) if os.path.isdir(f"{ROOT}/{s}"))
    t0 = time.time()
    with mp.Pool(8) as pool:
        res = pool.map(coin_bars, syms, chunksize=4)
    keep = [(s, r) for s, r in zip(syms, res) if r is not None]
    syms2 = [s for s, _ in keep]
    NAT = np.full((len(keep), NMIN), np.nan, np.float32)
    for k, (_, r) in enumerate(keep):
        NAT[k] = r[0]
    print(f"coins in the store {len(syms)}, with minute bars in the window {len(keep)}; wall {time.time() - t0:.0f} s", flush=True)
    # candidates
    rows = []
    for k, (s, r) in enumerate(keep):
        for side, e in r[1].items():
            ne = len(e["i"])
            rows.append(dict(coin=np.full(ne, k, np.int32), side=np.full(ne, side, np.int8), **e))
    cand = {key: np.concatenate([r[key] for r in rows]) for key in rows[0]}
    mi = cand["i"] - DAY0 * D                            # candle index in the window
    # cross-section rank at the candle: the share of the coins with a NATR below this coin's
    rank = np.empty(len(mi))
    for a in range(0, len(mi), 20000):
        sl = slice(a, a + 20000)
        cols = NAT[:, mi[sl]]
        mine = NAT[cand["coin"][sl], mi[sl]]
        valid = np.isfinite(cols).sum(axis=0)
        rank[sl] = (cols < mine[None, :]).sum(axis=0) / np.maximum(valid, 1)
    cand["rank"] = rank
    np.savez_compressed(f"{outd}/candidates.npz", syms=np.array(syms2), **{k: v for k, v in cand.items()})
    # the coin-minute count of the cross-section for the denominators
    nat_valid = np.isfinite(NAT).sum()
    print(f"candidates (loosest cell) {len(mi)}; coin-minutes with a NATR {nat_valid}", flush=True)
    # the grid of definitions
    lines = ["| side | depth >= | z >= | rank >= | events | coins | coin-days |", "|---|---|---|---|---|---|---|"]
    for side in (1, -1):
        for dp in DEPTHS:
            for z in ZS:
                for rk in RANKS:
                    m = (cand["side"] == side) & (cand["depth"] >= dp) & (cand["z"] >= z) & (cand["rank"] >= rk)
                    cd = np.unique(cand["coin"][m].astype(np.int64) * 100000 + cand["i"][m] // D - DAY0)
                    lines.append(f"| {'down' if side == 1 else 'up'} | {dp * 100:g} % | {z:g} | {rk * 100:g} % | {int(m.sum())} | {len(np.unique(cand['coin'][m]))} | {len(cd)} |")
    open(f"{outd}/grid.md", "w").write("\n".join(lines) + "\n")
    print("\n".join(lines[:3]), "...", flush=True)



# ---------------------------------------------------------------- stage B: the tape around every primary event
BIN, HL, MADW, PRE_MS, POST_MS = 100, 300, 3000, 600_000, 600_000      # grid ms, EMA half-life bins (30 s), MAD window bins (300 s), the segment before / the return window after
COLS = ("coin", "side", "minute", "tx_ms", "px", "centre", "dev", "depth_bar", "depth_c", "kdev", "z", "rank", "natr", "q", "q60", "ret_candle", "close_frac", "recon", "early", "trunc",
        "half_s", "cen_s", "settle10", "settle60", "fall_s", "width_s", "N_wick", "n_wick", "maxfrac", "deeper", "n_m1", "N_m05", "N_m1", "N_p05", "N_p1", "N_p2", "N_p5", "n_p1", "n_p3", "with_p1", "against_m1", "repeat", "decay", "peak_off",
        "h_n1", "h_N1", "h_with", "h_vs_peak", "c_n1", "c_N1", "c_with", "c_vs_peak", "n_min_prints")
CI = {k: i for i, k in enumerate(COLS)}


def event_rows(job):
    """job = (sym, date, day, events dict of arrays) -> (matrix (ne, len(COLS)), status). One tape decode; the segment of one event is the 10 min before the minute .. 10 min after the extreme."""
    import pandas as pd
    from ev_tape import read_day_file
    sym, date, day, ev = job
    r = read_day_file(f"{ROOT}/{sym}/{sym}-{date}.tk", day)
    ne = len(ev["minute"])
    if r is None:
        return np.full((0, len(COLS)), np.nan), "unreadable"
    t, pe8, nv, tb = r
    p = pe8.astype(np.float64) / 1e8
    t0 = day * 86_400_000
    out = np.full((ne, len(COLS)), np.nan)
    for k in range(ne):
        row = out[k]
        side = int(ev["side"][k])
        Tm = int(ev["minute"][k]) * 60_000
        i0, i1 = np.searchsorted(t, [Tm, Tm + 60_000], side="left")
        row[CI["coin"]], row[CI["side"]], row[CI["minute"]] = ev["coin"][k], side, ev["minute"][k]
        for key in ("z", "rank", "natr", "q", "q60"):
            row[CI[key]] = ev[key][k]
        row[CI["depth_bar"]] = ev["depth"][k]
        row[CI["ret_candle"]] = ev["ret"][k]
        row[CI["n_min_prints"]] = i1 - i0
        if i1 <= i0:
            continue
        seg = p[i0:i1]
        ix = i0 + int(np.argmin(seg) if side == 1 else np.argmax(seg))          # the first print at the extreme
        px = p[ix]
        T = int(t[ix])
        row[CI["tx_ms"]], row[CI["px"]] = T, px
        bar_ext = ev["lo"][k] if side == 1 else ev["hi"][k]
        row[CI["recon"]] = float(abs(px - bar_ext) <= 1e-7 * bar_ext)
        row[CI["early"]] = float(T - t0 < PRE_MS)
        row[CI["trunc"]] = float(T + POST_MS > t0 + 86_400_000)
        # the centre: EMA (half-life 30 s) of the last price on the 100-ms grid, the bin BEFORE the previous one (the convention of wick_sample.py)
        s0 = max(t0, Tm - PRE_MS)
        nb = int((T - s0) // BIN) + 1
        a = np.searchsorted(t, s0, side="left")
        b = ix + 1
        bins = (t[a:b] - s0) // BIN
        li = np.searchsorted(bins, np.arange(nb), side="right") - 1
        last = np.where(li >= 0, p[a:b][np.maximum(li, 0)], np.nan)
        if a > 0:
            last[li < 0] = p[a - 1]                          # the price known at the segment start = the last print before it
        if nb >= 3:
            ser = pd.Series(last)
            cen = ser.ewm(halflife=HL, adjust=False, ignore_na=True).mean().to_numpy()
            bx = nb - 1                                        # the bin of the extreme print
            C = cen[bx - 2]
            lo_ = max(0, bx - 2 - MADW + 1)
            dev = np.nanmedian(np.abs(last[lo_:bx - 1] - cen[lo_:bx - 1])) * 1.4826 if (bx - 2 - lo_ + 1) >= MADW else np.nan
            dev = max(dev, 2e-4 * last[bx - 2]) if np.isfinite(dev) else np.nan      # the 2 bps floor of wick_sample.py (the tick floor is not known here)
            row[CI["centre"]], row[CI["dev"]] = C, dev
            row[CI["depth_c"]] = side * (C - px) / C
            row[CI["kdev"]] = side * (C - px) / dev if dev and dev > 0 else np.nan
            if side * (C - px) > 0:
                row[CI["close_frac"]] = side * (ev["px"][k] - px) / (side * (C - px))
                je = np.searchsorted(t, T + POST_MS, side="right")
                post = p[ix + 1:je]
                tt = t[ix + 1:je]
                rec = side * (post - px) / (side * (C - px))                 # the fraction of (centre - extreme) recovered
                hi_ = ci_ = np.zeros(0, np.int64)
                if len(post):
                    row[CI["maxfrac"]] = float(rec.max())
                    for key, (lo_ms, hi_ms) in (("settle10", (5000, 10000)), ("settle60", (30000, 60000))):          # where the price SETTLES: the median print 5 - 10 s / 30 - 60 s after the extreme, share of (centre - extreme)
                        x0, x1 = np.searchsorted(t, [T + lo_ms, T + hi_ms], side="right")
                        if x1 > x0:
                            row[CI[key]] = float(side * (np.median(p[x0:x1]) - px) / (side * (C - px)))
                    hi_ = np.nonzero(rec >= 0.5)[0]
                    ci_ = np.nonzero(rec >= 1.0)[0]
                    if len(hi_):
                        row[CI["half_s"]] = (tt[hi_[0]] - T) / 1000.0
                        pre_rec = side * (p[a:ix] - px) / (side * (C - px))         # the wick at half depth: from the last print above half before the extreme to the first one back above half
                        jj = np.nonzero(pre_rec >= 0.5)[0]
                        if len(jj):
                            ton = int(t[a + jj[-1]])
                            row[CI["fall_s"]] = (T - ton) / 1000.0
                            row[CI["width_s"]] = (int(tt[hi_[0]]) - ton) / 1000.0
                            row[CI["N_wick"]] = float(nv[a + jj[-1] + 1:ix + 2 + hi_[0]].sum())
                            row[CI["n_wick"]] = float(ix + 2 + hi_[0] - (a + jj[-1] + 1))
                    if len(ci_):
                        row[CI["cen_s"]] = (tt[ci_[0]] - T) / 1000.0
                    row[CI["deeper"]] = max(0.0, float((side * (px - post)).max())) / (side * (C - px))     # a deeper extreme AFTER this print, in the depth from the centre
                # the tape at fixed instants after the extreme (windows end at the instant; (T, T+x] never includes the extreme print itself; (T-x, T] does)
                def win(lo_ms, hi_ms):
                    x0, x1 = np.searchsorted(t, [T + lo_ms, T + hi_ms], side="right")
                    return x0, x1
                def stats(lo_ms, hi_ms):
                    x0, x1 = win(lo_ms, hi_ms)
                    return x1 - x0, float(nv[x0:x1].sum()), x0, x1
                n_m1, N_m1, _, _ = stats(-1000, 0)
                _, N_m05, _, _ = stats(-500, 0)
                _, N_p05, _, _ = stats(0, 500)
                _, N_p1, _, _ = stats(500, 1000)
                _, N_p2, _, _ = stats(1000, 2000)
                _, N_p5, _, _ = stats(2000, 5000)
                n_p1, _, x0, x1 = stats(0, 1000)
                with_p1 = (nv[x0:x1][tb[x0:x1] == (side == 1)].sum() / nv[x0:x1].sum()) if nv[x0:x1].sum() > 0 else np.nan
                n_p3, _, _, _ = stats(1000, 3000)
                _, _, y0, y1 = stats(-1000, 0)
                ag = (nv[y0:y1][tb[y0:y1] == (side == -1)].sum() / nv[y0:y1].sum()) if nv[y0:y1].sum() > 0 else np.nan
                # the 500-ms bucket of the largest notional in [-2 s, +2 s] around the extreme
                z0, z1 = np.searchsorted(t, [T - 2000, T + 2000], side="right")
                bk = np.zeros(8)
                if z1 > z0:
                    np.add.at(bk, np.minimum(((t[z0:z1] - (T - 2000)) // 500).astype(np.int64), 7), nv[z0:z1])
                peak = bk.max()
                for key, v in (("n_m1", n_m1), ("N_m05", N_m05), ("N_m1", N_m1), ("N_p05", N_p05), ("N_p1", N_p1), ("N_p2", N_p2), ("N_p5", N_p5), ("n_p1", n_p1), ("n_p3", n_p3 / 2.0), ("with_p1", with_p1), ("against_m1", ag),
                               ("repeat", N_p05 / N_m05 if N_m05 > 0 else np.nan), ("decay", (N_p2 / 2.0) / peak if peak > 0 else np.nan), ("peak_off", (int(np.argmax(bk)) * 500 - 2000) / 1000.0 if peak > 0 else np.nan)):
                    row[CI[key]] = v
                # the tape at the return: the 1 s that ends at the instant of the half / the centre crossing
                for nm, idx_ in (("h", hi_), ("c", ci_)):
                    if len(idx_):
                        Tr = int(tt[idx_[0]])
                        x0, x1 = np.searchsorted(t, [Tr - 1000, Tr], side="right")
                        Nr = float(nv[x0:x1].sum())
                        row[CI[f"{nm}_n1"]] = x1 - x0
                        row[CI[f"{nm}_N1"]] = Nr
                        row[CI[f"{nm}_with"]] = (nv[x0:x1][tb[x0:x1] == (side == 1)].sum() / Nr) if Nr > 0 else np.nan
                        row[CI[f"{nm}_vs_peak"]] = Nr / (peak * 2.0) if peak > 0 else np.nan          # the notional of the last second against a second at the peak bucket rate
    return out, "ok"


def stage_tape(cand_path, outd, primary=PRIMARY):
    zf = np.load(cand_path, allow_pickle=False)
    z = {k: zf[k] for k in zf.files}                    # an NpzFile decompresses on every access
    syms = z["syms"]
    dp, zz, rk = primary
    m = (z["depth"] >= dp) & (z["z"] >= zz) & (z["rank"] >= rk)
    idx = np.nonzero(m)[0]
    days = z["i"][idx] // D
    assert days.min() >= DAY0 and days.max() <= DAY1
    key = z["coin"][idx].astype(np.int64) * 100000 + (days - DAY0)
    order = np.argsort(key, kind="stable")
    idx, key = idx[order], key[order]
    cut = np.nonzero(np.diff(key))[0] + 1
    groups = np.split(idx, cut)
    jobs = []
    for g in groups:
        d = int(z["i"][g[0]] // D)
        date = (EPOCH + dt.timedelta(days=d)).isoformat()
        ev = dict(coin=z["coin"][g], side=z["side"][g], minute=z["i"][g], z=z["z"][g], rank=z["rank"][g], natr=z["natr"][g], q=z["q"][g], q60=z["q60"][g], depth=z["depth"][g], ret=z["ret"][g],
                  lo=z["lo"][g], hi=z["hi"][g], px=z["px"][g])
        jobs.append((str(syms[z["coin"][g[0]]]), date, d, ev))
    lim = int(os.environ.get("SMOKE", "0"))
    if lim:
        jobs = jobs[:lim]
    print(f"primary events {len(idx)} on {len(groups)} coin-days; jobs {len(jobs)}", flush=True)
    t0 = time.time()
    rows, bad = [], 0
    with mp.Pool(8) as pool:
        for k, (r, st) in enumerate(pool.imap_unordered(event_rows, jobs, chunksize=4)):
            if st != "ok":
                bad += 1
            else:
                rows.append(r)
            if k % 400 == 0:
                print(f"{k} / {len(jobs)} coin-days, {time.time() - t0:.0f} s", flush=True)
    M = np.concatenate(rows)
    os.makedirs(outd, exist_ok=True)
    np.savez_compressed(f"{outd}/events.npz", M=M, cols=np.array(COLS), syms=syms, unreadable=bad)
    print(f"events with tape {len(M)}, unreadable coin-days {bad}, wall {time.time() - t0:.0f} s", flush=True)



# ---------------------------------------------------------------- stage C: the catalogue per coin, the drawing test, the examples, the pictures
FEATS = ("depth_c", "half_s", "repeat")              # the three columns of a coin's drawing: how deep from the centre, how fast back to half, whether the volume repeats after the extreme
MIN_UNIT, MIN_PERSIST, NSHUF, SEED = 5, 6, 4000, 1125
BURST_GAP = 10                                        # minutes between two events of the same coin and side that start a new burst


def hms4(ms):
    return (EPOCH_DT + dt.timedelta(milliseconds=int(ms)) + dt.timedelta(hours=4)).strftime("%d.%m.%Y %H:%M:%S.%f")[:-3]


EPOCH_DT = dt.datetime(1970, 1, 1)


def load_events(path):
    import pandas as pd
    z = np.load(path, allow_pickle=True)
    df = pd.DataFrame(z["M"], columns=[str(c) for c in z["cols"]])
    syms = z["syms"]
    df["sym"] = [str(syms[int(c)]) for c in df["coin"]]
    df["date"] = ((df["tx_ms"].fillna(df["minute"] * 60000) // 86_400_000).astype(int)).map(lambda d: (EPOCH + dt.timedelta(days=int(d))).isoformat())
    df = df.sort_values(["sym", "side", "minute"]).reset_index(drop=True)
    gap = df.groupby(["sym", "side"])["minute"].diff().fillna(1e9) > BURST_GAP
    df["burst"] = gap.cumsum()
    df["nocentre"] = df["depth_c"] <= 0                # the lagging centre is not beyond the extreme (a wick of a pump candle above it): kept in the counts, left out of the centre columns
    df.loc[df["nocentre"], ["depth_c", "kdev"]] = np.nan
    df["depth_c"] = df["depth_c"] * 100               # % of the centre
    df["depth_bar"] = df["depth_bar"] * 100
    df["natr_pct"] = df["natr"] * 100
    df["half_cap"] = df["half_s"].fillna(600.0)
    df["ret_pct"] = df["maxfrac"] * np.abs(df["centre"] - df["px"]) / df["px"] * 100       # the best return within 600 s, % of the extreme price
    df["ret_kind"] = np.where(df["cen_s"].notna(), "centre", np.where(df["half_s"].notna(), "half", "none"))
    return df


def burst_table(df):
    import pandas as pd
    ok = df["depth_c"].notna()
    g = df[ok].groupby("burst")
    b = g.agg(sym=("sym", "first"), side=("side", "first"), minute=("minute", "min"), n=("minute", "size"), depth_c=("depth_c", "median"), half_cap=("half_cap", "median"),
              repeat=("repeat", "median"), decay=("decay", "median"), date=("date", "first"))
    b["u"] = b["sym"] + "|" + b["side"].astype(int).astype(str)
    return b.reset_index()


def feat_matrix(b):
    X = np.column_stack([np.log(np.maximum(b["depth_c"].to_numpy(), 1e-3)), np.log(b["half_cap"].to_numpy() + 0.05), np.log(np.nan_to_num(b["repeat"].to_numpy(), nan=1.0) + 0.02)])
    return (X - X.mean(0)) / X.std(0)


def spreads(X, unit_idx):
    """(units, columns): the median absolute deviation of each column inside each unit."""
    return np.array([np.median(np.abs(X[ix] - np.median(X[ix], axis=0)), axis=0) for ix in unit_idx])


def drawing_test(b):
    """Per unit (coin, side) with >= MIN_UNIT bursts: the median spread of the standardised drawing columns against the same spread of random bursts of the same count (pooled shuffle); persistence first half -> second half."""
    X = feat_matrix(b)
    units = [(u, np.nonzero((b["u"] == u).to_numpy())[0]) for u in b["u"].unique()]
    units = [(u, ix) for u, ix in units if len(ix) >= MIN_UNIT]
    rng = np.random.default_rng(SEED)
    obs3 = spreads(X, [ix for _, ix in units])
    obs = obs3.mean(axis=1)
    sizes = [len(ix) for _, ix in units]
    cnt = np.zeros(len(units))
    cnt3 = np.zeros_like(obs3)
    for _ in range(NSHUF):
        perm = rng.permutation(len(X))
        pos = 0
        sh = []
        for sz in sizes:
            sh.append(perm[pos:pos + sz])
            pos += sz
        if pos > len(X):                                    # the units are not disjoint in the shuffle only if the bursts are fewer than the sum: they are not
            raise SystemExit("units larger than the pool")
        sp3 = spreads(X, sh)
        cnt += sp3.mean(axis=1) <= obs
        cnt3 += sp3 <= obs3
    p = (cnt + 1) / (NSHUF + 1)
    p3 = (cnt3 + 1) / (NSHUF + 1)
    # persistence: the first half of a unit's bursts (by time) against the second half
    res = []
    for k, (u, ix) in enumerate(units):
        order = ix[np.argsort(b["minute"].to_numpy()[ix])]
        h = len(order) // 2
        res.append((u, len(ix), obs[k], p[k], np.median(X[order[:h]], axis=0), np.median(X[order[h:]], axis=0) if len(order) - h else np.full(3, np.nan), p3[k]))
    return X, units, res


def persist_rho(res):
    from scipy.stats import spearmanr
    rows = [r for r in res if r[1] >= MIN_PERSIST]
    out = []
    rng = np.random.default_rng(SEED + 1)
    for j, name in enumerate(FEATS):
        a = np.array([r[4][j] for r in rows])
        c = np.array([r[5][j] for r in rows])
        rho = spearmanr(a, c).statistic if len(a) > 3 else np.nan
        nul = np.array([spearmanr(a, rng.permutation(c)).statistic for _ in range(2000)]) if len(a) > 3 else np.array([np.nan])
        out.append((name, len(rows), rho, float((np.abs(nul) >= abs(rho)).mean()) if len(a) > 3 else np.nan))
    return out


def pct(x, q=(10, 50, 90)):
    x = np.asarray(x, float)
    x = x[np.isfinite(x)]
    return [float(np.percentile(x, k)) for k in q] if len(x) else [np.nan] * len(q)


def fmt(x, nd=2):
    return "–" if not np.isfinite(x) else (f"{x:.{nd}f}" if abs(x) < 1000 else f"{x:,.0f}".replace(",", " "))


def per_coin(df):
    import pandas as pd
    rows = []
    for sym, g in df.groupby("sym"):
        r = dict(coin=sym, n=len(g), down=int((g["side"] == 1).sum()), up=int((g["side"] == -1).sum()), days=g["date"].nunique(), bursts=g["burst"].nunique(),
                 depth_c_med=g["depth_c"].median(), depth_c_max=g["depth_c"].max(), depth_bar_med=g["depth_bar"].median(), natr_med=g["natr"].median() * 100, rank_med=g["rank"].median(),
                 half_1s=int((g["half_s"] <= 1).sum()), half_10s=int((g["half_s"] <= 10).sum()), half_60s=int((g["half_s"] <= 60).sum()), half_600s=int(g["half_s"].notna().sum()),
                 cen_60s=int((g["cen_s"] <= 60).sum()), cen_600s=int(g["cen_s"].notna().sum()), half_med_s=g["half_s"].median(), width_med_s=g["width_s"].median(),
                 repeat_med=g["repeat"].median(), decay_med=g["decay"].median(), with_p1_med=g["with_p1"].median(), h_with_med=g["h_with"].median(), h_vs_peak_med=g["h_vs_peak"].median(),
                 N_p05_med=g["N_p05"].median(), deeper_gt1=int((g["deeper"] > 1).sum()))
        rows.append(r)
    return pd.DataFrame(rows).sort_values(["n", "coin"], ascending=[False, True]).reset_index(drop=True)


def stage_agg(evpath, gridpath, outd):
    import pandas as pd
    df = load_events(evpath)
    os.makedirs(outd, exist_ok=True)
    pc = per_coin(df)
    pc.to_csv(f"{outd}/per-coin.csv", index=False, float_format="%.5g")
    ev_out = df.drop(columns=["coin"]).copy()
    ev_out["minute"], ev_out["tx_ms"] = ev_out["minute"].astype("int64"), ev_out["tx_ms"].astype("Int64")      # ids at full precision (a float format would cut them); a candle minute with no tape print has no tx_ms
    ev_out.insert(0, "time_gmt4", [hms4(x) if x == x else "" for x in df["tx_ms"]])
    ev_out.to_csv(f"{outd}/events.csv", index=False, float_format="%.8g")
    b = burst_table(df)
    X, units, res = drawing_test(b)
    rho = persist_rho(res)
    L = []
    w = L.append
    nd = len(df)
    w("# TK-1125 Step 0: the wick setups on history, per coin (seen data 12.12.2025 – 13.11.2026, Binance futures, descriptive)\n")
    w("Nothing here is a trial, a strategy or a verdict: it is a catalogue of events on seen data (the days of the tick store up to 13.11.2026; 14.11 – 13.12 and later never read). "
      "Definitions are ours (the owner named none, the header of `tools/p42/tk1125/setups.py` has them, written before the counts). Times are GMT+4.\n")
    w("## 1. The definition and how many were tried\n")
    w("- Candle = the 1-min bar of the merged Binance futures minute store (`/data/bars/m42`), 592 of the 593 coins of the tick store have bars in the window; the tape of the same coin-day is decoded for every event.\n"
      "- NATR(m) = mean over the 180 candles BEFORE m of max(h − l, |h − c₋₁|, |l − c₋₁|) / c₋₁ (the last 3 hours); rank(m) = the share of the coins whose NATR at m is below this coin's.\n"
      "- Down wick (price spiked down, the buy side of the earlier passes): depth = (min(o,c) − l) / min(o,c); up wick: depth = (h − max(o,c)) / max(o,c); share = wick / (h − l); z = wick / (NATR × c₋₁).\n"
      "- Event = depth ≥ DEPTH and z ≥ Z and share ≥ 0.6 and wick ≥ 2 × body and rank ≥ RANK. **48 definitions counted** (DEPTH 1 / 2 / 4 / 8 %, Z 3 / 5 / 8, RANK 0 / 75 / 90 / 97.5 %, both sides; table in section 2), "
      "**one catalogued, fixed before any count: DEPTH 2 %, Z 5, RANK 90 %** (a wick of at least 2 % and 5 typical candle-ranges on a coin in the top tenth of the cross-section by NATR). No definition was chosen by an outcome; the tape columns were not read before the definition was fixed.")
    w(f"- The tape side (stage B): the centre = the causal EMA of the last price on a 100-ms grid, half-life 30 s (the centre of `wick_sample.py`), read at the bin before the previous one of the extreme print and frozen there; "
      f"depth_c = (centre − extreme) / centre; the return = the first print at 50 % / 100 % of (centre − extreme) recovered, within 600 s after the extreme print; the tape columns are windows that END at fixed instants after the extreme print (notional, prints a second, with-us taker share, repeat and decay ratios).\n")
    w("## 2. Counts of the 48 definitions (events, coins, coin-days; counts only)\n")
    w(open(gridpath, encoding="utf-8").read())
    w("\n## 3. The catalogued set\n")
    recon = df["recon"].mean()
    w(f"- **{nd} events on {df['sym'].nunique()} coins, {df.groupby(['sym', 'date']).ngroups} coin-days, {df['burst'].nunique()} bursts** (a burst = events of one coin and side within {BURST_GAP} min of each other); down {int((df['side'] == 1).sum())}, up {int((df['side'] == -1).sum())}. "
      f"Unreadable tape days: 0 of 3 008 coin-days. Tape extreme = bar extreme on {int(df['recon'].sum())} of {int(df['recon'].notna().sum())} events with a tape print in the candle's minute ({int(df['recon'].isna().sum())} event without a print in that minute: a gap of the tape, kept in the counts; the reconciliation of the two sources); {int(df['early'].sum())} events in the first 10 min of a UTC day, {int(df['trunc'].sum())} with a 600-s return window cut by midnight, {int(df['nocentre'].sum())} with the lagging centre not beyond the extreme (kept in the counts, left out of the centre columns).")
    w(f"- Coins with at least N events (both sides): " + ", ".join(f"N={n}: {int((pc['n'] >= n).sum())}" for n in (1, 2, 3, 5, 10, 20, 50)) + f" (of the 592 coins with bars; {int(df['sym'].nunique())} have at least 1).")
    for nm, sd in (("down", 1), ("up", -1)):
        c_ = df[df["side"] == sd].groupby("sym").size()
        w(f"- {nm} wicks only: " + ", ".join(f"N={n}: {int((c_ >= n).sum())}" for n in (1, 3, 5, 10, 20)) + ".")
    cb = df.groupby("sym")["burst"].nunique()
    w("- Coins with at least N bursts (independent shocks, the unit of the drawing test): " + ", ".join(f"N={n}: {int((cb >= n).sum())}" for n in (1, 3, 5, 10, 20)) + ".")
    dd = df.groupby("date").agg(n=("sym", "size"), coins=("sym", "nunique")).sort_values("n", ascending=False)
    w(f"- Dates: {len(dd)} UTC dates carry events; the 10 busiest hold {dd['n'].head(10).sum() / nd * 100:.0f} % of the events ({', '.join(f'{k} {v.n} ev / {v.coins} coins' for k, v in dd.head(5).iterrows())} …); "
      f"dates with at least 20 coins with an event: {int((dd['coins'] >= 20).sum())}, holding {dd[dd['coins'] >= 20]['n'].sum() / nd * 100:.0f} % of the events; dates with at most 3 coins: {int((dd['coins'] <= 3).sum())}, holding {dd[dd['coins'] <= 3]['n'].sum() / nd * 100:.0f} %.")
    top = pc.head(1)
    w(f"- Concentration: the coin with the most events has {int(top['n'].iloc[0])} ({top['coin'].iloc[0]}), the 10 coins with the most hold {pc['n'].head(10).sum() / nd * 100:.0f} % of the events; coins with a single event: {int((pc['n'] == 1).sum())}.\n")
    w("Distribution over the events (percentiles 10 / 50 / 90 — a description of the set, not a headline):\n")
    w("| column | n | p10 | p50 | p90 |\n|---|---|---|---|---|")
    for lab, col, dec in (("depth from the bar, %", "depth_bar", 2), ("depth from the centre, %", "depth_c", 2), ("depth in MAD deviations", "kdev", 1), ("trailing NATR (3 h), % a candle", "natr_pct", 2), ("cross-section rank", "rank", 3),
                          ("fall from the half level to the extreme, s", "fall_s", 3), ("time to half, s (within 600 s)", "half_s", 3), ("time to the centre, s (within 600 s)", "cen_s", 2),
                          ("width of the wick at half depth, s", "width_s", 3), ("notional inside the wick, USDT", "N_wick", 0), ("prints inside the wick", "n_wick", 0),
                          ("notional 0.5 s before the extreme, USDT", "N_m05", 0), ("notional 0.5 s after, USDT", "N_p05", 0), ("repeat = 0.5 s after / 0.5 s before", "repeat", 2),
                          ("decay = (s 1 – 2 after, per 500 ms) / peak bucket", "decay", 2), ("prints in the 1 s after", "n_p1", 0), ("with-us taker share, 1 s after", "with_p1", 2),
                          ("with-us share, last 1 s before the half return", "h_with", 2), ("bar close recovered at the end of the candle (share of centre − extreme)", "close_frac", 2),
                          ("deeper extreme after, in depths", "deeper", 2), ("max recovered within 600 s, share", "maxfrac", 2), ("where the price settles, 5 – 10 s after (share of centre − extreme)", "settle10", 2), ("where it settles, 30 – 60 s after", "settle60", 2)):
        v = df[col].to_numpy(dtype=float)
        q = pct(v)
        w(f"| {lab} | {int(np.isfinite(v).sum())} | {fmt(q[0], dec)} | {fmt(q[1], dec)} | {fmt(q[2], dec)} |")
    rk = df["ret_kind"].value_counts()
    hs = df["half_s"]
    w(f"\nReturn, from the extreme print (all events, nothing excluded): to the centre within 600 s on {int(rk.get('centre', 0))} ({rk.get('centre', 0) / nd * 100:.0f} %), to half only on {int(rk.get('half', 0))}, no half return on {int(rk.get('none', 0))} ({rk.get('none', 0) / nd * 100:.0f} %); "
      f"time to half ≤ 1 s on {int((hs <= 1).sum())}, ≤ 10 s on {int((hs <= 10).sum())}, ≤ 60 s on {int((hs <= 60).sum())}; "
      f"a deeper extreme than this one by more than one depth later within 600 s on {int((df['deeper'] > 1).sum())}.\n")
    # incidence by NATR rank band (the rank is known before the candle; the band shares of the coin-minutes are fixed by the definition of the rank)
    cz = np.load(os.path.join(os.path.dirname(gridpath), "candidates.npz"), allow_pickle=False)
    cr = {k: cz[k] for k in ("side", "depth", "z", "rank")}
    tot = 251_559_009 / 1e6                                  # coin-minutes with a NATR (stage A count), millions
    w("## 3b. Does a high trailing NATR carry more wicks? (events per million coin-minutes by the rank band before the candle; DEPTH 2 % and Z 5 fixed, rank free)\n")
    w("| rank band (share of coin-minutes) | down events | down per M | up events | up per M | down, depth ≥ 4 % | per M | up, depth ≥ 4 % | per M |\n|---|---|---|---|---|---|---|---|---|")
    for lo, hi in ((0.0, 0.75), (0.75, 0.90), (0.90, 0.975), (0.975, 1.01)):
        m_ = (cr["rank"] >= lo) & (cr["rank"] < hi) & (cr["z"] >= 5)
        sh = min(hi, 1.0) - lo
        cells = []
        for sd in (1, -1):
            for dp in (0.02, 0.04):
                n_ = int((m_ & (cr["side"] == sd) & (cr["depth"] >= dp)).sum())
                cells += [str(n_), f"{n_ / (sh * tot):.1f}"]
        w(f"| {lo * 100:g} – {min(hi, 1.0) * 100:g} % ({sh * 100:g} %) | " + " | ".join(cells[0:2] + cells[4:6] + cells[2:4] + cells[6:8]) + " |")
    w("\nThe rank is a share of the coins below this coin's NATR at the minute, so a band's share of the coin-minutes is fixed (the denominators above are those shares of the 251.6 M coin-minutes with a NATR in the window). "
      "Z is measured in the coin's own NATR, so a high-NATR coin needs a wider wick to count.\n")
    mo = df.assign(month=df["date"].str[:7]).groupby("month").agg(events=("sym", "size"), coins=("sym", "nunique"), days=("date", "nunique"))
    w("Events by month (UTC): " + "; ".join(f"{k} {v.events} ev / {v.coins} coins" for k, v in mo.iterrows()) + ".\n")
    # per coin table
    w("## 4. Per coin (the coins with at least 20 events; the whole table, every coin with an event, is `per-coin.csv`, the events `events.csv`)\n")
    w("`half ≤ 1 s / 10 s / 60 s / any` = events whose price came back to half the way to the centre within that time; `centre ≤ 60 s / any` = back to the centre; `repeat`, `decay`, `with-us` = medians of the tape columns of the events of the coin.\n")
    w("| coin | events ↓ / ↑ | days | bursts | NATR % (med) | depth from centre % med [max] | half ≤1 / ≤10 / ≤60 / any s | centre ≤60 / any | median time to half s | width s | repeat | decay | with-us 1 s | deeper > 1 |")
    w("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    big = pc[pc["n"] >= 20]
    for _, r in big.iterrows():
        w(f"| {r['coin']} | {r['n']} ({r['down']} / {r['up']}) | {r['days']} | {r['bursts']} | {fmt(r['natr_med'], 2)} | {fmt(r['depth_c_med'], 1)} [{fmt(r['depth_c_max'], 1)}] | {r['half_1s']} / {r['half_10s']} / {r['half_60s']} / {r['half_600s']} | "
          f"{r['cen_60s']} / {r['cen_600s']} | {fmt(r['half_med_s'], 2)} | {fmt(r['width_med_s'], 2)} | {fmt(r['repeat_med'], 2)} | {fmt(r['decay_med'], 2)} | {fmt(r['with_p1_med'], 2)} | {r['deeper_gt1']} |")
    w(f"\n{len(big)} coins with at least 20 events hold {big['n'].sum()} of {nd} events ({big['n'].sum() / nd * 100:.0f} %); coins with 5 – 9 events: {int(((pc['n'] >= 5) & (pc['n'] < 10)).sum())}, with 2 – 4: {int(((pc['n'] >= 2) & (pc['n'] < 5)).sum())}, with one: {int((pc['n'] == 1).sum())}.\n")
    # the drawing test
    w("## 5. Does a coin repeat its own drawing? (units = coin × side with at least 5 bursts; one row per burst, the median of its events)\n")
    w("Three columns of a drawing: the depth from the centre, the time to half (600 s when none), the repeat ratio (each in log, standardised over all bursts). A unit's spread = the median absolute deviation of its bursts, averaged over the three columns. "
      f"Null: the same count of bursts drawn at random from all bursts (a pooled shuffle, {NSHUF} draws; p = share of draws with a spread at or below the observed one). Expected by chance: 5 % of the units at p ≤ 0.05.\n")
    pv = np.array([r[3] for r in res])
    nu = len(res)
    from scipy.stats import binom
    c05, c01 = int((pv <= 0.05).sum()), int((pv <= 0.01).sum())
    w(f"- Units tested: {nu} ({len({u.split('|')[0] for u, _ in units})} coins, {int(sum(len(i) for _, i in units))} of {len(b)} bursts). **Units with p ≤ 0.05: {c05} (chance expects {nu * 0.05:.1f}; P(≥ {c05} | chance) = {binom.sf(c05 - 1, nu, 0.05):.3f}); p ≤ 0.01: {c01} (chance expects {nu * 0.01:.1f}).**")
    p3 = np.array([r[6] for r in res])
    w("- Each column alone (the same shuffles): units with p ≤ 0.05 on " + ", ".join(f"{FEATS[j]}: {int((p3[:, j] <= 0.05).sum())}" for j in range(3)) + f" (chance expects {nu * 0.05:.1f} each); "
      f"units whose median time to half is under 50 ms: {int(sum(1 for u, ix in units if np.median(b['half_cap'].to_numpy()[ix]) < 0.05))} of {nu} (the pin that is back at once: that column is floored, so a unit of pins has no spread in it).")
    w(f"- Persistence: units with at least {MIN_PERSIST} bursts ({rho[0][1]}), the first half of the bursts in time against the second half, medians of the standardised column, Spearman across units: "
      + "; ".join(f"{n} rho {fmt(r_, 2)} (permutation p {fmt(p_, 3)})" for n, _, r_, p_ in rho) + ".\n")
    w("Units with p ≤ 0.05 (the spread below a random draw; the list is a count of what repeats, no coin is picked from it):\n")
    w("| unit | bursts | events | spread | p | depth from centre % (median of bursts) | time to half s (median) | repeat (median) | first half → second half medians (depth / half / repeat, standardised) |")
    w("|---|---|---|---|---|---|---|---|---|")
    bb = b.set_index("u")
    for (u, nb_, sp, p_, h1, h2, _p3) in sorted(res, key=lambda r: r[3]):
        if p_ > 0.05:
            break
        g = b[b["u"] == u]
        ne = int(g["n"].sum())
        w(f"| {u.replace('|1', ' ↓').replace('|-1', ' ↑')} | {nb_} | {ne} | {sp:.2f} | {p_:.4f} | {fmt(g['depth_c'].median(), 1)} | {fmt(g['half_cap'].median(), 2)} | {fmt(g['repeat'].median(), 2)} | "
          f"{h1[0]:+.1f} / {h1[1]:+.1f} / {h1[2]:+.1f} → {h2[0]:+.1f} / {h2[1]:+.1f} / {h2[2]:+.1f} |")
    L.append(examples(df, b, res, outd))
    open(f"{outd}/setups-report.md", "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("part 1 written", nd, nu, c05, c01, [(n, round(float(r_), 2), round(float(p_), 3)) for n, _, r_, p_ in rho], flush=True)



def pick_examples(df, b, res):
    """Nine distinct examples by rules written in the code (never by an outcome we like): the typical event of each of the three coins with the most bursts; the deepest event with a half return; the deepest with none;
    the second leg nearest to two depths; the deepest one-print wick; a burst of the unit with the smallest spread p; the deepest event of the busiest date. An event already taken is skipped by the later rules; events in the
    first 10 min of a day or with the return window cut are skipped."""
    ok = df[(df["early"] == 0) & (df["trunc"] == 0) & df["depth_c"].notna()]
    out, used = [], set()

    def take(rule, ix):
        out.append((rule, ix))
        used.add(ix)

    def avail(d):
        return d[~d.index.isin(used)]

    sd_d, sd_h = np.log(ok["depth_c"]).std(), np.log(ok["half_cap"] + 0.05).std()
    for coin in df.groupby("sym")["burst"].nunique().sort_values(ascending=False).head(3).index:
        g = avail(ok[ok["sym"] == coin])
        d = ((np.log(g["depth_c"]) - np.log(g["depth_c"]).median()) / sd_d) ** 2 + ((np.log(g["half_cap"] + 0.05) - np.log(g["half_cap"] + 0.05).median()) / sd_h) ** 2
        take(f"typical event of {coin}, one of the 3 coins with the most bursts (the event nearest to the coin's own median depth and time to half)", d.idxmin())
    take("the deepest event that came back to half within 600 s", avail(ok[ok["half_s"].notna()])["depth_c"].idxmax())
    take("the deepest event with no half return within 600 s", avail(ok[ok["half_s"].isna()])["depth_c"].idxmax())
    c2 = avail(ok[ok["deeper"].notna()])
    take("a second, deeper leg: the event whose later extreme is nearest to two more depths", (c2["deeper"] - 2.0).abs().idxmin())
    one = avail(ok[ok["width_s"] <= 0.01])
    take("the deepest one-print wick (width at half depth ≤ 10 ms) not taken above", one["depth_c"].idxmax())
    pv = sorted(res, key=lambda r: r[3])
    u = pv[0][0]
    g = b[b["u"] == u]
    first = g.loc[(np.abs(np.log(g["depth_c"]) - np.log(g["depth_c"]).median()) / sd_d + np.abs(np.log(g["half_cap"] + 0.05) - np.log(g["half_cap"] + 0.05).median()) / sd_h).idxmin()]
    cand = avail(ok[(ok["burst"] == first["burst"])])
    take(f"the unit with the smallest spread p ({u.replace('|1', ' down').replace('|-1', ' up')}, p = {pv[0][3]:.4f}): the burst nearest to its median", cand.index[0])
    busy = ok["date"].value_counts().index[0]
    gb = avail(ok[(ok["date"] == busy) & ok["half_s"].notna()])
    take(f"the deepest event of the busiest date ({busy}, {int((df['date'] == busy).sum())} events) not taken above", gb["depth_c"].idxmax())
    assert len(set(i for _, i in out)) == len(out) == 9
    return out


def path_data(sym, date, T, C, px):
    """Price per second [-120 s, +300 s] and per 100 ms [-3 s, +10 s] around the extreme print T (ms), the centre of the same EMA, the notional by taker side per 100 ms."""
    import pandas as pd
    from ev_tape import read_day_file
    day = (dt.date.fromisoformat(date) - EPOCH).days
    t, pe8, nv, tb = read_day_file(f"{ROOT}/{sym}/{sym}-{date}.tk", day)
    p = pe8.astype(np.float64) / 1e8
    s0 = max(day * 86_400_000, T - PRE_MS)
    a, b = np.searchsorted(t, [s0, T + 300_000 + 1000])
    tt, pp, nn, bb = t[a:b], p[a:b], nv[a:b], tb[a:b]
    nbin = int((T + 300_000 + 1000 - s0) // BIN) + 1
    bi = (tt - s0) // BIN
    li = np.searchsorted(bi, np.arange(nbin), side="right") - 1
    last = np.where(li >= 0, pp[np.maximum(li, 0)], np.nan)
    if a > 0:
        last[li < 0] = p[a - 1]
    cen = pd.Series(last).ewm(halflife=HL, adjust=False, ignore_na=True).mean().to_numpy()
    sec = (tt - (T - 120_000)) // 1000
    m = (sec >= 0) & (sec < 420)
    df = pd.DataFrame(dict(s=sec[m], p=pp[m])).groupby("s")["p"].agg(["min", "max", "last"]).reindex(range(420)).ffill()
    cb = cen[((T - 120_000 - s0) // BIN) + np.arange(420) * 10 + 9].astype(float) if T - 120_000 - s0 >= 0 else np.full(420, np.nan)
    zb = (tt - (T - 3000)) // BIN
    mz = (zb >= 0) & (zb < 130)
    z = pd.DataFrame(dict(b=zb[mz], p=pp[mz], buy=np.where(bb[mz], nn[mz], 0.0), sell=np.where(bb[mz], 0.0, nn[mz])))
    zg = z.groupby("b").agg(lo=("p", "min"), hi=("p", "max"), last=("p", "last"), buy=("buy", "sum"), sell=("sell", "sum")).reindex(range(130))
    zg[["lo", "hi", "last"]] = zg[["lo", "hi", "last"]].ffill().bfill()
    zg[["buy", "sell"]] = zg[["buy", "sell"]].fillna(0.0)
    return dict(sec=df.to_numpy(), cen_sec=cb, zoom=zg.to_numpy())


def plot_examples(rows, paths, png, first_no):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    fig, ax = plt.subplots(3, len(rows), figsize=(5.4 * len(rows), 8.6), gridspec_kw=dict(height_ratios=[2.2, 2.2, 1.1]))
    ax = np.array(ax).reshape(3, -1)
    for k, (r, pd_) in enumerate(zip(rows, paths)):
        side, C, px = int(r["side"]), r["centre"], r["px"]
        half = px + 0.5 * (C - px)
        x = np.arange(420) - 120
        sec = pd_["sec"]
        a0 = ax[0, k]
        a0.fill_between(x, sec[:, 0], sec[:, 1], color="#9ecae1", step="mid", label="price range of the second")
        a0.plot(x, pd_["cen_sec"], color="#636363", lw=1.0, label="centre (EMA, 30 s)")
        a0.axhline(C, color="#636363", ls="--", lw=0.8)
        a0.axhline(half, color="#f58518", ls=":", lw=1.0, label="half way")
        a0.axvline(0, color="#e45756", lw=0.9)
        a0.set_xlim(-120, 300)
        a0.set_title(f"#{first_no + k} {r['sym']}  {'down' if side == 1 else 'up'} wick {r['depth_c']:.1f} %\n{hms4(r['tx_ms'])} (GMT+4)", fontsize=10)
        a0.set_xlabel("seconds from the extreme print", fontsize=8)
        a0.tick_params(labelsize=8)
        z = pd_["zoom"]
        xz = (np.arange(130) - 30) / 10.0
        a1 = ax[1, k]
        a1.fill_between(xz, z[:, 0], z[:, 1], color="#4c78a8", step="mid")
        a1.axhline(C, color="#636363", ls="--", lw=0.8, label="centre, frozen")
        a1.axhline(half, color="#f58518", ls=":", lw=1.0, label="half way")
        a1.axhline(px, color="#e45756", lw=0.8, label="extreme")
        a1.axvline(0, color="#e45756", lw=0.9)
        a1.set_xlim(-3, 10)
        a1.set_xlabel("seconds from the extreme print, 100-ms bins", fontsize=8)
        a1.tick_params(labelsize=8)
        a2 = ax[2, k]
        a2.bar(xz, z[:, 3] / 1e3, width=0.1, color="#54a24b", label="taker buy")
        a2.bar(xz, -z[:, 4] / 1e3, width=0.1, color="#b279a2", label="taker sell")
        a2.axvline(0, color="#e45756", lw=0.9)
        a2.set_xlim(-3, 10)
        a2.set_ylabel("k USDT / 100 ms", fontsize=8)
        a2.tick_params(labelsize=8)
        if k == 0:
            a0.legend(fontsize=7, loc="best")
            a0.set_ylabel("price", fontsize=8)
            a1.legend(fontsize=7, loc="best")
            a2.legend(fontsize=7, loc="upper right")
    fig.tight_layout()
    fig.savefig(png, dpi=110)
    plt.close(fig)


def examples(df, b, res, outd):
    pick = pick_examples(df, b, res)
    L = []
    w = L.append
    w("\n## 6. Nine examples (chosen by the rules in the second column, written in the code before the rows were read; pictures `examples-1.png` … `examples-3.png`, three examples each)\n")
    w("| # | rule | coin, side | time of the extreme print, GMT+4 | depth from the centre / from the bar, % (MAD units) | back to half: % / s | back to the centre: % / s | best return in 600 s, % | notional 0.5 s before → after, USDT (repeat) | with-us share and prints in the 1 s before the half return | wick width at half depth, s |")
    w("|---|---|---|---|---|---|---|---|---|---|---|")
    rows = []
    for k, (rule, ix) in enumerate(pick, 1):
        r = df.loc[ix]
        rows.append(r)
        half_pct = 0.5 * abs(r["centre"] - r["px"]) / r["px"] * 100
        cen_pct = abs(r["centre"] - r["px"]) / r["px"] * 100
        w(f"| {k} | {rule} | {r['sym']} {'down' if r['side'] == 1 else 'up'} | {hms4(r['tx_ms'])} | {r['depth_c']:.1f} / {r['depth_bar']:.1f} ({fmt(r['kdev'], 1)}) | "
          f"{half_pct:.2f} / {fmt(r['half_s'], 3) if np.isfinite(r['half_s']) else 'none'} | {cen_pct:.2f} / {fmt(r['cen_s'], 2) if np.isfinite(r['cen_s']) else 'none'} | {r['ret_pct']:.2f} | "
          f"{fmt(r['N_m05'], 0)} → {fmt(r['N_p05'], 0)} ({r['repeat']:.2f}) | {fmt(r['h_with'], 2)}, {fmt(r['h_n1'], 0)} prints, {fmt(r['h_N1'], 0)} USDT | {fmt(r['width_s'], 3)} |")
    w("\nPictures: top row = the price per second from 120 s before to 300 s after the extreme print (blue band = lowest to highest price of the second, grey = the centre, dashed = the centre frozen at the extreme, dotted = half way, red = the extreme print); "
      "middle row = the same 3 s before to 10 s after in 100-ms bins; bottom row = the notional by taker side per 100 ms (green taker buy up, purple taker sell down).\n")
    os.makedirs(outd, exist_ok=True)
    for f in range(3):
        sel = rows[f * 3:f * 3 + 3]
        paths = [path_data(r["sym"], r["date"], int(r["tx_ms"]), r["centre"], r["px"]) for r in sel]
        plot_examples(sel, paths, f"{outd}/examples-{f + 1}.png", f * 3 + 1)
    pd_ = __import__("pandas").DataFrame([dict(no=k + 1, rule=rule, **df.loc[ix][["sym", "date", "side", "minute", "tx_ms", "depth_c", "depth_bar", "half_s", "cen_s", "ret_pct", "repeat", "decay", "h_with", "h_n1", "width_s"]].to_dict()) for k, (rule, ix) in enumerate(pick)])
    pd_["minute"], pd_["tx_ms"] = pd_["minute"].astype("int64"), pd_["tx_ms"].astype("int64")      # the examples all have a print
    pd_.to_csv(f"{outd}/examples.csv", index=False, float_format="%.8g")
    return "\n".join(L) + "\n"


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "bars":
        stage_bars(sys.argv[2])
    elif cmd == "tape":
        stage_tape(sys.argv[2], sys.argv[3])
    elif cmd == "agg":
        stage_agg(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        raise SystemExit(f"unknown {cmd}")
