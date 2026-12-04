#!/usr/bin/env python3
"""TK-858 dissection (srv, descriptive, no P&L): why «false breakout above L, price returns to L» fails — on the tape.

  python3 dissect.py -> /data/p42-tk858/dis/features.csv, sep.md, charts/<group>-<i>.png

Groups (base В-254, 429 trades of «Сделки» · «База (бот)»): a = base 4 % stops; b = non-stop trades whose lot 1 went ≥ 1,5 % against
(max price / lot-1 entry − 1, tick store) and then did not stop; c = other losers (non-stop, < 1,5 % against, P&L ≤ 0).
Decision point D (causal): the first tape trade ≥ lot-1 entry × 1,015 (a, b); for c (never reach it) D = the peak against (descriptive only).
Every feature uses only trades / bars up to D (or before the entry). Market: BTCUSDT and the median of all cache contracts (engine .b42 1m
cache of the window) — return from the close of the minute before the entry to the minute of D. Short side: «against» = price up.
"""
import csv
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
sys.path.insert(0, "/data/p42-tk816/code")
import lib858 as L  # noqa: E402
import tape as TP  # noqa: E402

TP.ZIP_DIRS = TP.ZIP_DIRS + ["/data/p42-tk803/w-2026-12-02/n2/tree/aggtrades"]
OUT = "/data/p42-tk858/dis"
DTH = 0.015
WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24")]       # = tk856_build WIN (T0, owned entry days)
FWD = ("/data/p42-tk803/w-2026-12-02/n2/cache", "2026-11-05")
GMT4 = dt.timedelta(hours=4)


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def cache_of(entry_ms):
    d = L.day(entry_ms).isoformat()
    for w, t0, lo, hi in WIN:
        if lo <= d <= hi:
            return f"/data/p42-tk621/{w}/cache", ms(t0)
    return FWD[0], ms(FWD[1])


class Market:
    """closes of all contracts of a window cache (memmap), minute index from T0."""
    def __init__(self, root, t0):
        self.t0, self.mm = t0, {}
        for f in sorted(glob.glob(f"{root}/*.b42")):
            with open(f, "rb") as fh:
                h = fh.read(8)
            if h[:4] != b"B42\x01":
                continue
            n = int.from_bytes(h[4:8], "little")
            self.mm[os.path.basename(f)[:-4]] = np.memmap(f, dtype="<i8", mode="r", offset=8, shape=(5, n))

    def ret(self, sym, m0, m1, excl=None):
        """(BTC return %, median return % over contracts) from close of minute m0 to close of minute m1 (window minutes)."""
        rs, btc = [], None
        for s, a in self.mm.items():
            if s == excl or m1 >= a.shape[1] or m0 < 0:
                continue
            c0, c1 = a[3, m0], a[3, m1]
            if c0 <= 0 or c1 <= 0:
                continue
            r = (c1 / c0 - 1) * 100
            rs.append(r)
            if s == "BTCUSDT":
                btc = r
        return btc, (float(np.median(rs)) if rs else None), len(rs)


def flow(t, p, q, bm, a, b):
    """taker-buy share of quote volume, quote $ per minute, trades per minute on [a, b)."""
    i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "left")
    if i1 <= i0:
        return None, 0.0, 0.0
    v = q[i0:i1] * p[i0:i1] / 1e8
    buy = v[~bm[i0:i1]].sum()
    mins = max((b - a) / 60000, 1 / 60)
    return float(buy / v.sum()) if v.sum() > 0 else None, float(v.sum() / mins), float((i1 - i0) / mins)


def feats(tr, mk):
    t0 = tr.entry_ms
    T, P, Q, BM = TP.Tape(tr.sym, keep=4).span(t0 - 20 * 60000, tr.last_ms)
    k0 = np.searchsorted(T, t0, "left")
    tt, pp = T[k0:], P[k0:]
    e1 = tr.e1
    if tr.kind == "stop":
        g = "a"
    else:
        g = "b" if pp.max() >= e1 * (1 + DTH) else ("c" if tr.pnl <= 0 else None)
    if g is None:
        return None
    pk = int(np.argmax(pp))                       # peak against (for a: up to the stop)
    hitD = np.nonzero(pp >= e1 * (1 + DTH))[0]
    kD = int(hitD[0]) if len(hitD) else pk
    tD = int(tt[kD])
    seg = pp[:kD + 1]
    sg_t = tt[:kD + 1]
    move = max(float(seg.max()) - e1, 1.0)
    # shape: largest 60 s rise share, deepest pullback inside the leg, staircase of higher 1m lows above the entry
    import pandas as pd
    ser = pd.Series(seg.astype(np.float64), index=pd.to_datetime(sg_t, unit="ms"))
    rise60 = max(float((ser - ser.rolling("60s").min()).max()), 0.0)
    runmax = np.maximum.accumulate(seg)
    pull = float(((runmax - seg) / e1).max() * 100)
    m0, mD = t0 // 60000, tD // 60000
    lows = [tr.Lo(m, m + 1) for m in range(m0, mD + 1)]
    lows = [x for x in lows if x is not None]
    sw = [lows[i] for i in range(1, len(lows) - 1) if lows[i] <= lows[i - 1] and lows[i] <= lows[i + 1]]
    hl = sum(1 for i in range(1, len(sw)) if sw[i] > sw[i - 1] and sw[i] > e1)
    # level: closest approach and touch before D, time in profit, post-entry base above L (longest run of 1m closes in a 0,4 % band)
    near = float((seg.min() / tr.L - 1) * 100)
    touched = bool((seg <= tr.L).any())
    dtt = np.diff(np.r_[sg_t, tD])
    in_profit = float(dtt[seg < e1].sum() / max(tD - t0, 1))
    best, cur, lo_, hi_ = 0, 0, None, None
    for m in range(m0, mD):
        i = np.searchsorted(tr.bmin, m)
        if i >= len(tr.bmin) or tr.bmin[i] != m:
            continue
        c = tr.bars[i, 4]
        if lo_ is None or max(hi_, c) - min(lo_, c) > 0.004 * e1:
            lo_, hi_, cur = c, c, 1
        else:
            lo_, hi_, cur = min(lo_, c), max(hi_, c), cur + 1
        best = max(best, cur)
    # flow: approach leg (15 min before the entry) vs adverse leg (entry -> D) vs last 60 s before D
    fa = flow(T, P, Q, BM, t0 - 15 * 60000, t0)
    fl = flow(T, P, Q, BM, t0, tD)
    f60 = flow(T, P, Q, BM, max(t0, tD - 60000), tD + 1)
    # absorption: buy $ in the last minute vs the max 1m buy $ of the leg
    bbuy = []
    for m in range(m0, mD + 1):
        i0, i1 = np.searchsorted(T, m * 60000), np.searchsorted(T, (m + 1) * 60000)
        v = Q[i0:i1] * P[i0:i1] / 1e8
        bbuy.append(float(v[~BM[i0:i1]].sum()))
    absorb = bbuy[-1] / max(bbuy) if bbuy and max(bbuy) > 0 else None
    # market
    cw, ct0 = mk
    mm0, mmD = (t0 - ct0) // 60000 - 1, (tD - ct0) // 60000
    btcD, medD, nmk = cw.ret(tr.sym, mm0, mmD, excl=tr.sym)
    btc60, med60, _ = cw.ret(tr.sym, mm0 - 60, mm0, excl=tr.sym)
    # context before the entry (1m bars of the tape)
    def cl(m):
        i = np.searchsorted(tr.bmin, m, "right") - 1
        return tr.bars[i, 4] if i >= 0 else None
    c60, c360 = cl(m0 - 61), cl(m0 - 361)
    hi6 = tr.H(m0 - 360, m0)
    atr = np.mean([(tr.H(m, m + 5) - tr.Lo(m, m + 5)) for m in range(m0 - m0 % 5 - 60, m0 - m0 % 5, 5) if tr.H(m, m + 5)]) / e1 * 100
    return dict(g=g, i=tr.i, sym=tr.sym, entry=(dt.datetime.fromtimestamp(t0 / 1000, dt.timezone.utc) + GMT4).strftime("%d.%m %H:%M"),
                kind=tr.kind, usd=round(tr.pnl * 3, 2), against_max=round((pp.max() / e1 - 1) * 100, 2), t_peak_min=round((tt[pk] - t0) / 60000, 1),
                tD_min=round((tD - t0) / 60000, 2), e1_L=round((e1 / tr.L - 1) * 100, 3), lot2_by_D=int(1 in tr.ent and tr.ent[1][0] <= tD),
                near_L=round(near, 3), touched_L=int(touched), in_profit_share=round(in_profit, 3), base_min=best,
                rise60_share=round(rise60 / move, 3), pull_max=round(pull, 3), higher_lows=hl,
                buy_appr=fa[0], buy_leg=fl[0], buy_60=f60[0], vol_appr=fa[1], vol_leg=fl[1], vol_60=f60[1],
                vol_ratio=round(fl[1] / fa[1], 3) if fa[1] else None, rate_ratio=round(fl[2] / fa[2], 3) if fa[2] else None,
                vol60_ratio=round(f60[1] / fl[1], 3) if fl[1] else None, absorb=absorb,
                btc_D=btcD, mkt_D=medD, btc_60pre=btc60, mkt_60pre=med60, n_mkt=nmk,
                coin_60pre=round((e1 / c60 - 1) * 100, 2) if c60 else None, coin_6h=round((e1 / c360 - 1) * 100, 2) if c360 else None,
                below_6h_hi=round((hi6 / e1 - 1) * 100, 2) if hi6 else None, atr5=round(float(atr), 3),
                hour4=(dt.datetime.fromtimestamp(t0 / 1000, dt.timezone.utc) + GMT4).hour, tD=tD, tpk=int(tt[pk]))


def chart(tr, f, path):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    a, b = tr.entry_ms - 20 * 60000, tr.last_ms + 10 * 60000
    T, P, Q, BM = TP.Tape(tr.sym, keep=4).span(a, b)
    x = (T - tr.entry_ms) / 60000
    fig, (ax, ax2) = plt.subplots(2, 1, figsize=(11, 6.5), sharex=True, gridspec_kw={"height_ratios": [3, 1.3]})
    ax.plot(x, P / 1e8, lw=0.6, color="#444")
    for y, lab, c in [(tr.L, "L", "#1f77b4"), (tr.e1, "lot 1", "#2ca02c"), (tr.e1 * 1.04, "stop 4 %", "#d62728"), (tr.e1 * (1 + DTH), "D +1,5 %", "#ff7f0e")]:
        ax.axhline(y / 1e8, color=c, lw=0.8, ls="--")
        ax.text(x[0], y / 1e8, f" {lab}", color=c, fontsize=8, va="bottom")
    if 1 in tr.ent:
        ax.axhline(tr.ent[1][1] / 1e8, color="#9467bd", lw=0.8, ls=":")
        ax.text(x[0], tr.ent[1][1] / 1e8, " lot 2", color="#9467bd", fontsize=8, va="top")
    for fl_ in tr.fills:
        ax.plot((fl_[0] - tr.entry_ms) / 60000, fl_[4] / 1e8, marker="v" if fl_[1] in ("e1", "e2") else "o", ms=5,
                color="#2ca02c" if fl_[1] in ("e1", "e2") else "#d62728")
    ax.axvline((f["tD"] - tr.entry_ms) / 60000, color="#ff7f0e", lw=0.8)
    ax.set_title(f"{f['g']} · {tr.sym} {f['entry']} GMT+4 · {tr.kind} {f['usd']:+.2f} $ lev 3 · max against {f['against_max']} % · "
                 f"buy share appr/leg/60s {f['buy_appr'] or 0:.2f}/{f['buy_leg'] or 0:.2f}/{f['buy_60'] or 0:.2f} · mkt D {f['mkt_D'] or 0:+.2f} % BTC {f['btc_D'] or 0:+.2f} %", fontsize=8)
    m = (T // 60000 - tr.entry_ms // 60000)
    v = Q * P / 1e8
    um = np.unique(m)
    buy = np.array([v[(m == k) & ~BM].sum() for k in um]) / 1e3
    sell = np.array([v[(m == k) & BM].sum() for k in um]) / 1e3
    ax2.bar(um + 0.5, buy, width=0.9, color="#2ca02c", label="taker buy k$")
    ax2.bar(um + 0.5, -sell, width=0.9, color="#d62728", label="taker sell k$")
    ax2.axhline(0, color="#888", lw=0.5)
    ax2.legend(fontsize=7, loc="upper left")
    ax2.set_xlabel("minutes from lot-1 entry")
    fig.tight_layout()
    fig.savefig(path, dpi=90)
    plt.close(fig)


def main():
    os.makedirs(f"{OUT}/charts", exist_ok=True)
    T = L.load()
    rows, cache = [], {}
    for tr in T:
        key = cache_of(tr.entry_ms)
        if key not in cache:
            cache.clear()
            cache[key] = Market(*key)
        f = feats(tr, (cache[key], key[1]))
        if f:
            rows.append(f)
    cols = list(rows[0])
    with open(f"{OUT}/features.csv", "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    TT = {tr.i: tr for tr in T}
    for g in "abc":
        rs = sorted([r for r in rows if r["g"] == g], key=lambda r: (r["usd"] if g != "b" else -r["against_max"]))
        pick = rs[:6] if g != "a" else ([r for r in rs if r["sym"] == "AKEUSDT"] + [r for r in rs if r["sym"] != "AKEUSDT"][:5])
        for r in pick:
            chart(TT[r["i"]], r, f"{OUT}/charts/{g}-{r['i']}-{r['sym']}.png")
    print("rows", len(rows), {g: sum(1 for r in rows if r["g"] == g) for g in "abc"})


if __name__ == "__main__":
    main()
