#!/usr/bin/env python3
"""TK-864 (descriptive): base trades of «База 2,5 % · плечо 5» vs BTC / ETH — features, correlations, regimes, concentration.

Inputs (srv): page index `/data/pages/ml/data/trades-b25/index.json` (pnl = engine $ at the 500 $ position; money lev 5 = pnl * 5,
% of the 500 $ margin = $ / 500), BTCUSDT / ETHUSDT 1m klines `/data/tk864/kl` (Binance data.binance.vision + REST for the last days),
tick store through `tape.py` (sub-minute prices; klines only where no ticks).
No rule is run. Look-ahead rule: `pre_*`, `dd*` features use only minutes closed BEFORE the entry minute; `tr_*`, `st_*`, day/month returns are descriptive.
Every reported cell increments the trial counter `T`.
"""
from __future__ import annotations

import datetime as dt
import glob
import json
import os
import sys
import zipfile

import numpy as np
import pandas as pd
from scipy import stats

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tape as TP  # noqa: E402

IDX = os.environ.get("TK864_IDX", "/data/pages/ml/data/trades-b25/index.json")
KL = os.environ.get("TK864_KL", "/data/tk864/kl")
OUT = os.environ.get("TK864_OUT", "/data/tk864/out")
MIN, DAY, H4 = 60_000, 86_400_000, 4 * 3_600_000
MARGIN = 500.0
B = 2000
RNG = np.random.default_rng(864)
TRIALS: list[str] = []


def T(label: str) -> None:
    TRIALS.append(label)


def utc(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%m-%d %H:%M:%S")


# ---------------------------------------------------------------- klines
def load_klines(sym: str) -> pd.DataFrame:
    parts = []
    for f in sorted(glob.glob(f"{KL}/{sym}-1m-*.zip")) + sorted(glob.glob(f"{KL}/{sym}-rest.csv")):
        if f.endswith(".zip"):
            with zipfile.ZipFile(f) as z:
                fh = z.open(z.namelist()[0])
                df = pd.read_csv(fh, header=0 if True else None)
        else:
            df = pd.read_csv(f)
        if str(df.columns[0]) != "open_time":
            raise SystemExit(f"unexpected header in {f}: {list(df.columns)[:3]}")
        parts.append(df[["open_time", "open", "high", "low", "close", "volume"]])
    k = pd.concat(parts).drop_duplicates("open_time").sort_values("open_time").reset_index(drop=True)
    return k


def grid(k: pd.DataFrame):
    t0 = int(k.open_time.iloc[0])
    n = int((k.open_time.iloc[-1] - t0) // MIN) + 1
    idx = ((k.open_time.to_numpy() - t0) // MIN).astype(int)
    o, h, l, c, v = (np.full(n, np.nan) for _ in range(5))
    o[idx], h[idx], l[idx], c[idx], v[idx] = k.open, k.high, k.low, k.close, k.volume
    gaps = int(np.isnan(c).sum())
    # forward fill gaps (flat bars), report count
    cc = pd.Series(c).ffill().to_numpy()
    c = cc
    o = np.where(np.isnan(o), c, o)
    h = np.where(np.isnan(h), c, h)
    l = np.where(np.isnan(l), c, l)
    return t0, o, h, l, c, v, gaps


class Mkt:
    """One symbol: 1m grid + tick lookups."""

    def __init__(self, sym: str):
        self.sym = sym
        k = load_klines(sym)
        self.t0, self.o, self.h, self.l, self.c, self.v, self.gaps = grid(k)
        self.n = len(self.c)
        self.tape = TP.Tape(sym, keep=4)
        s = pd.Series(self.h)
        self.rh24 = s.rolling(1440, min_periods=1440).max().to_numpy()
        self.rh7 = s.rolling(10080, min_periods=10080).max().to_numpy()
        s = pd.Series(self.l)
        self.rl24 = s.rolling(1440, min_periods=1440).min().to_numpy()
        self.rl7 = s.rolling(10080, min_periods=10080).min().to_numpy()
        self.tick_days: dict[int, tuple | None] = {}

    # minute index of a ms timestamp
    def mi(self, t: int) -> int:
        return int((t - self.t0) // MIN)

    def pk(self, t: float) -> float:
        """kline price at ms t: open→close linear inside the minute."""
        i = int((t - self.t0) // MIN)
        i = min(max(i, 0), self.n - 1)
        fr = (t - (self.t0 + i * MIN)) / MIN
        return self.o[i] + min(max(fr, 0.0), 1.0) * (self.c[i] - self.o[i])

    def day(self, d: int):
        v = self.tape.day(d)
        if v is None or len(v[0]) == 0:
            return None
        return v[0], v[1]

    def px(self, t: int):
        """(price, src) at ms t: last tick ≤ t (tick store), else kline."""
        d = t // DAY
        v = self.day(d)
        if v is not None:
            i = int(np.searchsorted(v[0], t, "right")) - 1
            if i >= 0:
                return v[1][i] / 1e8, "tick"
            vp = self.day(d - 1)
            if vp is not None:
                return vp[1][-1] / 1e8, "tick"
        return self.pk(t), "kline"

    def path(self, a: int, b: int):
        """(p_a, p_b, hi, lo, src) over [a, b]; ticks if every day of the span has them, else kline (hi/lo from the inner minutes + ends)."""
        pa, sa = self.px(a)
        pb, sb = self.px(b)
        hi, lo = max(pa, pb), min(pa, pb)
        ok = sa == "tick" and sb == "tick"
        if ok:
            for d in range(a // DAY, b // DAY + 1):
                v = self.day(d)
                if v is None:
                    ok = False
                    break
                m = (v[0] >= a) & (v[0] <= b)
                if m.any():
                    hi, lo = max(hi, v[1][m].max() / 1e8), min(lo, v[1][m].min() / 1e8)
        if ok:
            return pa, pb, hi, lo, "tick"
        pa, pb = self.pk(a), self.pk(b)
        i0, i1 = self.mi(a), self.mi(b)
        hi, lo = max(pa, pb), min(pa, pb)
        if i1 - i0 >= 2:
            hi, lo = max(hi, self.h[i0 + 1:i1].max()), min(lo, self.l[i0 + 1:i1].min())
        return pa, pb, hi, lo, "kline"


# ---------------------------------------------------------------- stats helpers
def corr(x, y):
    x, y = np.asarray(x, float), np.asarray(y, float)
    m = np.isfinite(x) & np.isfinite(y)
    x, y = x[m], y[m]
    if len(x) < 4 or np.std(x) == 0 or np.std(y) == 0:
        return dict(n=int(len(x)), pearson=np.nan, p_p=np.nan, spearman=np.nan, p_s=np.nan, beta=np.nan)
    r, p = stats.pearsonr(x, y)
    rs, ps = stats.spearmanr(x, y)
    lr = stats.linregress(x, y)
    return dict(n=int(len(x)), pearson=float(r), p_p=float(p), spearman=float(rs), p_s=float(ps), beta=float(lr.slope))


def cluster_boot_corr(x, y, day_id):
    """Bootstrap by days (resample day clusters): CI of Pearson and Spearman."""
    x, y, day_id = np.asarray(x, float), np.asarray(y, float), np.asarray(day_id)
    m = np.isfinite(x) & np.isfinite(y)
    x, y, day_id = x[m], y[m], day_id[m]
    days = np.unique(day_id)
    groups = [np.flatnonzero(day_id == d) for d in days]
    rp, rs, bt = [], [], []
    for _ in range(B // 4):
        pick = RNG.integers(0, len(days), len(days))
        ii = np.concatenate([groups[j] for j in pick])
        xx, yy = x[ii], y[ii]
        if np.std(xx) == 0 or np.std(yy) == 0:
            continue
        rp.append(np.corrcoef(xx, yy)[0, 1])
        rs.append(stats.spearmanr(xx, yy)[0])
        bt.append(np.polyfit(xx, yy, 1)[0])
    q = lambda a: (float(np.percentile(a, 2.5)), float(np.percentile(a, 97.5)))  # noqa: E731
    return q(rp), q(rs), q(bt)


def fisher_ci(r, n):
    if n < 4 or not np.isfinite(r) or abs(r) >= 1:
        return (np.nan, np.nan)
    z, se = np.arctanh(r), 1 / np.sqrt(n - 3)
    return (float(np.tanh(z - 1.96 * se)), float(np.tanh(z + 1.96 * se)))


def sstats(d: pd.DataFrame) -> dict:
    """n, Σ$, mean, wins (pnl>0) n·avg, non-stop losses n·avg, stops n·Σ, Σ without the best trade."""
    n = len(d)
    if n == 0:
        return dict(n=0, sum=0.0, mean=np.nan, win_n=0, win_avg=np.nan, loss_n=0, loss_avg=np.nan, stop_n=0, stop_sum=0.0, sum_wo_best=0.0)
    w = d[d.usd > 0]
    ls = d[(d.usd <= 0) & (d.kind != "stop")]
    st = d[d.kind == "stop"]
    return dict(n=n, sum=float(d.usd.sum()), mean=float(d.usd.mean()), win_n=len(w), win_avg=float(w.usd.mean()) if len(w) else np.nan,
                loss_n=len(ls), loss_avg=float(ls.usd.mean()) if len(ls) else np.nan, stop_n=len(st), stop_sum=float(st.usd.sum()),
                sum_wo_best=float(d.usd.sum() - d.usd.max()))


def month_signs(d: pd.DataFrame, months) -> str:
    s = d.groupby("month").usd.sum()
    p = int((s > 0).sum())
    q = int((s < 0).sum())
    return f"+{p}/-{q}/0:{len(months) - p - q}"


def boot_diff(df: pd.DataFrame, mask: np.ndarray):
    """Δ mean $/trade (in − out), CI by resampling days."""
    days, inv = np.unique(df.day.to_numpy(), return_inverse=True)
    nd = len(days)
    n_in = np.bincount(inv, weights=mask.astype(float), minlength=nd)
    s_in = np.bincount(inv, weights=np.where(mask, df.usd.to_numpy(), 0.0), minlength=nd)
    n_all = np.bincount(inv, minlength=nd).astype(float)
    s_all = np.bincount(inv, weights=df.usd.to_numpy(), minlength=nd)
    W = RNG.multinomial(nd, np.ones(nd) / nd, size=B).astype(float)
    ni, si = W @ n_in, W @ s_in
    no, so = W @ (n_all - n_in), W @ (s_all - s_in)
    ok = (ni > 0) & (no > 0)
    d = si[ok] / ni[ok] - so[ok] / no[ok]
    return float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5)), float(ok.mean())


def regime_row(df: pd.DataFrame, label: str, mask, months) -> dict:
    mask = np.asarray(mask, bool)
    T(label)
    a, b = sstats(df[mask]), sstats(df[~mask])
    lo, hi, okf = boot_diff(df, mask) if 0 < mask.sum() < len(df) else (np.nan, np.nan, 0.0)
    r = dict(regime=label, **a, rest_n=b["n"], rest_mean=b["mean"], rest_sum=b["sum"], d_mean=(a["mean"] - b["mean"]) if a["n"] and b["n"] else np.nan,
             d_lo=lo, d_hi=hi, months=month_signs(df[mask], months), days=int(df[mask].day.nunique()))
    return r


# ---------------------------------------------------------------- main
def main():
    os.makedirs(OUT, exist_ok=True)
    idx = json.load(open(IDX))
    lev = int(idx["lev"])
    cols = idx["cols"]
    tr = pd.DataFrame(idx["trades"], columns=cols)
    tr["usd"] = tr.pnl * lev
    tr["pct"] = tr.usd / MARGIN * 100
    tr["dur_s"] = (tr.exit_ms - tr.entry_ms) / 1000
    tr["coin_ret"] = (tr.exit_px / tr.entry_px - 1) * 100
    print(f"trades {len(tr)}  Σ$ {tr.usd.sum():.2f}  lev {lev}  {utc(tr.entry_ms.min())} .. {utc(tr.exit_ms.max())}")

    M = {"BTC": Mkt("BTCUSDT"), "ETH": Mkt("ETHUSDT")}
    for a, m in M.items():
        print(a, "minutes", m.n, "gaps ffilled", m.gaps, "from", utc(m.t0), "to", utc(m.t0 + (m.n - 1) * MIN), "max 1m |ret| %", round(float(np.nanmax(np.abs(np.diff(m.c) / m.c[:-1])) * 100), 2))

    # ---- per trade features
    rows = []
    for _, x in tr.iterrows():
        ea, xa = int(x.entry_ms), int(x.exit_ms)
        f = {}
        for a, m in M.items():
            j = m.mi(ea) - 1                      # last minute CLOSED before the entry minute (look-ahead-safe)
            cj = m.c[j]
            f[f"{a}_pre60"] = (cj / m.c[j - 60] - 1) * 100
            f[f"{a}_pre240"] = (cj / m.c[j - 240] - 1) * 100
            f[f"{a}_pre15"] = (cj / m.c[j - 15] - 1) * 100
            f[f"{a}_dd24"] = (cj / m.rh24[j] - 1) * 100
            f[f"{a}_dd7"] = (cj / m.rh7[j] - 1) * 100
            f[f"{a}_up24"] = (cj / m.rl24[j] - 1) * 100
            pa, pb, hi, lo, src = m.path(ea, xa)
            f[f"{a}_tr"] = (pb / pa - 1) * 100      # descriptive: entry → exit
            f[f"{a}_tr_up"] = (hi / pa - 1) * 100   # peak up-move during the trade (adverse for a short)
            f[f"{a}_tr_dn"] = (lo / pa - 1) * 100
            f[f"{a}_src"] = src
            i0, i1 = m.mi(ea), m.mi(xa)
            f[f"{a}_trk"] = (m.c[i1] / m.o[i0] - 1) * 100   # kline version: open of entry minute → close of exit minute
            # the minutes of the exit (stops: «same minutes»)
            f[f"{a}_x1"] = (m.c[i1] / m.o[i1] - 1) * 100            # the exit minute bar
            f[f"{a}_x5"] = (m.c[i1] / m.c[i1 - 5] - 1) * 100        # last 5 closed minutes + exit minute
            f[f"{a}_x15"] = (m.c[i1] / m.c[i1 - 15] - 1) * 100
            p60, _ = m.px(xa - 60_000)
            p300, _ = m.px(xa - 300_000)
            pe, _ = m.px(xa)
            f[f"{a}_xs60"] = (pe / p60 - 1) * 100                   # exact: last 60 s before the exit
            f[f"{a}_xs300"] = (pe / p300 - 1) * 100
        rows.append(f)
    F = pd.DataFrame(rows)
    tr = pd.concat([tr.reset_index(drop=True), F], axis=1)
    tr["day"] = (tr.entry_ms // DAY).astype(int)
    tr["day4"] = ((tr.entry_ms + H4) // DAY).astype(int)
    tr["xday"] = (tr.exit_ms // DAY).astype(int)
    tr["month"] = pd.to_datetime(tr.entry_ms, unit="ms", utc=True).dt.strftime("%Y-%m")
    months = sorted(tr.month.unique())
    print("cross-day trades (entry day != exit day):", int((tr.day != tr.xday).sum()), " src tick/kline BTC:", tr.BTC_src.value_counts().to_dict(), " ETH:", tr.ETH_src.value_counts().to_dict())

    # concurrency at entry and per day
    ents, exs = np.sort(tr.entry_ms.to_numpy()), np.sort(tr.exit_ms.to_numpy())
    tr["conc"] = [int(np.searchsorted(ents, t, "right") - np.searchsorted(exs, t, "right")) for t in tr.entry_ms]
    tr["conc_day_max"] = tr.groupby("day").conc.transform("max")

    # sanity: tick vs kline price at the entry (relative diff, only where both exist)
    d1 = []
    for _, x in tr.iterrows():
        for a, m in M.items():
            if x[f"{a}_src"] == "tick":
                d1.append(abs(m.px(int(x.entry_ms))[0] / m.pk(int(x.entry_ms)) - 1) * 100)
    print("tick vs kline price at entry, |diff| pct — median %.4f  p99 %.4f  max %.4f  (n %d)" % (np.median(d1), np.percentile(d1, 99), max(d1), len(d1)))

    # ---- day / month tables (BTC, ETH)
    def agg(m: Mkt, key_ms, name):
        ot = m.t0 + np.arange(m.n) * MIN
        key = key_ms(ot)
        df = pd.DataFrame(dict(k=key, o=m.o, h=m.h, l=m.l, c=m.c))
        out = []
        for k, g in df.groupby("k", sort=True):
            h, l = g.h.to_numpy(), g.l.to_numpy()
            rmax, rmin = np.maximum.accumulate(h), np.minimum.accumulate(l)
            out.append(dict(k=k, ret=(g.c.iloc[-1] / g.o.iloc[0] - 1) * 100, dd=float((l / rmax - 1).min() * 100), ru=float((h / rmin - 1).max() * 100),
                            nmin=len(g)))
        return pd.DataFrame(out).add_prefix(name + "_").rename(columns={name + "_k": "k"})

    lo_d, hi_d = int(tr.day.min()), int(tr.day.max())
    dayk = lambda ot: ot // DAY  # noqa: E731
    day4k = lambda ot: (ot + H4) // DAY  # noqa: E731
    monk = lambda ot: pd.to_datetime(ot, unit="ms", utc=True).strftime("%Y-%m")  # noqa: E731
    Dd = agg(M["BTC"], dayk, "BTC").merge(agg(M["ETH"], dayk, "ETH"), on="k")
    D4 = agg(M["BTC"], day4k, "BTC").merge(agg(M["ETH"], day4k, "ETH"), on="k")
    Dm = agg(M["BTC"], monk, "BTC").merge(agg(M["ETH"], monk, "ETH"), on="k")
    Dd = Dd[(Dd.k >= lo_d) & (Dd.k <= hi_d)].reset_index(drop=True)
    D4 = D4[(D4.k >= int(tr.day4.min())) & (D4.k <= int(tr.day4.max()))].reset_index(drop=True)
    # drop the last incomplete day/month (minutes < full) from correlations, keep in tables
    full = lambda D, nm: D[nm] >= 1440  # noqa: E731
    pday = tr.groupby("day").agg(usd=("usd", "sum"), n=("usd", "size"), stops=("kind", lambda s: int((s == "stop").sum())), conc=("conc", "max")).reset_index().rename(columns={"day": "k"})
    pday4 = tr.groupby("day4").agg(usd=("usd", "sum"), n=("usd", "size")).reset_index().rename(columns={"day4": "k"})
    pmon = tr.groupby("month").agg(usd=("usd", "sum"), n=("usd", "size"), stops=("kind", lambda s: int((s == "stop").sum()))).reset_index().rename(columns={"month": "k"})
    DD = Dd.merge(pday, on="k", how="left").fillna({"usd": 0.0, "n": 0, "stops": 0, "conc": 0})
    DD["date"] = [(dt.date(1970, 1, 1) + dt.timedelta(days=int(k))).isoformat() for k in DD.k]
    D4m = D4.merge(pday4, on="k", how="left").fillna({"usd": 0.0, "n": 0})
    MM = Dm.merge(pmon, on="k", how="left").fillna({"usd": 0.0, "n": 0, "stops": 0})
    MM = MM[MM.k.isin(months) | (MM.n > 0)]

    res = {}
    # ---- 2. correlations
    def block(name, x, y, day_id=None):
        r = corr(x, y)
        T(f"corr {name}")
        if day_id is not None and r["n"] > 10:
            (pl, ph), (sl, sh), (bl, bh) = cluster_boot_corr(x, y, day_id)
            r.update(p_ci=(pl, ph), s_ci=(sl, sh), beta_ci=(bl, bh))
        else:
            r.update(p_ci=fisher_ci(r["pearson"], r["n"]), s_ci=(np.nan, np.nan), beta_ci=(np.nan, np.nan))
        res[name] = r
        return r

    for a in ("BTC", "ETH"):
        for lbl, msk in (("all", np.ones(len(tr), bool)), ("dur>=60s", tr.dur_s >= 60), ("dur>=300s", tr.dur_s >= 300), ("dur>=1800s", tr.dur_s >= 1800)):
            msk = np.asarray(msk)
            block(f"trade {a}_tr ($) {lbl}", tr[f"{a}_tr"][msk], tr.usd[msk], tr.day[msk])
            block(f"trade {a}_tr (pct margin) {lbl}", tr[f"{a}_tr"][msk], tr.pct[msk], tr.day[msk])
        block(f"trade {a}_trk kline-version ($) all", tr[f"{a}_trk"], tr.usd, tr.day)
        block(f"trade coin_ret~{a}_tr all", tr[f"{a}_tr"], tr.coin_ret, tr.day)
        block(f"trade {a}_tr_up ($) all", tr[f"{a}_tr_up"], tr.usd, tr.day)
        for fe in ("pre60", "pre240", "dd24", "dd7"):
            block(f"trade {a}_{fe} ($) all [signal-time feature]", tr[f"{a}_{fe}"], tr.usd, tr.day)
    # days (UTC, entry day): trading days only and all calendar days
    for a in ("BTC", "ETH"):
        d_tr = DD[DD.n > 0]
        block(f"day UTC {a}_ret ($) trading days", d_tr[f"{a}_ret"], d_tr.usd)
        block(f"day UTC {a}_ret ($) all calendar days", DD[f"{a}_ret"], DD.usd)
        block(f"day UTC {a}_dd ($) trading days", d_tr[f"{a}_dd"], d_tr.usd)
        block(f"day UTC {a}_ru ($) trading days", d_tr[f"{a}_ru"], d_tr.usd)
        block(f"day UTC |{a}_ret| ($) trading days", d_tr[f"{a}_ret"].abs(), d_tr.usd)
        d4 = D4m[D4m.n > 0]
        block(f"day GMT+4 {a}_ret ($) trading days", d4[f"{a}_ret"], d4.usd)
        block(f"day GMT+4 {a}_ret ($) all calendar days", D4m[f"{a}_ret"], D4m.usd)
        mm = MM[MM.nmin_ok] if "nmin_ok" in MM else MM
        block(f"month {a}_ret ($) all months", MM[f"{a}_ret"], MM.usd)
        block(f"month {a}_dd ($) all months", MM[f"{a}_dd"], MM.usd)
        block(f"month {a}_ru ($) all months", MM[f"{a}_ru"], MM.usd)
    # the day-level on days with ≥ 3 trades (a day with 1 trade is noise)
    for a in ("BTC", "ETH"):
        d3 = DD[DD.n >= 3]
        block(f"day UTC {a}_ret ($) days n>=3", d3[f"{a}_ret"], d3.usd)
    # BTC vs ETH themselves
    block("day BTC_ret vs ETH_ret (market)", DD.BTC_ret, DD.ETH_ret)

    # ---- 1/3. stops and the BTC/ETH moves in the same minutes
    st = tr[tr.kind == "stop"]
    ot = {a: m for a, m in M.items()}
    stop_tab = {}
    for a, m in M.items():
        r1 = np.diff(m.c) / m.c[:-1] * 100
        r5 = (m.c[5:] / m.c[:-5] - 1) * 100
        r15 = (m.c[15:] / m.c[:-15] - 1) * 100
        base = {"x1": r1, "x5": r5, "x15": r15}
        for k, arr in base.items():
            T(f"stops {a}_{k}")
            vs = st[f"{a}_{k}"].to_numpy()
            others = tr[tr.kind != "stop"][f"{a}_{k}"].to_numpy()
            pct = np.array([(arr < v).mean() * 100 for v in vs])
            mw = stats.mannwhitneyu(vs, others, alternative="greater")
            stop_tab[f"{a}_{k}"] = dict(n=len(vs), stop_mean=float(vs.mean()), stop_pos=int((vs > 0).sum()), other_mean=float(others.mean()), other_pos=int((others > 0).sum()),
                                        other_n=len(others), base_mean=float(arr.mean()), base_sd=float(arr.std()), pct_mean=float(pct.mean()),
                                        pct_gt90=int((pct > 90).sum()), pct_gt75=int((pct > 75).sum()), mw_p=float(mw.pvalue))
        for k in ("xs60", "xs300"):
            T(f"stops {a}_{k}")
    # also «a stop with BTC up-spike»: BTC x5 ≥ +0.3 % at the stop vs the same for non-stops
    stop_tab_df = pd.DataFrame(stop_tab).T

    # ---- 3. regimes
    R = []
    all_ = np.ones(len(tr), bool)
    R.append(regime_row(tr, "ALL trades", all_, months))
    dret = lambda a: tr.day.map(DD.set_index("k")[f"{a}_ret"]).to_numpy()  # noqa: E731
    ddd = lambda a: tr.day.map(DD.set_index("k")[f"{a}_dd"]).to_numpy()  # noqa: E731
    dru = lambda a: tr.day.map(DD.set_index("k")[f"{a}_ru"]).to_numpy()  # noqa: E731
    for a in ("BTC", "ETH"):
        dr, dd_, du = dret(a), ddd(a), dru(a)
        for thr in (-3, -5):
            R.append(regime_row(tr, f"{a} drawdown day: day ret <= {thr} % (entry day UTC)", dr <= thr, months))
        for thr in (3, 5):
            R.append(regime_row(tr, f"{a} pump day: day ret >= +{thr} % (entry day UTC)", dr >= thr, months))
        for thr in (3, 5):
            R.append(regime_row(tr, f"{a} intraday max drawdown (H→L) >= {thr} % on the entry day", dd_ <= -thr, months))
        for thr in (3, 5):
            R.append(regime_row(tr, f"{a} intraday max run-up (L→H) >= {thr} % on the entry day", du >= thr, months))
        for thr in (5, 10):
            R.append(regime_row(tr, f"{a} state at entry: 24h drawdown from high >= {thr} % [signal-time]", tr[f"{a}_dd24"] <= -thr, months))
        for thr in (5, 10):
            R.append(regime_row(tr, f"{a} state at entry: 7d drawdown from high >= {thr} % [signal-time]", tr[f"{a}_dd7"] <= -thr, months))
        R.append(regime_row(tr, f"{a} state at entry: 24h drawdown < 1 % (near the 24h high) [signal-time]", tr[f"{a}_dd24"] > -1, months))
        for thr in (1, 2):
            R.append(regime_row(tr, f"{a} pre-entry 60 min return >= +{thr} % [signal-time]", tr[f"{a}_pre60"] >= thr, months))
            R.append(regime_row(tr, f"{a} pre-entry 60 min return <= -{thr} % [signal-time]", tr[f"{a}_pre60"] <= -thr, months))
        for thr in (2, 4):
            R.append(regime_row(tr, f"{a} pre-entry 240 min return >= +{thr} % [signal-time]", tr[f"{a}_pre240"] >= thr, months))
            R.append(regime_row(tr, f"{a} pre-entry 240 min return <= -{thr} % [signal-time]", tr[f"{a}_pre240"] <= -thr, months))
        # BTC/ETH against the short DURING the trade (descriptive)
        for thr in (0.1, 0.3, 0.5):
            R.append(regime_row(tr, f"{a} UP during the trade: entry→exit >= +{thr} % [during-trade, descriptive]", tr[f"{a}_tr"] >= thr, months))
        for thr in (0.1, 0.3, 0.5):
            R.append(regime_row(tr, f"{a} DOWN during the trade: entry→exit <= -{thr} % [during-trade, descriptive]", tr[f"{a}_tr"] <= -thr, months))
        for thr in (0.3, 0.5, 1.0):
            R.append(regime_row(tr, f"{a} peak up-move during the trade >= +{thr} % [during-trade, descriptive]", tr[f"{a}_tr_up"] >= thr, months))
    qs = np.nanpercentile(tr.BTC_tr, [20, 40, 60, 80])
    edges = [-np.inf, *qs, np.inf]
    for i in range(5):
        R.append(regime_row(tr, f"BTC trade return quintile {i + 1} ({edges[i]:.3f} .. {edges[i + 1]:.3f} %) [descriptive]", (tr.BTC_tr > edges[i]) & (tr.BTC_tr <= edges[i + 1]), months))
    RG = pd.DataFrame(R)

    # ---- 4. concentration
    cs = []
    for N in (2, 3, 4, 5):
        dN = DD[DD.conc >= N]
        T(f"conc days >= {N}")
        sN = tr[tr.conc_day_max >= N]
        for lbl, sel in (("all", np.ones(len(dN), bool)), ("BTC day up (>0)", (dN.BTC_ret > 0).to_numpy()), ("BTC day up >= +1 %", (dN.BTC_ret >= 1).to_numpy()), ("BTC day down (<=0)", (dN.BTC_ret <= 0).to_numpy())):
            T(f"conc days >= {N} {lbl}")
            dsel = dN[sel]
            ss = tr[tr.day.isin(dsel.k)]
            r = sstats(ss)
            cs.append(dict(N=N, cut=lbl, days=len(dsel), **r, btc_day_mean=float(dsel.BTC_ret.mean()) if len(dsel) else np.nan))
    CS = pd.DataFrame(cs)
    # cluster: trades open at the moment of the day's max concurrency
    cl = []
    for d, g in tr.groupby("day"):
        if g.conc.max() < 3:
            continue
        t_peak = int(g.loc[g.conc.idxmax(), "entry_ms"])
        open_ = g[(g.entry_ms <= t_peak) & (g.exit_ms > t_peak)]
        a, b = int(open_.entry_ms.min()), int(open_.exit_ms.max())
        row = dict(date=(dt.date(1970, 1, 1) + dt.timedelta(days=int(d))).isoformat(), peak=int(g.conc.max()), n_cluster=len(open_), usd=float(open_.usd.sum()),
                   stops=int((open_.kind == "stop").sum()), from_=utc(a), to=utc(b), span_min=round((b - a) / 60000, 1))
        for k, m in M.items():
            pa, pb, hi, lo, _ = m.path(a, b)
            row[f"{k}_ret"], row[f"{k}_up"] = (pb / pa - 1) * 100, (hi / pa - 1) * 100
        cl.append(row)
    CL = pd.DataFrame(cl)
    # worst / best days
    DDt = DD[DD.n > 0].copy()
    WD = DDt.sort_values("usd").head(10)
    BD = DDt.sort_values("usd", ascending=False).head(10)
    T("worst10 days"); T("best10 days")
    # worst trades
    WT = tr.sort_values("usd").head(10)[["i", "sym", "kind", "usd", "pct", "dur_s", "conc", "BTC_pre60", "BTC_dd24", "BTC_tr", "BTC_tr_up", "BTC_x1", "BTC_x5", "ETH_tr", "ETH_x5"]]

    # ---- write
    tr.drop(columns=[c for c in ("f",) if c in tr]).to_csv(f"{OUT}/trades_features.csv", index=False)
    DD.to_csv(f"{OUT}/days.csv", index=False)
    D4m.to_csv(f"{OUT}/days_gmt4.csv", index=False)
    MM.to_csv(f"{OUT}/months.csv", index=False)
    RG.to_csv(f"{OUT}/regimes.csv", index=False)
    CS.to_csv(f"{OUT}/conc_days.csv", index=False)
    CL.to_csv(f"{OUT}/conc_clusters.csv", index=False)
    WD.to_csv(f"{OUT}/worst_days.csv", index=False)
    BD.to_csv(f"{OUT}/best_days.csv", index=False)
    stop_tab_df.to_csv(f"{OUT}/stops_vs_btc_eth.csv")
    st[["i", "sym", "usd", "pct", "dur_s", "conc", "BTC_x1", "BTC_x5", "BTC_x15", "BTC_xs60", "BTC_xs300", "ETH_x1", "ETH_x5", "ETH_xs60", "BTC_tr", "BTC_tr_up", "ETH_tr"]].assign(t=[utc(x) for x in st.exit_ms]).to_csv(f"{OUT}/stops_list.csv", index=False)
    json.dump({k: {kk: (list(vv) if isinstance(vv, tuple) else vv) for kk, vv in v.items()} for k, v in res.items()}, open(f"{OUT}/correlations.json", "w"), indent=1)
    json.dump({"trials": len(TRIALS), "labels": TRIALS}, open(f"{OUT}/trials.json", "w"), indent=1)

    pd.set_option("display.width", 250, "display.max_columns", 40, "display.max_rows", 300, "display.float_format", lambda v: f"{v:.3f}")
    print("\n=== CORRELATIONS ===")
    for k, r in res.items():
        print(f"{k:62s} n={r['n']:4d} P={r['pearson']:+.3f} [{r['p_ci'][0]:+.3f},{r['p_ci'][1]:+.3f}] S={r['spearman']:+.3f} [{r['s_ci'][0]:+.3f},{r['s_ci'][1]:+.3f}] beta={r['beta']:+.3f} [{r['beta_ci'][0]:+.3f},{r['beta_ci'][1]:+.3f}]  p_p={r['p_p']:.3g}")
    print("\n=== STOPS vs BTC/ETH (same minutes) ===")
    print(stop_tab_df)
    print("\n=== REGIMES ===")
    print(RG.drop(columns=["rest_sum"]).to_string())
    print("\n=== CONCENTRATION days ===")
    print(CS)
    print("\n=== clusters (peak >= 3) ===")
    print(CL.to_string())
    print("\n=== WORST 10 days (entry day UTC) ===")
    print(WD[["date", "usd", "n", "stops", "conc", "BTC_ret", "BTC_dd", "BTC_ru", "ETH_ret", "ETH_dd", "ETH_ru"]])
    print("\n=== BEST 10 days ===")
    print(BD[["date", "usd", "n", "stops", "conc", "BTC_ret", "BTC_dd", "BTC_ru", "ETH_ret", "ETH_dd", "ETH_ru"]])
    print("\n=== worst 10 trades ===")
    print(WT)
    print("\n=== MONTHS ===")
    print(MM[["k", "usd", "n", "stops", "BTC_ret", "BTC_dd", "BTC_ru", "ETH_ret", "ETH_dd", "ETH_ru"]])
    print("\nTRIALS (cells counted):", len(TRIALS))


if __name__ == "__main__":
    main()
