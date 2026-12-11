#!/usr/bin/env python3
"""TK-1001 critic (docs/research/reviews/tk1001-critic-2026-12-11.md): the same 639 first-come rows of `x_e25_cn`, read against
(1) a chance null (trade results shuffled over the trade sequence, month counts kept) and
(2) the move of the TRADED coin around its own entry (1-minute bars of that coin: the hours before, the hours after, its place in the 24 h range, its age in the store).

  ssh srv 'systemd-run --unit=tk1001c-1 --collect --wait --pipe -p MemoryMax=8G -p CPUQuota=200% -p Nice=15 /data/tk592/venv/bin/python -I - /data/tk1001/out/market.npz' < tools/p42/tk1001/critic.py > out.txt

Reads only; prints the report, then the line `=====CSV=====` and the per-trade table. No engine run, no download.
"""
import datetime as dt
import math
import os
import sys

import numpy as np
from scipy.stats import rankdata

sys.path.insert(1, "/data/tk985/code-s1b-a3")
sys.path.insert(1, "/data/tk1001/code")
import bars42  # noqa: E402
import ev_tape as T  # noqa: E402

SEED, B = 10011, 10000
ROOT = "/data/tk1000/p/run"
STORE, CACHE = "/data/bars/m42", "/data/tk1000/w/n2/cache"
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 12, 10)
EPOCH = dt.date(1970, 1, 1)
CACHE_T0 = (dt.date(2026, 11, 5) - EPOCH).days
LOOKS = [0]


def P(s=""):
    print(s)


def f(v, d=2, sign=True):
    if v is None or (isinstance(v, float) and not math.isfinite(v)):
        return "—"
    s = f"{v:+.{d}f}" if sign else f"{v:.{d}f}"
    return s.replace(".", ",")


def pear(x, y):
    x, y = np.asarray(x, float), np.asarray(y, float)
    xm, ym = x - x.mean(), y - y.mean()
    d = math.sqrt((xm ** 2).sum() * (ym ** 2).sum())
    return float((xm * ym).sum() / d) if d > 0 else float("nan")


def spear(x, y):
    return pear(rankdata(x), rankdata(y))


# ───────────────────────────── minute bars of one coin ─────────────────────────────
class Coin:
    def __init__(self, sym):
        self.idx, self.b = {}, None
        p = f"{STORE}/{sym}.m42"
        if os.path.exists(p):
            self.b, ds, _ = bars42.read_store(p)
            self.idx = {d: (off, ln) for d, off, ln in ds}
        self.cn, self.cm = 0, None
        pc = f"{CACHE}/{sym}.b42"
        if os.path.exists(pc):
            self.cn, self.cm, _ = bars42.load_full(pc)
        self.first = min(self.idx) if self.idx else CACHE_T0
        self.mem = {}

    def day(self, d):
        if d in self.mem:
            return self.mem[d]
        out = None
        k = d - CACHE_T0
        if self.cm is not None and 0 <= k and (k + 1) * 1440 <= self.cn:
            dd = self.cm[:, k * 1440:(k + 1) * 1440]
            if (dd[3] > 0).sum() >= 1:
                out = dd
        if out is None and d in self.idx:
            off, ln = self.idx[d]
            out = bars42.decode_day(self.b[off:off + ln])
        if out is None:
            out = np.zeros((5, 1440), np.int64)
        self.mem[d] = out
        return out

    def span(self, m0, m1):
        """o, h, l, c (float, 0 = no bar) of the absolute minutes m0..m1 inclusive."""
        d0, d1 = m0 // 1440, m1 // 1440
        a = np.concatenate([self.day(d)[:4] for d in range(d0, d1 + 1)], axis=1) / 1e8
        return a[:, m0 - d0 * 1440:m1 - d0 * 1440 + 1]


def last_close(c, i, back=30):
    for j in range(i, max(i - back, -1), -1):
        if c[j] > 0:
            return float(c[j])
    return float("nan")


def features(rows):
    coins = {}
    for r in rows:
        s = r["sym"]
        if s not in coins:
            coins[s] = Coin(s)
        co = coins[s]
        m = r["ent"] // 60000
        a = co.span(m - 1440 - 30, m + 240)          # index of minute m = 1470
        c, h, l = a[3], a[1], a[2]
        px = r["ent_px"] / 1e8
        i = 1470
        for k, name in ((60, "pre1"), (240, "pre4"), (1440, "pre24")):
            v = last_close(c, i - k)
            r[name] = (px / v - 1) * 100 if v == v else float("nan")
        for k, name in ((60, "post1"), (240, "post4")):
            v = last_close(c, i + k, back=k - 1)
            r[name] = (v / px - 1) * 100 if v == v and c[i + 1:i + k + 1].max() > 0 else float("nan")
        hh, ll = h[i - 1440:i], l[i - 1440:i]
        ok = (hh > 0) & (ll > 0)
        if ok.sum() >= 720:
            hi, lo = hh[ok].max(), ll[ok].min()
            r["pos24"] = (px - lo) / (hi - lo) * 100 if hi > lo else float("nan")
            r["rng24"] = (hi - lo) / lo * 100
        else:
            r["pos24"] = r["rng24"] = float("nan")
        r["age"] = m // 1440 - co.first
        r["hold"] = (r["ext"] - r["ent"]) / 60000.0
        r["pct"] = r["pnl"] / 25.0
    return min(c.first for c in coins.values())


# ───────────────────────────── statistics ─────────────────────────────
def cluster_idx(rng, days):
    """Per draw: trade indices of a resample of the entry days (a day = one cluster)."""
    u, inv = np.unique(days, return_inverse=True)
    by = [np.flatnonzero(inv == k) for k in range(len(u))]
    for _ in range(B):
        yield np.concatenate([by[k] for k in rng.integers(0, len(u), len(u))])


def split_table(rows, key, title, note=""):
    """The claim at the coin's own clock: trades whose coin fell (key < 0) against rose (key >= 0), both cost lines, day-cluster interval of the difference."""
    LOOKS[0] += 1
    sel = [r for r in rows if r[key] == r[key]]
    x = np.array([r[key] for r in sel])
    y = np.array([r["pct"] for r in sel])
    days = np.array([r["day"] for r in sel])
    P(f"### {title} (n {len(sel)} of {len(rows)}){note}")
    P()
    P("| the coin | trades | stops n · Σ % | small n · Σ % | wins n · Σ % | Σ % | per trade % | stop share % | win rate % |")
    P("|---|---|---|---|---|---|---|---|---|")
    for lab, m in (("fell (< 0)", x < 0), ("rose (≥ 0)", x >= 0)):
        g = [r for r, mm in zip(sel, m) if mm]
        ln = []
        for c in ("stop", "small", "win"):
            v = [r["pct"] for r in g if r["cl"] == c]
            ln.append(f"{len(v)} · {f(sum(v))}")
        n = max(len(g), 1)
        P(f"| {lab} | {len(g)} | {ln[0]} | {ln[1]} | {ln[2]} | {f(sum(r['pct'] for r in g))} | {f(sum(r['pct'] for r in g) / n, 3)} | {f(sum(r['cl'] == 'stop' for r in g) / n * 100, 1, False)} | {f(sum(r['cl'] == 'win' for r in g) / n * 100, 1, False)} |")
    rng = np.random.default_rng(SEED)
    dif, rho = [], []
    for ix in cluster_idx(rng, days):
        xx, yy = x[ix], y[ix]
        a, b = yy[xx >= 0], yy[xx < 0]
        if len(a) and len(b):
            dif.append(a.mean() - b.mean())
        rho.append(spear(xx, yy))
    if min((x >= 0).sum(), (x < 0).sum()) < 20:
        P()
        P("One side has fewer than 20 trades: a short breakout is entered on a coin that is already falling at this clock — the split at 0 does not exist here; see the thirds below.")
        P()
        return
    d0 = y[x >= 0].mean() - y[x < 0].mean()
    lo, hi = np.percentile(dif, [5, 95])
    rl, rh = np.nanpercentile(rho, [5, 95])
    P()
    P(f"Per trade, rose minus fell: {f(d0, 3)} pp [{f(lo, 3)}; {f(hi, 3)}] (90 %, resample of entry days). Spearman over trades {f(spear(x, y))} [{f(rl)}; {f(rh)}].")
    P()


def tert_table(rows, key, title):
    LOOKS[0] += 1
    sel = sorted([r for r in rows if r[key] == r[key]], key=lambda r: r[key])
    n = len(sel)
    P(f"### {title} — thirds of the trades (n {n})")
    P()
    P("| third | range | trades | stops n · Σ % | small n · Σ % | wins n · Σ % | Σ % | per trade % | stop share % | win rate % |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    for k, lab in enumerate(("low", "middle", "high")):
        g = sel[k * n // 3:(k + 1) * n // 3]
        ln = []
        for c in ("stop", "small", "win"):
            v = [r["pct"] for r in g if r["cl"] == c]
            ln.append(f"{len(v)} · {f(sum(v))}")
        m = len(g)
        P(f"| {lab} | {f(g[0][key], 1)} … {f(g[-1][key], 1)} | {m} | {ln[0]} | {ln[1]} | {ln[2]} | {f(sum(r['pct'] for r in g))} | {f(sum(r['pct'] for r in g) / m, 3)} | {f(sum(r['cl'] == 'stop' for r in g) / m * 100, 1, False)} | {f(sum(r['cl'] == 'win' for r in g) / m * 100, 1, False)} |")
    P()


def boot_rho(x, y, block=1, seed=SEED):
    LOOKS[0] += 1
    x, y = np.asarray(x, float), np.asarray(y, float)
    n = len(x)
    rng = np.random.default_rng(seed)
    if block <= 1:
        idx = rng.integers(0, n, size=(B, n))
    else:
        nb = -(-n // block)
        st = rng.integers(0, n - block + 1, size=(B, nb))
        idx = (st[:, :, None] + np.arange(block)[None, None, :]).reshape(B, -1)[:, :n]
    rs = [spear(x[i], y[i]) for i in idx]
    lo, hi = np.nanpercentile(rs, [5, 95])
    return f"{f(spear(x, y))} [{f(lo)}; {f(hi)}]"


def main(npz):
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    rows = [r for r in T.load_cell(ROOT, "x_e25_cn") if r["fc"] and D0.isoformat() <= r["day"] <= D1.isoformat()]
    store0 = features(rows)
    z = np.load(npz)
    O, H, L, C = z["O"], z["H"], z["L"], z["C"]
    syms = [str(s) for s in z["syms"]]
    si = {s: i for i, s in enumerate(syms)}
    btc = si["BTCUSDT"]
    with np.errstate(invalid="ignore"):
        dret = (C / O - 1) * 100
    med_day = np.nanmedian(dret, axis=0)
    for r in rows:
        j = (dt.date.fromisoformat(r["day"]) - D0).days
        r["day_ret"] = float(dret[si[r["sym"]], j]) if r["sym"] in si else float("nan")
        r["med_day"] = float(med_day[j])
        r["rel_day"] = r["day_ret"] - r["med_day"]
        r["young"] = r["age"] < 90
    n = len(rows)
    pct = np.array([r["pct"] for r in rows])
    mo = np.array([r["mo"] for r in rows])
    stop = np.array([r["cl"] == "stop" for r in rows])
    win = np.array([r["cl"] == "win" for r in rows])
    mlab = sorted(set(mo))
    P("# TK-1001 critic — recomputation from the stored rows")
    P(f"Rows: {n} first-come trades of x_e25_cn, Σ {f(pct.sum())} % of the deposit, stops {int(stop.sum())}, wins {int(win.sum())}; the store starts at {EPOCH + dt.timedelta(int(store0))} (a coin's age is counted from its first day in the store, so it is cut at that date).")
    P(f"Per trade: mean {f(pct.mean(), 4)} %, sd {f(pct.std(ddof=1), 3)} %; stop rate {f(stop.mean() * 100, 1, False)} %, win rate {f(win.mean() * 100, 1, False)} %; mean stop {f(pct[stop].mean(), 3)}, mean small minus {f(pct[~stop & ~win].mean(), 3)}, mean win {f(pct[win].mean(), 3)}.")
    y25 = np.array([m < "2026" for m in mo])
    P(f"2025 (Aug–Dec): {int(y25.sum())} trades Σ {f(pct[y25].sum())} = {f(pct[y25].mean(), 4)} per trade, stops {int(stop[y25].sum())} ({f(stop[y25].mean() * 100, 1, False)} %), win rate {f(win[y25].mean() * 100, 1, False)} %; "
      f"2026 (to 10.12): {int((~y25).sum())} trades Σ {f(pct[~y25].sum())} = {f(pct[~y25].mean(), 4)} per trade, stops {int(stop[~y25].sum())} ({f(stop[~y25].mean() * 100, 1, False)} %), win rate {f(win[~y25].mean() * 100, 1, False)} %.")
    P()

    # ── 1. chance null
    P("## 1. Can the months be told from chance? Trade results shuffled over the trade sequence, the month trade counts kept (20 000 shuffles)")
    P()
    mi = np.array([mlab.index(m) for m in mo])
    cnt = np.bincount(mi, minlength=len(mlab))

    def mstat(v, s):
        ms = np.bincount(mi, weights=v, minlength=len(mlab))
        ss = np.bincount(mi, weights=s, minlength=len(mlab))
        g = v.mean()
        between = float((cnt * (ms / cnt - g) ** 2).sum())
        w3 = np.convolve(ms, np.ones(3), "valid")
        w2 = np.convolve(ms, np.ones(2), "valid")
        s3 = np.convolve(ss, np.ones(3), "valid")
        exp = cnt * s.mean()
        chi = float((((ss - exp) ** 2) / exp).sum())
        return dict(between=between, sd=float(ms.std(ddof=1)), min3=float(w3.min()), max2=float(w2.max()), minm=float(ms.min()), maxm=float(ms.max()), nonpos=int((ms <= 0.05).sum()),
                    maxstop3=float(s3.max()), chi=chi, first3=float(ms[:3].sum()), next2=float(ms[3:5].sum()), last=float(ms[-1]), stops_first3=float(ss[:3].sum()), stops_last=float(ss[-1]))

    obs = mstat(pct, stop.astype(float))
    rng = np.random.default_rng(SEED)
    NS = 20000
    sim = {k: [] for k in obs}
    for _ in range(NS):
        p = rng.permutation(n)
        o = mstat(pct[p], stop[p].astype(float))
        for k in obs:
            sim[k].append(o[k])
    sim = {k: np.array(v) for k, v in sim.items()}
    rowsn = [
        ("spread of the 17 month results (sd, pp)", "sd", "ge", "all months"),
        ("between-month sum of squares (trade-count weighted)", "between", "ge", "all months"),
        ("stops by month against a constant rate (χ²)", "chi", "ge", "all months"),
        ("worst 3 months in a row, Σ % (wherever they fall)", "min3", "le", "any window"),
        ("best 2 months in a row, Σ % (wherever they fall)", "max2", "ge", "any window"),
        ("worst single month, %", "minm", "le", "any month"),
        ("best single month, %", "maxm", "ge", "any month"),
        ("months at or below 0 (≤ +0,05 %)", "nonpos", "ge", "all months"),
        ("most stops in 3 months in a row", "maxstop3", "ge", "any window"),
        ("Aug–Oct 2025 exactly, Σ % (window named after the outcome)", "first3", "le", "post hoc"),
        ("stops in Aug–Oct 2025 exactly", "stops_first3", "ge", "post hoc"),
        ("Nov–Dec 2025 exactly, Σ % (named after the outcome)", "next2", "ge", "post hoc"),
        ("Dec 2026 (10 days, 13 trades), %", "last", "le", "post hoc"),
        ("stops in Dec 2026 (13 trades)", "stops_last", "ge", "post hoc"),
    ]
    P("| what | observed | shuffle median [5 %; 95 %] | share of shuffles at least as extreme | kind |")
    P("|---|---|---|---|---|")
    for lab, k, side, kind in rowsn:
        LOOKS[0] += 1
        s = sim[k]
        p_ = float((s >= obs[k] - 1e-9).mean()) if side == "ge" else float((s <= obs[k] + 1e-9).mean())
        lo, md, hi = np.percentile(s, [5, 50, 95])
        P(f"| {lab} | {f(obs[k], 2, False) if k not in ('min3', 'max2', 'minm', 'maxm', 'first3', 'next2', 'last') else f(obs[k])} | {f(md)} [{f(lo)}; {f(hi)}] | {f(p_, 3, False)} | {kind} |")
    P()
    # serial dependence
    def ac1(v):
        v = v - v.mean()
        return float((v[1:] * v[:-1]).sum() / (v ** 2).sum())
    o1, o2 = ac1(pct), ac1(stop.astype(float))
    s1, s2 = [], []
    for _ in range(5000):
        p = rng.permutation(n)
        s1.append(ac1(pct[p]))
        s2.append(ac1(stop[p].astype(float)))
    LOOKS[0] += 2
    P(f"Does one trade tell the next (order of entry)? Lag-1 autocorrelation of the trade %: {f(o1, 3)} (shuffle 90 % band [{f(np.percentile(s1, 5), 3)}; {f(np.percentile(s1, 95), 3)}]); of «it was a stop»: {f(o2, 3)} (band [{f(np.percentile(s2, 5), 3)}; {f(np.percentile(s2, 95), 3)}]).")
    # stops in a row / gaps between stops
    order = np.argsort([r["ent"] for r in rows], kind="stable")
    st_seq = stop[order]
    pos = np.flatnonzero(st_seq)
    gaps = np.diff(pos)
    LOOKS[0] += 1
    sg = []
    for _ in range(5000):
        pp = np.flatnonzero(rng.permutation(st_seq))
        sg.append((np.diff(pp) <= 3).sum())
    P(f"Stops close to one another: {int((gaps <= 3).sum())} of the {len(gaps)} gaps between consecutive stops are ≤ 3 trades (shuffle median {f(float(np.median(sg)), 0, False)}, 95th percentile {f(float(np.percentile(sg, 95)), 0, False)}).")
    P()
    # power of the 17-month correlation
    LOOKS[0] += 1
    rngp = np.random.default_rng(7)
    nullr = np.array([spear(rngp.normal(size=17), rngp.normal(size=17)) for _ in range(20000)])
    crit = float(np.percentile(nullr, 5))
    pw = []
    for true in (-0.3, -0.5, -0.7):
        hit = 0
        for _ in range(4000):
            a = rngp.normal(size=17)
            b = true * a + math.sqrt(1 - true * true) * rngp.normal(size=17)
            hit += spear(a, b) <= crit
        pw.append(f"true ρ {f(true, 1)} → seen in {hit / 40:.0f} of 100")
    P(f"What 17 months can see (one-sided 5 % bar for Spearman at n = 17: ρ ≤ {f(crit)}): " + "; ".join(pw) + ".")
    P()

    # ── 2. the coin's own clock
    P("## 2. The claim on the coin we trade, at the trade's own clock (the claim says: a short earns when the thing it sells is falling)")
    P()
    P("Minute bars of the traded coin; the move BEFORE the entry is known at the entry (no outcome inside); the move AFTER contains the trade — a description of the mechanism, by construction tied to the result.")
    P()
    split_table(rows, "pre24", "The coin over the 24 h BEFORE the entry (entry price ÷ close 24 h earlier)")
    split_table(rows, "pre4", "The coin over the 4 h BEFORE the entry")
    split_table(rows, "pre1", "The coin over the 1 h BEFORE the entry")
    split_table(rows, "med_day", "The market that day (median coin of the 539, UTC day) — the executor's day split, trade-weighted")
    split_table(rows, "post1", "The coin 1 h AFTER the entry (close 1 h later ÷ entry price) — contains the trade: BY CONSTRUCTION", " — «share of breakouts that continue»")
    split_table(rows, "post4", "The coin 4 h AFTER the entry — contains the trade: BY CONSTRUCTION")
    split_table(rows, "day_ret", "The coin's own UTC day (close ÷ open) — contains the trade: BY CONSTRUCTION")
    tert_table(rows, "pre24", "The coin over the 24 h before")
    tert_table(rows, "pre4", "The coin over the 4 h before")
    tert_table(rows, "pre1", "The coin over the 1 h before")
    tert_table(rows, "pos24", "Place of the entry inside the coin's 24 h range (0 = at the low, 100 = at the high)")
    tert_table(rows, "rng24", "The coin's 24 h range before the entry, % of the low")
    tert_table(rows, "age", "The coin's age in the store, days")

    P("### By class — the coin around the entry (mean / median)")
    P()
    P("| class | n | 24 h before % | 4 h before % | 1 h before % | place in 24 h range | 24 h range % | 1 h after % | 4 h after % | share lower 1 h after % | age < 90 d % | hold min median |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    def mm(g, k):
        v = np.array([r[k] for r in g if r[k] == r[k]])
        return f"{f(v.mean(), 1)} / {f(float(np.median(v)), 1)}"
    for c in ("stop", "small", "win"):
        g = [r for r in rows if r["cl"] == c]
        p1 = np.array([r["post1"] for r in g if r["post1"] == r["post1"]])
        P(f"| {c} | {len(g)} | {mm(g, 'pre24')} | {mm(g, 'pre4')} | {mm(g, 'pre1')} | {mm(g, 'pos24')} | {mm(g, 'rng24')} | {mm(g, 'post1')} | {mm(g, 'post4')} | {f((p1 < 0).mean() * 100, 0, False)} | {f(np.mean([r['young'] for r in g]) * 100, 0, False)} | {f(float(np.median([r['hold'] for r in g])), 1, False)} |")
    P()

    # ── 3. months
    P("## 3. Months — the traded coins' own numbers beside the result")
    P()
    P("| month | result % | trades | stops / small / wins | mean win % | mean stop % | coin fell 24 h before: share % | mean 24 h before % | 24 h range median % | place in range median | coins < 90 d old % | lower 1 h after: share % | mean 1 h after % | BTC − median coin pp |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    mrows = []
    for m in mlab:
        g = [r for r in rows if r["mo"] == m]
        a = dt.date.fromisoformat(m + "-01")
        nx = dt.date(a.year + (a.month == 12), a.month % 12 + 1, 1)
        b = min(nx - dt.timedelta(1), D1)
        ia, ib = (a - D0).days, (b - D0).days
        cntd = np.isfinite(O[:, ia:ib + 1]).sum(1)
        ok = np.isfinite(O[:, ia]) & np.isfinite(C[:, ib]) & (cntd >= math.ceil(0.9 * (ib - ia + 1)))
        ret = (C[ok, ib] / O[ok, ia] - 1) * 100
        btcm = (C[btc, ib] / O[btc, ia] - 1) * 100
        def nn(k):
            return np.array([r[k] for r in g if r[k] == r[k]])
        w = [r["pct"] for r in g if r["cl"] == "win"]
        s = [r["pct"] for r in g if r["cl"] == "stop"]
        d = dict(m=m, res=sum(r["pct"] for r in g), n=len(g), st=len(s), sm=sum(r["cl"] == "small" for r in g), w=len(w), mw=float(np.mean(w)) if w else float("nan"), ms=float(np.mean(s)) if s else float("nan"),
                 fell=float((nn("pre24") < 0).mean() * 100), pre=float(nn("pre24").mean()), rng=float(np.median(nn("rng24"))), pos=float(np.median(nn("pos24"))),
                 young=float(np.mean([r["young"] for r in g]) * 100), cont=float((nn("post1") < 0).mean() * 100), post=float(nn("post1").mean()), led=float(btcm - np.median(ret)),
                 med=float(np.median(ret)), btc=float(btcm), disp=float(ret.mean() - np.median(ret)))
        mrows.append(d)
        P(f"| {m} | {f(d['res'])} | {d['n']} | {d['st']} / {d['sm']} / {d['w']} | {f(d['mw'], 3)} | {f(d['ms'], 2)} | {f(d['fell'], 0, False)} | {f(d['pre'], 1)} | {f(d['rng'], 1, False)} | {f(d['pos'], 0, False)} | {f(d['young'], 0, False)} | {f(d['cont'], 0, False)} | {f(d['post'], 2)} | {f(d['led'], 1)} |")
    P()
    res = [d["res"] for d in mrows]
    P("Month result against each of these (Spearman, 90 % interval, resample of months; 17 points; each a look):")
    for lab, k in (("share of trades in a coin that fell over the 24 h before", "fell"), ("mean 24 h move before", "pre"), ("24 h range of the traded coins", "rng"), ("place in the range", "pos"), ("share of coins < 90 d old", "young"),
                   ("BTC minus median coin (BTC-led month)", "led"), ("mean minus median coin (a few coins flying)", "disp"), ("share lower 1 h after — BY CONSTRUCTION", "cont"), ("mean win size — BY CONSTRUCTION", "mw"),
                   ("trades n", "n")):
        P(f"- {lab}: {boot_rho([d[k] for d in mrows], res)}")
    P()
    # lagged market, day level
    days = [(D0 + dt.timedelta(i)).isoformat() for i in range((D1 - D0).days + 1)]
    dres = np.zeros(len(days))
    for r in rows:
        dres[days.index(r["day"])] += r["pct"]
    with np.errstate(invalid="ignore"):
        bday = (C[btc] / O[btc] - 1) * 100
    P(f"Day result against the market of the day BEFORE (497 → 496 days, blocks of 7): median coin {boot_rho(med_day[:-1], dres[1:], 7)}; BTC {boot_rho(bday[:-1], dres[1:], 7)}; against the 7 days before (median coin, sum): {boot_rho(np.convolve(med_day, np.ones(7), 'valid')[:-1], dres[7:], 7)}.")
    P()

    # ── 4. periods
    P("## 4. The named stretches side by side (split named after the outcome — a description)")
    P()
    P("| stretch | trades | Σ % | per trade % | stops n · Σ | small n · Σ | wins n · Σ | stop share % | win rate % | mean win % | coin fell 24 h before % | mean 24 h before % | 24 h range median % | coins < 90 d % | lower 1 h after % | mean 1 h after % | 4 h after % |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    per = (("Aug–Oct 2025", "2025-08", "2025-10"), ("Nov–Dec 2025", "2025-11", "2025-12"), ("Jan–Nov 2026", "2026-01", "2026-11"), ("Dec 2026 (10 d)", "2026-12", "2026-12"), ("all", "2025-08", "2026-12"))
    for lab, a, b in per:
        g = [r for r in rows if a <= r["mo"] <= b]
        def nn(k):
            return np.array([r[k] for r in g if r[k] == r[k]])
        ln = []
        for c in ("stop", "small", "win"):
            v = [r["pct"] for r in g if r["cl"] == c]
            ln.append(f"{len(v)} · {f(sum(v))}")
        m_ = len(g)
        w = [r["pct"] for r in g if r["cl"] == "win"]
        P(f"| {lab} | {m_} | {f(sum(r['pct'] for r in g))} | {f(sum(r['pct'] for r in g) / m_, 3)} | {ln[0]} | {ln[1]} | {ln[2]} | {f(sum(r['cl'] == 'stop' for r in g) / m_ * 100, 1, False)} | {f(len(w) / m_ * 100, 1, False)} | {f(float(np.mean(w)), 3)} | "
          f"{f((nn('pre24') < 0).mean() * 100, 0, False)} | {f(nn('pre24').mean(), 1)} | {f(float(np.median(nn('rng24'))), 1, False)} | {f(np.mean([r['young'] for r in g]) * 100, 0, False)} | {f((nn('post1') < 0).mean() * 100, 0, False)} | {f(nn('post1').mean(), 2)} | {f(nn('post4').mean(), 2)} |")
    P()
    P(f"Looks in this recomputation: {LOOKS[0]} (tables and correlations printed above; no correction — every «yes» here is one of them).")
    P("=====CSV=====")
    P("day,sym,class,pct,hold_min,pre1,pre4,pre24,post1,post4,pos24,rng24,age_days,coin_day_ret,median_coin_day")
    for r in rows:
        P(",".join([r["day"], r["sym"], r["cl"]] + [f"{r[k]:.4f}" if r[k] == r[k] else "" for k in ("pct", "hold", "pre1", "pre4", "pre24", "post1", "post4", "pos24", "rng24")] + [str(r["age"]), f"{r['day_ret']:.3f}" if r["day_ret"] == r["day_ret"] else "", f"{r['med_day']:.3f}"]))


if __name__ == "__main__":
    main(sys.argv[1])
