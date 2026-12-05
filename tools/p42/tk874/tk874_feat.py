#!/usr/bin/env python3
"""TK-874: causal pre-signal features of the 436 base trades — $ turnover, hourly compression, cascade compactness.

  /data/tk592/venv/bin/python tk874_feat.py <out dir>      (srv; env TK874_JOBS; needs /data/tk871/in/trades_table.csv, /data/tk863/pivots.json, /data/tk864/code/tape.py, /data/tk866/rest)

Anchor = the signal ms of the trade (`sig` of TK-863 pivots.json); ONLY prints with t < sig are used (tick store / aggTrades zip; the 14 F trades after 24.11 have no tape ->
1-minute REST klines of the closed minutes before the signal, same windows rounded to minutes).
Windows ending at the signal: hour k = [sig-(k+1) h, sig-k h), k = 0 is the last hour; quarter q = [sig-(q+1) 15 min, sig-q 15 min), q = 0 is the last quarter.
  nc24, qv24      prints / quote volume ($ = price x qty) of the 24 h before the signal;   n60, qv60 the last hour
  mps24, mps60    mean print size in $ (qv / n);   mps_ratio = mps60 / mps24
  med_n, med_qv, med_rng   median over the 23 earlier hours (k = 1..23, windows with a print) of the hourly print count / $ / range (high-low)/low in %
  act_n = n60 / med_n,  act_qv = qv60 / med_qv,  rng_ratio = rng60 / med_rng            (< 1 = a quieter / tighter last hour than the day's typical hour)
  l685_n = n60 / (nc24 / 24),  l685_qv = qv60 / (qv24 / 24)                              (L-685 «last hour vs the day's average hour»)
  rng15_ratio     range of the last quarter / median range of the 95 earlier quarters (windows with a print)
  hist_h          hours of the 24 with a print (young coins)
Cascade (from the 436 pivots of TK-863): members = the setup lows (time-ordered extremum minutes, price), n_mem; gap_pct = max over successive members |p[k+1]-p[k]| / min(p) in %,
  gap_natr = gap_pct / NATR30 (TK-863, %);  span_pct = (max-min)/min in %, span_natr = span_pct / NATR30.
"""
import json
import os
import sys
from multiprocessing import Pool

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/tk864/code")
import tape as TP  # noqa: E402

OUT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk874/out"
TRADES = "/data/tk871/in/trades_table.csv"
PIV = "/data/tk863/pivots.json"
REST = "/data/tk866/rest"
MIN, HOUR, DAY = 60_000, 3_600_000, 86_400_000


def win_stats(t, p, q, edges):
    """prints t[i] in [edges[j], edges[j+1]) -> n, qv, hi, lo per window (p e8 int, q qty)."""
    idx = np.searchsorted(t, edges, "left")
    notional = p.astype(np.float64) * q / 1e8
    cs = np.concatenate([[0.0], np.cumsum(notional)])
    n = np.diff(idx)
    qv = cs[idx[1:]] - cs[idx[:-1]]
    hi = np.full(len(n), np.nan)
    lo = np.full(len(n), np.nan)
    for j in range(len(n)):
        if n[j] > 0:
            seg = p[idx[j]:idx[j + 1]]
            hi[j], lo[j] = seg.max(), seg.min()
    return n, qv, hi, lo


def rest_frame(sym):
    fs = [f for f in os.listdir(REST) if f.startswith(sym + "-")] if os.path.isdir(REST) else []
    if not fs:
        return None
    return pd.concat([pd.read_csv(f"{REST}/{f}") for f in fs]).drop_duplicates("open_time").sort_values("open_time")


def kline_windows(kl, sig, nwin, width_min):
    """closed minutes before the signal, windows of width_min minutes, window 0 = the last one."""
    m_end = sig // MIN - 1
    m0 = m_end - nwin * width_min + 1
    nb = nwin * width_min
    cnt = np.zeros(nb)
    qv = np.zeros(nb)
    hi = np.full(nb, np.nan)
    lo = np.full(nb, np.nan)
    i = (kl["open_time"].to_numpy() // MIN - m0).astype(np.int64)
    ok = (i >= 0) & (i < nb)
    i = i[ok]
    cnt[i] = kl["count"].to_numpy()[ok]
    qv[i] = kl["qv"].to_numpy()[ok]
    hi[i] = kl["high"].to_numpy()[ok]
    lo[i] = kl["low"].to_numpy()[ok]
    z = cnt == 0
    hi[z] = lo[z] = np.nan
    cnt, qv, hi, lo = (a.reshape(nwin, width_min) for a in (cnt, qv, hi, lo))
    n = cnt.sum(1)[::-1]
    qvw = qv.sum(1)[::-1]
    allnan = np.isnan(hi).all(1)
    hw = np.where(allnan, np.nan, np.max(np.where(np.isnan(hi), -np.inf, hi), axis=1))[::-1]
    lw = np.where(allnan, np.nan, np.min(np.where(np.isnan(lo), np.inf, lo), axis=1))[::-1]
    return n, qvw, hw, lw


def feats_from_windows(h, nq, qq_hi, qq_lo, hist_h):
    """h = (n, qv, hi, lo) per hour (index 0 = last hour, 24 windows); q = per quarter (96)."""
    n, qv, hi, lo = h
    o = {}
    o["nc24"] = float(n.sum())
    o["qv24"] = float(qv.sum())
    o["n60"] = float(n[0])
    o["qv60"] = float(qv[0])
    o["mps24"] = o["qv24"] / o["nc24"] if o["nc24"] else np.nan
    o["mps60"] = o["qv60"] / o["n60"] if o["n60"] else np.nan
    o["mps_ratio"] = o["mps60"] / o["mps24"] if o["mps24"] else np.nan
    rng = (hi - lo) / lo * 100
    pre = n[1:] > 0
    med_n = float(np.median(n[1:][pre])) if pre.any() else np.nan
    med_qv = float(np.median(qv[1:][pre])) if pre.any() else np.nan
    med_rng = float(np.median(rng[1:][pre])) if pre.any() else np.nan
    o["rng60"] = float(rng[0]) if n[0] > 0 else 0.0
    o["med_n"], o["med_qv"], o["med_rng"] = med_n, med_qv, med_rng
    o["act_n"] = o["n60"] / med_n if med_n else np.nan
    o["act_qv"] = o["qv60"] / med_qv if med_qv else np.nan
    o["rng_ratio"] = o["rng60"] / med_rng if med_rng else np.nan
    o["l685_n"] = o["n60"] / (o["nc24"] / 24) if o["nc24"] else np.nan
    o["l685_qv"] = o["qv60"] / (o["qv24"] / 24) if o["qv24"] else np.nan
    qr = (qq_hi - qq_lo) / qq_lo * 100
    qp = nq[1:] > 0
    mq = float(np.median(qr[1:][qp])) if qp.any() else np.nan
    o["rng15"] = float(qr[0]) if nq[0] > 0 else 0.0
    o["rng15_ratio"] = o["rng15"] / mq if mq else np.nan
    o["hist_h"] = hist_h
    return o


def do_sym(args):
    sym, rows = args
    tape = TP.Tape(sym, keep=4)
    kl = None
    out = []
    for r in rows:
        sig = int(r["sig"])
        o = {"i": r["i"], "sym": sym, "sig": sig}
        d_lo = (sig - DAY) // DAY
        d_hi = sig // DAY
        have = tape.day(d_hi) is not None
        if have:
            t, p, q, bm = tape.span(sig - DAY, sig - 1)
            if len(t) == 0:
                have = False
        if have:
            eh = sig - (np.arange(24, -1, -1)) * HOUR
            eq = sig - (np.arange(96, -1, -1)) * (15 * MIN)
            n, qv, hi, lo = (a[::-1] for a in win_stats(t, p, q, eh))
            nq, _, hq, lq = (a[::-1] for a in win_stats(t, p, q, eq))
            hist_h = int((n > 0).sum())
            o.update(feats_from_windows((n, qv, hi, lo), nq, hq, lq, hist_h))
            o["src"] = "tick"
            # mechanism diagnostics (post-hoc, not hypotheses): drift, taker-sell share, location in the 24 h range
            k1 = int(np.searchsorted(t, sig - HOUR, "left"))
            k15 = int(np.searchsorted(t, sig - 15 * MIN, "left"))
            if k1 < len(t):
                o["ret60"] = (p[-1] / p[k1] - 1) * 100
                nv = p[k1:].astype(np.float64) * q[k1:]
                o["sell60"] = float(nv[bm[k1:]].sum() / nv.sum()) if nv.sum() > 0 else np.nan
            if k15 < len(t):
                o["ret15"] = (p[-1] / p[k15] - 1) * 100
                nv = p[k15:].astype(np.float64) * q[k15:]
                o["sell15"] = float(nv[bm[k15:]].sum() / nv.sum()) if nv.sum() > 0 else np.nan
            hi24, lo24 = p.max(), p.min()
            o["pos24"] = float((p[-1] - lo24) / (hi24 - lo24)) if hi24 > lo24 else np.nan
        else:
            if kl is None:
                kl = rest_frame(sym)
            if kl is None:
                o["src"] = "none"
                out.append(o)
                continue
            h = kline_windows(kl, sig, 24, 60)
            qn, _, qh, ql = kline_windows(kl, sig, 96, 15)
            o.update(feats_from_windows(h, qn, qh, ql, int((h[0] > 0).sum())))
            o["src"] = "rest"
        out.append(o)
    return out


def main():
    os.makedirs(OUT, exist_ok=True)
    tab = pd.read_csv(TRADES, usecols=["i", "sym", "entry_ms", "exit_ms", "kind3", "usd", "period", "natr30", "mfe", "mae"])
    piv = json.load(open(PIV))
    tab["sig"] = tab["i"].map(lambda i: piv[str(i)]["sig"])
    tab["L"] = tab["i"].map(lambda i: piv[str(i)]["L"])
    gaps, spans, nm = [], [], []
    for i in tab["i"]:
        ps = [x[1] for x in sorted(piv[str(i)]["piv"])]
        g = max((abs(b - a) / min(a, b) * 100 for a, b in zip(ps[:-1], ps[1:])), default=0.0)
        gaps.append(g)
        spans.append((max(ps) - min(ps)) / min(ps) * 100)
        nm.append(len(ps))
    tab["n_mem"], tab["gap_pct"], tab["span_pct"] = nm, gaps, spans
    tab["gap_natr"] = tab["gap_pct"] / tab["natr30"]
    tab["span_natr"] = tab["span_pct"] / tab["natr30"]
    jobs = [(s, g.to_dict("records")) for s, g in tab.groupby("sym")]
    jobs.sort(key=lambda j: -len(j[1]))
    res = []
    with Pool(int(os.environ.get("TK874_JOBS", "3"))) as pool:
        for k, r in enumerate(pool.imap_unordered(do_sym, jobs, chunksize=1)):
            res += r
            if k % 40 == 0:
                print("sym", k, "/", len(jobs), flush=True)
    f = pd.DataFrame(res).drop(columns=["sym", "sig"])
    m = tab.merge(f, on="i", how="left", validate="1:1")
    m.to_csv(f"{OUT}/feat436.csv", index=False)
    print("done", len(m), m["src"].value_counts(dropna=False).to_dict(), flush=True)


if __name__ == "__main__":
    main()
