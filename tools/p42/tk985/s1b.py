"""TK-985 stage 1b (PS-1353 + amendment 1 PS-1354, notes of critic round 16): the cheapest decisive test of the event-driven direction.

  python3 s1b.py abuild <p3 run root> <out dir> [--shard i/n] [--windows y08,...]   (a) per-trade arrays of our trades (union of both lines) -> <out>/tr-<i>.pkl
  python3 s1b.py aread  <out dir>                                                  (a) the read -> <out>/a-rows.json, <out>/a-counts.json
  python3 s1b.py b      <out dir> [--month 2025-11] [--shard i/n]                  (b) market-wide pilot: long-liquidation clusters of every coin of the tick store
  python3 s1b.py read   <out dir> <out.md>                                         tables + the decision of §3 / amendment 1 §8

Everything pure (detectors, price, matching, statistics) lives at the top and is tested on synthetic data (`tools/p42/tests/test_tk985_s1b.py`).
Definitions: see `kb/task/TK-985/prereg-1b.md` + `prereg-1b-amend1.md` (cluster §5, anchors §1, quasi-mid §3, matches §2, day view §4, (a) set 2 §6, exact test §7).
Resolutions of details the text leaves open (stated here, for the critic): the percentile threshold of (a) uses the history before the SIGNAL of the trade, of (b) the history before the
START OF THE UTC DAY of the anchor; «readable day» of the history = a day with >= 1 readable liquidation hour file; a readable liquidation hour = the CHD hour file exists with >= 1 row.
"""
from __future__ import annotations

import datetime as dt
import json
import math
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

UTC = dt.timezone.utc
SIDE_LONG, SIDE_SHORT = 0, 1             # side of the LIQUIDATED position: SELL = a long liquidated (forced seller), BUY = a short liquidated (forced buyer)
EVENTS = ("L", "S", "B")
NAMES = dict(L="short-liquidation cluster of the coin", S="stop-hunt burst (5-s taker buy >= 3x)", B="BTC minute >= 3 sd up")
W_PRIMARY, W_LATE = (300, 10), (300, 60)  # (a) windows [anchor - a, anchor - b)
HS = (5, 15, 30, 60, 120, 300, 900)
HIST_DAYS, HIST_MIN_NONZERO, HIST_MIN_DAYS = 7, 20, 5


# ───────────────────────────── primitives ─────────────────────────────

def rsum(x: np.ndarray, w: int) -> np.ndarray:
    """out[k] = sum x[k-w+1 .. k] (partial window at the start)."""
    c = np.concatenate(([0.0], np.cumsum(x, dtype=np.float64)))
    k = np.arange(len(x))
    return c[k + 1] - c[np.maximum(k + 1 - w, 0)]


def prefix_bad(ok: np.ndarray) -> np.ndarray:
    return np.concatenate(([0], np.cumsum(~np.asarray(ok, bool))))


def all_ok(pre: np.ndarray, a: int, b: int) -> bool:
    """every second a .. b-1 is readable (and the range lies inside the array)."""
    return a >= 0 and b <= len(pre) - 1 and b > a and pre[b] - pre[a] == 0


# ───────────────────────────── liquidations ─────────────────────────────

class LiqTable:
    """CHD hour files (`all/<YYYY-MM-DD_HH>.parquet`: sym, side, event_time ms, notional; the clock is the print's own E = event_time, critic round 18 A1 — from 14.04.2026 E = T + 1.0 s median, before E ≈ T + 4 ms) of several dirs as sorted arrays per side. A readable hour = the file exists with >= 1 row (a file
    with no row at all = a dead stream = not readable, TK-931). `hours` = epoch hours of the readable files."""

    def __init__(self, dirs, lo_hour: int | None = None, hi_hour: int | None = None):
        import pyarrow.parquet as pq
        self.codes: dict = {}
        keys = [[], []]
        nots = [[], []]
        hours = set()
        for d in dirs:
            if not os.path.isdir(d):
                continue
            for f in sorted(os.listdir(d)):
                if not f.endswith(".parquet"):
                    continue
                h = int(dt.datetime.strptime(f[:13], "%Y-%m-%d_%H").replace(tzinfo=UTC).timestamp()) // 3600
                if (lo_hour is not None and h < lo_hour) or (hi_hour is not None and h >= hi_hour) or h in hours:
                    continue
                try:
                    tb = pq.read_table(f"{d}/{f}", columns=["sym", "side", "event_time", "notional"])
                except Exception:                      # a file still being written by a downloader: not readable now (counted as no hour, never as zero prints)
                    continue
                if tb.num_rows == 0:
                    continue
                hours.add(h)
                x = tb.to_pydict()
                for s, sd, tt, nt in zip(x["sym"], x["side"], x["event_time"], x["notional"]):
                    c = self.codes.setdefault(s, len(self.codes))
                    sd_i = SIDE_LONG if sd == "SELL" else SIDE_SHORT
                    keys[sd_i].append((c << 32) | (tt // 1000))
                    nots[sd_i].append(nt)
        self.hours = np.array(sorted(hours), np.int64)
        self.key, self.not_ = [], []
        for i in (0, 1):
            k, n = np.array(keys[i], np.int64), np.array(nots[i], np.float64)
            o = np.argsort(k, kind="stable")
            self.key.append(k[o])
            self.not_.append(n[o])

    def ok_seconds(self, sec0: int, n: int) -> np.ndarray:
        return np.isin((sec0 + np.arange(n, dtype=np.int64)) // 3600, self.hours)

    def rows(self, sym: str, side: int, sec_a: int, sec_b: int):
        c = self.codes.get(sym)
        if c is None:
            return np.zeros(0, np.int64), np.zeros(0)
        lo, hi = np.searchsorted(self.key[side], [(c << 32) | sec_a, (c << 32) | sec_b])
        return (self.key[side][lo:hi] & 0xFFFFFFFF), self.not_[side][lo:hi]

    def series(self, sym: str, side: int, sec0: int, n: int):
        """(print count, notional) per second."""
        s, v = self.rows(sym, side, sec0, sec0 + n)
        s = s - sec0
        return np.bincount(s, minlength=n).astype(np.float64), np.bincount(s, weights=v, minlength=n)

    def hist95(self, sym: str, side: int, sec: int):
        """95th pct of NON-ZERO per-UTC-minute notional of the coin over the 7 days before `sec` (amendment 1 §5); None = the print clause alone (< 20 non-zero minutes or < 5 readable days)."""
        a = sec - HIST_DAYS * 86400
        days = {int(h) // 24 for h in self.hours if a // 3600 <= h < sec // 3600}
        if len(days) < HIST_MIN_DAYS:
            return None
        s, v = self.rows(sym, side, a, sec)
        if len(s) == 0:
            return None
        m, inv = np.unique(s // 60, return_inverse=True)
        per = np.bincount(inv, weights=v)
        per = per[per > 0]
        if len(per) < HIST_MIN_NONZERO:
            return None
        return float(np.percentile(per, 95))


def liq_dirs() -> list[str]:
    """the three directories of CHD hour files (TK-931 trade hours; TK-985 download 25.10–30.11.2025; TK-986 vendor download). The first directory that holds an hour wins."""
    return [os.environ.get("S1B_LIQ1", "/data/tk931/liq/all"), os.environ.get("S1B_LIQ2", "/data/tk985/s1b/liq/all"), os.environ.get("S1B_LIQ3", "/data/liq-vendor/all")]


def cluster_cond(cnt: np.ndarray, notl: np.ndarray, thr) -> np.ndarray:
    """second k holds when the 60-s window ending at k (k >= 59) has >= 3 prints OR 60-s notional > 0 and >= thr (scalar / per-second array / None = print clause alone). Causal."""
    c60, n60 = rsum(cnt, 60), rsum(notl, 60)
    cond = c60 >= 3
    if thr is not None:
        with np.errstate(invalid="ignore"):
            cond = cond | ((n60 > 0) & (n60 >= thr))
    cond[:59] = False
    return cond


def episodes(cnt: np.ndarray, notl: np.ndarray, thr, gap_new: int = 300, gap_end: int = 30):
    """[(start, t1, end)] seconds. start = the first second of a run of seconds on which the condition holds (detection second); t1 = the last print of the cluster (a print within 30 s of the
    previous print continues it); end = t1 + 30 = the second at which 30 s with no print have just passed. A new episode needs start >= previous end + 300: a run of the condition that began
    inside the 5-min wait is the tail of a cluster that started too early and is NOT an episode (its prints are not new). An episode whose end is beyond the array, or whose end precedes its
    own detection second (a notional-clause detection after the cluster was over, only at a threshold change), is dropped."""
    n = len(cnt)
    cs = np.flatnonzero(cluster_cond(cnt, notl, thr))
    rs = cs[np.concatenate(([True], np.diff(cs) > 1))] if len(cs) else cs      # first second of every run of the condition
    out, i = [], 0
    while i < len(rs):
        s = int(rs[i])
        last = s if cnt[s] > 0 else int(max(np.flatnonzero(cnt[:s + 1] > 0)[-1], 0))
        while True:
            nxt = np.flatnonzero(cnt[last + 1:last + 1 + gap_end] > 0)
            if not len(nxt):
                break
            last = last + 1 + int(nxt[-1])
        end = last + gap_end
        if end >= n:
            break
        if end >= s:
            out.append((s, last, end))
        i = int(np.searchsorted(rs, max(end, s) + gap_new))
    return out


# ───────────────────────────── price: quasi-mid ─────────────────────────────

def second_last(T: np.ndarray, P: np.ndarray, mask: np.ndarray, b0: int, n: int) -> np.ndarray:
    """last price per second among the trades of `mask` (0 = none)."""
    out = np.zeros(n)
    ix = np.flatnonzero(mask)
    sec = T[ix] // 1000 - b0
    keep = (sec >= 0) & (sec < n)
    out[sec[keep]] = P[ix][keep]                      # ascending time: the last write wins
    return out


def carry(x: np.ndarray, w: int = 5) -> np.ndarray:
    """most recent non-zero value within the last w seconds (k-w+1 .. k); NaN when none."""
    k = np.arange(len(x))
    idx = np.maximum.accumulate(np.where(x > 0, k, -1))
    ok = (idx >= 0) & (k - idx < w)
    return np.where(ok, x[np.maximum(idx, 0)], np.nan)


def quasi_mid(last_buy: np.ndarray, last_sell: np.ndarray) -> np.ndarray:
    """(last taker-buy + last taker-sell price) / 2, both from the last 5 s; NaN (= no data) otherwise."""
    return (carry(last_buy, 5) + carry(last_sell, 5)) / 2.0


def last_trade(last_any: np.ndarray) -> np.ndarray:
    return carry(last_any, 5)


def fwd_ret(px: np.ndarray, k: int, h: int) -> float:
    """bps, + = price DOWN, from the price at second k to the price at k + h; NaN = no data (never 0)."""
    if k < 0 or k + h >= len(px):
        return float("nan")
    a, b = px[k], px[k + h]
    if not (a > 0 and b > 0):
        return float("nan")
    return float((a - b) / a * 1e4)


def prior_ret(px: np.ndarray, k: int, w: int) -> float:
    """bps, + = price UP over the w seconds before k (NaN when no data)."""
    if k - w < 0:
        return float("nan")
    a, b = px[k - w], px[k]
    if not (a > 0 and b > 0):
        return float("nan")
    return float((b - a) / a * 1e4)


def vol_series(px: np.ndarray, w: int = 900, min_valid: int = 300) -> np.ndarray:
    """prior-w-second sd (rms) of the 1-s log returns of the price (forward-filled up to 60 s); NaN where fewer than min_valid returns."""
    f = px.copy()
    idx = np.maximum.accumulate(np.where(f > 0, np.arange(len(f)), -1))
    ok = (idx >= 0) & (np.arange(len(f)) - idx <= 60)
    f = np.where(ok, f[np.maximum(idx, 0)], np.nan)
    lr = np.diff(np.log(f), prepend=np.nan)
    v = ~np.isnan(lr)
    s2 = np.concatenate(([0.0], np.cumsum(np.where(v, lr * lr, 0.0))))
    cn = np.concatenate(([0], np.cumsum(v)))
    k = np.arange(len(px))
    lo = np.maximum(k + 1 - w, 0)
    nn = cn[k + 1] - cn[lo]
    with np.errstate(invalid="ignore", divide="ignore"):
        out = np.sqrt((s2[k + 1] - s2[lo]) / nn)
    return np.where(nn >= min_valid, out, np.nan)


# ───────────────────────────── matching (b) ─────────────────────────────

def _sign(x: float) -> int:
    x = round(x, 1)
    return int(x > 0) - int(x < 0)


def ret_match(rc: float, re: float) -> bool:
    """same sign and within +-25 % of the event's (or +-2 bps, whichever is larger)."""
    if rc != rc or re != re:
        return False
    return _sign(rc) == _sign(re) and abs(rc - re) <= max(0.25 * abs(re), 2.0)


def match_primary(ev: dict, C: dict, n: int = 5) -> list[int]:
    """candidate indices (into the arrays of C: sec, hour, day, r1, r5, vol): other day, vol within +-25 %, prior 1-min and 5-min returns matched; same hour first, then any hour; nearest vol first."""
    if not (ev["vol"] > 0) or ev["r1"] != ev["r1"] or ev["r5"] != ev["r5"]:
        return []
    cand = []
    for i in np.flatnonzero((C["day"] != ev["day"]) & (np.abs(C["vol"] / ev["vol"] - 1.0) <= 0.25)):
        if ret_match(C["r1"][i], ev["r1"]) and ret_match(C["r5"][i], ev["r5"]):
            cand.append((0 if C["hour"][i] == ev["hour"] else 1, abs(C["vol"][i] / ev["vol"] - 1.0), int(i)))
    cand.sort()
    return [c[2] for c in cand[:n]]


def match_vol(ev: dict, C: dict, n: int = 5) -> list[int]:
    """the PS-1353 line: same hour, other day, vol within +-25 %, nearest vol."""
    if not (ev["vol"] > 0):
        return []
    m = np.flatnonzero((C["day"] != ev["day"]) & (C["hour"] == ev["hour"]) & (np.abs(C["vol"] / ev["vol"] - 1.0) <= 0.25))
    o = sorted(m, key=lambda i: abs(C["vol"][i] / ev["vol"] - 1.0))
    return [int(i) for i in o[:n]]


def control_grid(sec0: int, px: np.ndarray, okall: np.ndarray, cnt: np.ndarray, eps: list, step: int = 60) -> dict:
    """quiet candidate seconds on a minute grid: readable +-15 min, no episode (start-15min .. end+15min) overlapping +-15 min, no liquidation print (any, this side) within +-5 min,
    prior 1 / 5-min returns and prior-15-min vol defined. Returns arrays sec (index), hour, day, r1, r5, vol."""
    n = len(px)
    pb = prefix_bad(okall)
    busy = np.zeros(n + 1, np.int64)
    for s, _t1, e in eps:
        busy[max(0, s - 900 - 900)] += 1
        busy[min(n, e + 900 + 900 + 1)] -= 1
    busy = np.cumsum(busy)[:n] > 0
    pr = np.concatenate(([0], np.cumsum(cnt > 0)))
    vol = vol_series(px)
    sec_l, hr, dy, r1, r5, vl = [], [], [], [], [], []
    for c in range(900, n - 900, step):
        if busy[c] or not all_ok(pb, c - 900, c + 901):
            continue
        if pr[min(n, c + 301)] - pr[max(0, c - 300)] > 0:
            continue
        if not (vol[c] > 0):
            continue
        a, b = prior_ret(px, c, 60), prior_ret(px, c, 300)
        if a != a or b != b:
            continue
        t = sec0 + c
        sec_l.append(c); hr.append((t // 3600) % 24); dy.append(t // 86400); r1.append(a); r5.append(b); vl.append(vol[c])
    return dict(sec=np.array(sec_l, np.int64), hour=np.array(hr), day=np.array(dy), r1=np.array(r1), r5=np.array(r5), vol=np.array(vl))


# ───────────────────────────── statistics ─────────────────────────────

def sign_p(k: int, n: int) -> float:
    """two-sided exact sign test."""
    if n == 0:
        return float("nan")
    lo = min(k, n - k)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(lo + 1)) / 2 ** n)


def holm(ps: list[float]) -> list[float]:
    idx = sorted(range(len(ps)), key=lambda i: ps[i])
    out, mx = [0.0] * len(ps), 0.0
    for r, i in enumerate(idx):
        mx = max(mx, min(1.0, (len(ps) - r) * ps[i]))
        out[i] = mx
    return out


def poisson_binomial_ge(ms: list[float], obs: int) -> float:
    """exact P(X >= obs), X = sum of independent Bernoulli(m_i)."""
    pm = np.array([1.0])
    for m in ms:
        pm = np.convolve(pm, [1.0 - m, m])
    return float(pm[obs:].sum())


def one_sided_p(xs: list[int], ms: list[float]):
    """(p, kind): exact Poisson-binomial when sum m < 5, else the normal z; one-sided (more events before stops)."""
    obs, tot = int(sum(xs)), float(sum(ms))
    if tot < 5:
        return poisson_binomial_ge(ms, obs), "exact"
    v = float(sum(m * (1 - m) for m in ms))
    z = (obs - tot) / math.sqrt(v) if v > 0 else float("nan")
    return 0.5 * math.erfc(z / math.sqrt(2)), "normal"


# ───────────────────────────── (a): our trades ─────────────────────────────

def btc_events(n: int, b0: int, m0: int, c, ok):
    """(event, readable) over the bars: minute return >= 3 sd of the prior 60 one-minute returns (>= 30 valid), set on the bar that ends the minute; readable only where the minute's return and sd exist."""
    ev, okb = np.zeros(n, bool), np.zeros(n, bool)
    c, ok = np.asarray(c, np.float64), np.asarray(ok, bool)
    ret = np.full(len(c), np.nan)
    if len(c) >= 2:
        g = (c[:-1] > 0) & (c[1:] > 0) & ok[:-1] & ok[1:]
        ret[1:][g] = c[1:][g] / c[:-1][g] - 1.0
    for i in range(len(c)):
        prev = ret[max(1, i - 60):i]
        prev = prev[~np.isnan(prev)]
        if len(prev) < 30 or math.isnan(ret[i]):
            continue
        sd = float(prev.std(ddof=1))
        a, b = (m0 + i) * 60 - b0, (m0 + i + 1) * 60 - b0
        if b > 0 and a < n:
            okb[max(a, 0):min(b, n)] = True
        k = b - 1
        if sd > 0 and ret[i] >= 3.0 * sd and 0 <= k < n:
            ev[k] = True
    return ev, okb


class Trade:
    """one trade of our lines with event masks / readable masks per second (bar k = second b0 + k)."""

    def __init__(self, d: dict):
        self.__dict__.update(d)
        self.Q = {e: prefix_bad(self.ok[e]) for e in EVENTS}
        self.P = {e: np.concatenate(([0], np.cumsum(self.ev[e]))) for e in EVENTS}

    def window(self, k: int, e: str, wv=W_PRIMARY):
        """(present 1/0 or None = not evaluable, first event bar or None) in bars [k - wv[0], k - wv[1])."""
        a, b = k - wv[0], k - wv[1]
        if a < 0 or b > self.n or b <= a or self.Q[e][b] - self.Q[e][a] > 0:
            return None, None
        if self.P[e][b] - self.P[e][a] == 0:
            return 0, None
        return 1, a + int(np.argmax(self.ev[e][a:b]))

    def exc(self, k: int, back: int = 300) -> float:
        """adverse excursion (bps of the entry price, + = price above the short entry) at the window start; 0 when that second is before the entry."""
        kw = k - back
        if kw < 0 or (self.b0 + kw) * 1000 < self.ent:
            return 0.0
        return float((self.last[kw] - self.ent_px) / self.ent_px * 1e4)


def run_a(trades: list[Trade]) -> list[dict]:
    """one row per (stop, event, window variant, set): x (the stop's window), matched n / with the event / not evaluable, lead time."""
    out = []
    for per in sorted({t.period for t in trades}):
        T = [t for t in trades if t.period == per]
        for s in T:
            if s.cl != "stop" or not s.trig:
                continue
            age = s.trig - s.ent
            ks = s.trig // 1000 - s.b0
            for e in EVENTS:
                for wv in (W_PRIMARY, W_LATE):
                    x, first = s.window(ks, e, wv)
                    lead = (ks - first) if first is not None else None
                    es = s.exc(ks)
                    for setno in (1, 2):
                        hit = tot = nd = 0
                        for j in T:
                            if j is s or j.ext <= j.ent + age:
                                continue
                            kj = (j.ent + age) // 1000 - j.b0
                            if setno == 2 and abs(j.exc(kj) - es) > 25.0:
                                continue
                            v, _ = j.window(kj, e, wv)
                            if v is None:
                                nd += 1
                            else:
                                tot += 1
                                hit += v
                        out.append(dict(period=per, id=s.id, line=s.line, month=s.mo, day=s.day, btcmin=int(s.trig // 60000), event=e, w=wv[1], set=setno, age_s=age / 1000, x=x, lead=lead,
                                        m_n=tot, m_hit=hit, m_nd=nd, m=(hit / tot) if tot else None))
    return out


def a_stats(rows: list[dict], e: str, per: str, setno: int, w: int):
    R = [r for r in rows if r["event"] == e and r["period"] == per and r["set"] == setno and r["w"] == w]
    allr = len(R)
    R = [r for r in R if r["x"] is not None and r["m"] is not None and (setno == 1 or r["m_n"] >= 5)]
    if not R:
        return dict(n=0, all=allr)
    xs, ms = [r["x"] for r in R], [r["m"] for r in R]
    p, kind = one_sided_p(xs, ms)
    v = float(sum(m * (1 - m) for m in ms))
    z = (sum(xs) - sum(ms)) / math.sqrt(v) if v > 0 else float("nan")
    mx, mm = float(np.mean(xs)), float(np.mean(ms))
    leads = [r["lead"] for r in R if r["x"] == 1 and r["lead"] is not None]
    # sensitivity: stops collapsed by distinct day (and for B by distinct BTC minute)
    key = (lambda r: r["btcmin"]) if e == "B" else (lambda r: r["day"])
    grp: dict = {}
    for r in R:
        grp.setdefault(key(r), []).append(r)
    gx = float(np.mean([np.mean([r["x"] for r in g]) for g in grp.values()]))
    gm = float(np.mean([np.mean([r["m"] for r in g]) for g in grp.values()]))
    return dict(n=len(R), all=allr, x=100 * mx, m=100 * mm, ratio=(mx / mm if mm > 0 else (float("inf") if mx > 0 else float("nan"))), p=p, kind=kind, z=z,
                days=len({r["day"] for r in R}), groups=len(grp), gx=100 * gx, gm=100 * gm, pairs=sum(r["m_n"] for r in R), nd=sum(r["m_nd"] for r in R),
                lead_q=[float(q) for q in np.percentile(leads, [25, 50, 75])] if leads else None, lead60=(100 * sum(1 for l in leads if l >= 60) / len(leads)) if leads else None, n_ev=len(leads))


def build_trade(rec: dict, store, liq: LiqTable, btc_cache: dict):
    """tick store + liquidations + BTC of one record -> Trade dict (None = isolated / no tape)."""
    import ev_tape as T
    from ev_rules import parse_lots
    sig, ext = rec["sig"], rec["ext"]
    if rec["ent"] >= T.LAST_MS:
        return None
    b0 = (sig - T.PRE_MS) // 1000
    end = min(ext + 5000, T.LAST_MS)
    n = max(0, (end - b0 * 1000) // 1000)
    if n < 100:
        return None
    Tm, P, V, B, okd = store.span(rec["sym"], b0 * 1000, (b0 + n) * 1000)
    bars = T.make_bars(Tm, P, V, B, b0, n, okd)
    ok = np.asarray(bars["ok"], bool)
    ks = sig // 1000 - b0
    cnt, notl = liq.series(rec["sym"], SIDE_SHORT, b0, n)
    lok = liq.ok_seconds(b0, n)
    thr = liq.hist95(rec["sym"], SIDE_SHORT, sig // 1000)
    cntL, notlL = liq.series(rec["sym"], SIDE_LONG, b0, n)                      # the LONG-liquidation series (fuel in a short's direction), vessels row (coordinator 11.12)
    thrL = liq.hist95(rec["sym"], SIDE_LONG, sig // 1000)
    evL = cluster_cond(cnt, notl, thr)
    okL = lok & np.concatenate(([False] * 59, [True] * (n - 59)))
    okL = okL & (np.concatenate(([0], np.cumsum(~lok)))[np.arange(n) + 1] - np.concatenate(([0], np.cumsum(~lok)))[np.maximum(np.arange(n) - 59, 0)] == 0)
    bv = np.asarray(bars["bv"], np.float64)
    med = None
    if ks - 1800 >= 0 and ok[ks - 1800:ks].all():
        r = rsum(bv[ks - 1800:ks], 5)[4:]
        med = float(np.median(r)) if len(r) else None
    evS = (rsum(bv, 5) >= 3.0 * med) if (med and med > 0) else np.zeros(n, bool)
    pb = np.concatenate(([0], np.cumsum(~ok)))
    k = np.arange(n)
    okS = ((pb[k + 1] - pb[np.maximum(k - 4, 0)]) == 0) & (k >= 4) & bool(med and med > 0)
    bm0, bc, bok = T.btc_minutes(store, sig - T.BTC_PRE_MS, min(ext, T.LAST_MS - 1) + 1, btc_cache)
    evB, okB = btc_events(n, b0, int(bm0), bc, bok) if len(bc) else (np.zeros(n, bool), np.zeros(n, bool))
    lots = parse_lots(rec["orders"])
    trig = [L["trig_ms"] for k_, L in lots.items() if k_ >= 0 and L["exit_kind"] == "stop" and L["trig_ms"]]
    ent_px = lots[min(k_ for k_ in lots if k_ >= 0)]["ent_px"]
    return dict(id=rec["id"], line=rec["line"], period=rec["period"], mo=rec["mo"], day=rec["day"], cl=rec["cl"], sig=sig, ent=rec["ent"], ext=ext, trig=max(trig) if trig else 0,
                b0=int(b0), n=int(n), ent_px=float(ent_px), last=np.asarray(bars["last"], np.float64), hist_ok=thr is not None,
                ev=dict(L=evL & okL, S=evS & okS, B=evB & okB), ok=dict(L=okL, S=okS, B=okB),
                cnt=cnt.astype(np.int16), notl=notl.astype(np.float32), lok=np.asarray(lok, bool), thr=thr,
                cntL=cntL.astype(np.int16), notlL=notlL.astype(np.float32), thrL=thrL)          # raw short-liquidation series: ladders, clauses, firings (critic round 18 B)


def main_abuild(root: str, out: str, shard: str = "0/1", windows=None):
    import ev_tape as T
    os.makedirs(out, exist_ok=True)
    si, sn = (int(x) for x in shard.split("/"))
    recs = [r for r in T.records(root, windows) if r["ent"] < T.LAST_MS]
    recs = sorted(recs, key=lambda r: (r["w"] in T.W2025, r["sym"], r["sig"]))
    recs = [r for j, r in enumerate(recs) if j % sn == si]
    lo = min(r["sig"] for r in recs) // 3_600_000 - 24 * HIST_DAYS
    liq = LiqTable(liq_dirs(), lo_hour=lo)
    stores = {"25": T.Store(T.ROOT25, T.ROOT26), "26": T.Store(T.ROOT26, T.ROOT25)}
    cache: dict = {}
    res = []
    for r in recs:
        d = build_trade(r, stores["25" if r["w"] in T.W2025 else "26"], liq, cache)
        if d:
            res.append(d)
    with open(f"{out}/tr-{si}.pkl", "wb") as fh:
        pickle.dump(res, fh)
    print("built", len(res), "of", len(recs), flush=True)


def main_aread(out: str):
    ds = []
    for f in sorted(os.listdir(out)):
        if f.startswith("tr-") and f.endswith(".pkl"):
            ds += pickle.load(open(f"{out}/{f}", "rb"))
    seen, trades = set(), []
    for d in ds:
        k = (d["id"], d["line"])
        if k in seen:
            continue
        seen.add(k)
        trades.append(Trade(d))
    rows = run_a(trades)
    json.dump(rows, open(f"{out}/a-rows.json", "w"))
    cnt = dict(trades={p: sum(1 for t in trades if t.period == p) for p in ("2025", "2026")}, stops={p: sum(1 for t in trades if t.period == p and t.cl == "stop") for p in ("2025", "2026")},
               stops_trig={p: sum(1 for t in trades if t.period == p and t.cl == "stop" and t.trig) for p in ("2025", "2026")},
               hist_ok={p: [sum(1 for t in trades if t.period == p and t.hist_ok), sum(1 for t in trades if t.period == p)] for p in ("2025", "2026")})
    json.dump(cnt, open(f"{out}/a-counts.json", "w"), indent=1)
    print(cnt)


# ───────────────────────────── (b): market-wide pilot ─────────────────────────────

def coin_month(sym: str, sec0: int, qm: np.ndarray, lt: np.ndarray, tape_ok: np.ndarray, cnt: np.ndarray, notl: np.ndarray, liq_ok: np.ndarray, thr) -> tuple[list[dict], dict]:
    """episodes of one coin on the month grid (bar 0 = second sec0) with their effects against the two control lines. qm = quasi-mid, lt = last-trade price (sensitivity)."""
    n = len(qm)
    okall = tape_ok & liq_ok
    eps_all = episodes(cnt, notl, thr)
    pb = prefix_bad(okall)
    eps = [e for e in eps_all if all_ok(pb, e[0] - 60, e[2] + 1)]
    grid = control_grid(sec0, qm, okall, cnt, eps_all)
    stat = dict(episodes_all=len(eps_all), episodes_readable=len(eps), grid=len(grid["sec"]))
    rows = []
    vol = vol_series(qm)
    for s, t1, e in eps:
        for tag, k in (("start", s), ("end", e)):
            t = sec0 + k
            ev = dict(day=t // 86400, hour=(t // 3600) % 24, r1=prior_ret(qm, k, 60), r5=prior_ret(qm, k, 300), vol=float(vol[k]) if vol[k] == vol[k] else float("nan"))
            dropped = not (qm[k] > 0)
            ip, iv = match_primary(ev, grid), match_vol(ev, grid)
            row = dict(sym=sym, tag=tag, k=int(k), day=dt.datetime.fromtimestamp(t, UTC).date().isoformat(), minute=int(t // 60), prints=int(cnt[max(0, s - 59):s + 1].sum()), dur=int(t1 - s),
                       r1=ev["r1"], r5=ev["r5"], qm_drop=bool(dropped), n_primary=len(ip), n_vol=len(iv))
            for h in HS:
                r = fwd_ret(qm, k, h)
                rl = fwd_ret(lt, k, h)
                for line, ci in (("p", ip), ("v", iv)):
                    rc = [fwd_ret(qm, int(grid["sec"][i]), h) for i in ci]
                    rc = [x for x in rc if x == x]
                    row[f"e{line}{h}"] = (r - float(np.mean(rc))) if (rc and r == r) else float("nan")
                rc1 = [fwd_ret(qm, int(grid["sec"][i]) + 1, h) for i in ip]                  # the forward clock: a rule on E sees the anchor ~ 1 s later (critic round 18 A1)
                rc1 = [x for x in rc1 if x == x]
                r1s = fwd_ret(qm, k + 1, h)
                row[f"ep{h}d1"] = (r1s - float(np.mean(rc1))) if (rc1 and r1s == r1s) else float("nan")
                rcl = [fwd_ret(lt, int(grid["sec"][i]), h) for i in ip]
                rcl = [x for x in rcl if x == x]
                row[f"lt{h}"] = (rl - float(np.mean(rcl))) if (rcl and rl == rl) else float("nan")
                row[f"raw{h}"] = r
            rows.append(row)
    return rows, stat


RISE_EDGES = np.arange(-500, 3010, 10)                  # bps; the price-alone control of (a): rise of the coin over a 290-s window [t - 300, t - 10)


def control_hist(px: np.ndarray, tape_ok: np.ndarray, lok: np.ndarray, cs: np.ndarray, ns: np.ndarray, thr, life: np.ndarray, step: int = 5) -> dict | None:
    """price-alone control of the (a) L cell (critic round 18 B1): moments t (every `step` s) of ONE coin with no trade of ours open (`life` = 1 on the seconds of our trades of the coin),
    rise = px[t - 10] / px[t - 300] - 1 (bps, + = up; the same window as a stop's [anchor - 5 min, anchor - 10 s)), and whether the short-liquidation side of the window shows a cluster.
    Returns counts per rise bin (RISE_EDGES): n moments, and with: cluster as defined (L), print clause alone (P), >= 1 / >= 2 / >= 3 short-liquidation prints (c1 / c2 / c3).
    A moment counts only when both prices exist, the day is readable, every liquidation hour of [t - 359, t - 10) is present (no data is never 0) and no trade of ours overlaps [t - 300, t]."""
    n = len(px)
    if n < 400:
        return None
    t = np.arange(360, n, step)
    p0, p1 = px[t - 300], px[t - 10]
    good = (p0 > 0) & (p1 > 0) & np.asarray(tape_ok, bool)[t]
    pl = prefix_bad(lok)
    good &= (pl[t - 10] - pl[t - 359]) == 0
    pi = np.concatenate(([0], np.cumsum(np.asarray(life, np.int64))))
    good &= (pi[t + 1] - pi[t - 300]) == 0
    t, p0, p1 = t[good], p0[good], p1[good]
    if not len(t):
        return None
    rise = (p1 / p0 - 1.0) * 1e4
    pre = lambda x: np.concatenate(([0], np.cumsum(x, dtype=np.int64)))        # noqa: E731
    win = lambda p: p[t - 10] - p[t - 300]                                      # noqa: E731
    hits = dict(L=win(pre(cluster_cond(cs, ns, thr))) > 0, P=win(pre(cluster_cond(cs, ns, None))) > 0)
    c = win(pre(cs))
    hits.update(c1=c >= 1, c2=c >= 2, c3=c >= 3)
    nb = len(RISE_EDGES) - 1
    ix = np.searchsorted(RISE_EDGES, rise, side="right") - 1
    inside = (ix >= 0) & (ix < nb)
    out = dict(n=np.bincount(ix[inside], minlength=nb).tolist(), n_out=int((~inside).sum()))
    for k, h in hits.items():
        out[k] = np.bincount(ix[inside & h], minlength=nb).tolist()
    return out


def tape_arrays(store, sym: str, sec0: int, n: int):
    """per-second last buy price, last sell price, last any price (e8; 0 = none), readable-day mask over n seconds from sec0 (whole days)."""
    lb, ls, la = np.zeros(n), np.zeros(n), np.zeros(n)
    ok = np.zeros(n, bool)
    for d in range(n // 86400):
        day = sec0 // 86400 + d
        x = store.day(sym, day)
        if x is None:
            continue
        t, p, v, bb = x
        a, b = d * 86400, (d + 1) * 86400
        lb[a:b] = second_last(t, p, bb, day * 86400, 86400)
        ls[a:b] = second_last(t, p, ~bb, day * 86400, 86400)
        la[a:b] = second_last(t, p, np.ones(len(t), bool), day * 86400, 86400)
        ok[a:b] = True
    return lb, ls, la, ok


def main_b(out: str, month: str = "2025-11", shard: str = "0/1", lives: str | None = None):
    import ev_tape as T
    os.makedirs(out, exist_ok=True)
    si, sn = (int(x) for x in shard.split("/"))
    y, mo = (int(x) for x in month.split("-"))
    a = dt.datetime(y, mo, 1, tzinfo=UTC)
    b = dt.datetime(y + (mo == 12), mo % 12 + 1, 1, tzinfo=UTC)
    sec0, n = int(a.timestamp()), int((b - a).total_seconds())
    liq = LiqTable(liq_dirs(), lo_hour=sec0 // 3600 - 24 * HIST_DAYS, hi_hour=sec0 // 3600 + n // 3600)
    lok = liq.ok_seconds(sec0, n)
    root = T.ROOT25 if y == 2025 else T.ROOT26
    syms = sorted(d for d in os.listdir(root) if os.path.isdir(f"{root}/{d}"))
    syms = [s for i, s in enumerate(syms) if i % sn == si]
    st = T.Store(root, T.ROOT26 if root == T.ROOT25 else T.ROOT25, keep=1)
    rows, cov = [], []
    days = n // 86400
    ctrl, ctrl_err = [], []
    lv = json.load(open(lives)) if lives else {}
    for sym in syms:
        lb, ls, la, ok = tape_arrays(st, sym, sec0, n)
        if not ok.any():
            continue
        cnt, notl = liq.series(sym, SIDE_LONG, sec0, n)
        thr = np.full(n, np.inf)
        for d in range(days):
            h = liq.hist95(sym, SIDE_LONG, sec0 + d * 86400)
            if h is not None:
                thr[d * 86400:(d + 1) * 86400] = h
        r, stat = coin_month(sym, sec0, quasi_mid(lb, ls), last_trade(la), ok, cnt, notl, lok, thr)
        rows += r
        cov.append(dict(sym=sym, days_ok=int(ok.sum() // 86400), prints=int(cnt.sum()), hist_days=int((thr[::86400] < np.inf).sum()), **stat))
        try:                                                  # (a) price-alone control; a failure here never stops (b)
            cs, ns = liq.series(sym, SIDE_SHORT, sec0, n)
            thrs = np.full(n, np.inf)
            for d in range(days):
                h = liq.hist95(sym, SIDE_SHORT, sec0 + d * 86400)
                if h is not None:
                    thrs[d * 86400:(d + 1) * 86400] = h
            life = np.zeros(n, np.int8)
            for a_, b_ in lv.get(sym, []):
                life[max(0, int(a_) - sec0):max(0, min(n, int(b_) - sec0 + 1))] = 1
            h = control_hist(last_trade(la), ok, lok, cs, ns, thrs, life)
            if h:
                ctrl.append(dict(sym=sym, **h))
        except Exception as e:                                # noqa: BLE001
            ctrl_err.append([sym, repr(e)])
    json.dump(rows, open(f"{out}/b-rows-{si}.json", "w"))
    json.dump(dict(coins=cov, liq_hours_ok=int(lok.sum() // 3600), hours=n // 3600), open(f"{out}/b-cov-{si}.json", "w"))
    json.dump(dict(edges=RISE_EDGES.tolist(), coins=ctrl, errors=ctrl_err), open(f"{out}/b-ctrl-{si}.json", "w"))
    print("coins", len(cov), "rows", len(rows), flush=True)


# ───────────────────────────── read ─────────────────────────────

def b_tests(rows: list[dict], line: str = "p", key: str | None = None, suffix: str = "", hs: tuple = (60, 300)):
    """the four primary tests {start, end} x {60, 300} s (`hs` / `suffix` = a descriptive variant, e.g. suffix "d1" = the anchor moved 1 s later): per-coin mean effect (coins with >= 3 episodes), sign test, share, median, day view, market-minute view."""
    res = []
    for tag in ("start", "end"):
        for h in hs:
            k = key or f"e{line}{h}{suffix}"
            R = [r for r in rows if r["tag"] == tag and r[k] == r[k]]
            per: dict = {}
            for r in R:
                per.setdefault(r["sym"], []).append(r[k])
            eff = np.array([float(np.mean(v)) for v in per.values() if len(v) >= 3])
            kpos = int((eff > 0).sum())
            p = sign_p(kpos, len(eff)) if len(eff) else float("nan")
            med = float(np.median(eff)) if len(eff) else float("nan")
            dsh = max(kpos / len(eff), 1 - kpos / len(eff)) if len(eff) else float("nan")
            dd: dict = {}
            for r in R:
                dd.setdefault(r["day"], []).append(r[k])
            de = np.array([float(np.mean(v)) for v in dd.values() if len(v) >= 5])
            dsign = 0 if med != med else (1 if med > 0 else -1)
            dsame = int(((de > 0) if dsign > 0 else (de < 0)).sum()) if len(de) else 0
            dp = sign_p(int((de > 0).sum()), len(de)) if len(de) else float("nan")
            mm: dict = {}
            for r in R:
                mm.setdefault(r["minute"], []).append(r[k])
            me = np.array([float(np.mean(v)) for v in mm.values() if len(v) >= 5])
            res.append(dict(tag=tag, h=h, coins=len(eff), share=(kpos / len(eff) if len(eff) else float("nan")), p=p, median=med, same_dir=dsh, days=len(de), days_same=dsame,
                            days_share=(dsame / len(de) if len(de) else float("nan")), day_p=dp, mkt_minutes=len(me), mkt_share=(float((me > 0).mean()) if len(me) else float("nan")),
                            q=[float(x) for x in np.percentile(eff, [10, 25, 50, 75, 90])] if len(eff) else [float("nan")] * 5, episodes=len(R)))
    hp = holm([t["p"] if t["p"] == t["p"] else 1.0 for t in res])
    for t, h in zip(res, hp):
        t["holm"] = h
        t["pass"] = bool(h < 0.05 and t["same_dir"] >= 0.6 and abs(t["median"]) >= 5.0 and t["days"] > 0 and t["days_share"] >= 0.6 and t["day_p"] < 0.05)
    return res


def read(out: str, md: str):
    W = []
    o = W.append
    pos_a = pos_b = False
    if os.path.exists(f"{out}/a-rows.json"):
        rows = json.load(open(f"{out}/a-rows.json"))
        cnt = json.load(open(f"{out}/a-counts.json"))
        o("## (a) Inside our trades — forced-flow events in [anchor − 5 min, anchor − 10 s) before every stop vs trades still open at the same age\n")
        o(f"Trades (union of both lines) {cnt['trades']}; stops {cnt['stops']} (with a hard-stop trigger {cnt['stops_trig']}); trades with a valid 7-day liquidation history (else print clause alone) {cnt['hist_ok']}.\n")
        o("Primary = set 2 (age + adverse excursion at the window start within ± 25 bps; stops with < 5 matched dropped); set 1 (age only) beside. One-sided p exact when Σm < 5. "
          "A positive is an association (priority), not «predicts the stop»; set 2 fixes the window start, not the path inside it.\n")
        o("| event | period | set | window | stops n (of) | of 100 stops N preceded | of 100 matched N | ratio | p (kind) | z | distinct days · groups | collapsed x / m | lead quartiles s · ≥ 60 s | pairs · not evaluable |")
        o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        res = {}
        for e in EVENTS:
            for per in ("2025", "2026"):
                for setno in (2, 1):
                    for w in (10, 60):
                        s = a_stats(rows, e, per, setno, w)
                        res[(e, per, setno, w)] = s
                        if not s["n"]:
                            o(f"| {e} | {per} | {setno} | −{w} s | 0 ({s['all']}) |||||||||")
                            continue
                        lq = "/".join(f"{q:.0f}" for q in s["lead_q"]) + f" · {s['lead60']:.0f} % (n {s['n_ev']})" if s["lead_q"] else "—"
                        o(f"| {e} {NAMES[e]} | {'Aug–Dec 2025' if per == '2025' else 'Jan–13 Nov 2026'} | {setno} | −{w} s | {s['n']} ({s['all']}) | {s['x']:.0f} | {s['m']:.0f} | {s['ratio']:.2f} | "
                          f"{s['p']:.3g} ({s['kind']}) | {s['z']:+.2f} | {s['days']} · {s['groups']} | {s['gx']:.0f} / {s['gm']:.0f} | {lq} | {s['pairs']} · {s['nd']} |")
        pos = [e for e in EVENTS if all(res[(e, p, 2, 10)]["n"] and res[(e, p, 2, 10)]["p"] <= 0.025 and res[(e, p, 2, 10)]["ratio"] >= 1.5 for p in ("2025", "2026"))]
        pos_a = bool(pos)
        o(f"\n(a) positive (set 2, p ≤ 0,025 and ratio ≥ 1,5 in both periods): {', '.join(pos) if pos else 'none'}.\n")
    shards = sorted(f for f in os.listdir(out) if f.startswith("b-rows-"))
    if shards:
        rows = [r for f in shards for r in json.load(open(f"{out}/{f}"))]
        cov = [c for f in sorted(x for x in os.listdir(out) if x.startswith("b-cov-")) for c in json.load(open(f"{out}/{f}"))["coins"]]
        o("\n## (b) Market-wide pilot — long-liquidation clusters, one month (labelled pilot; raw, before costs; + = price down after the anchor)\n")
        st = [r for r in rows if r["tag"] == "start"]
        dc: dict = {}
        for r in st:
            dc[r["day"]] = dc.get(r["day"], 0) + 1
        mx = max(dc.values()) / len(st) if st else 0
        o(f"Coins with tape {len(cov)}; with ≥ 1 readable episode {sum(1 for c in cov if c['episodes_readable'])}; episodes (all / readable) {sum(c['episodes_all'] for c in cov)} / {len(st)}; "
          f"max day share {mx * 100:.1f} % ({max(dc, key=dc.get) if dc else '—'}); coins with a 7-day history for ≥ 1 day {sum(1 for c in cov if c['hist_days'])}.\n")
        mn: dict = {}
        for r in st:
            mn[r["minute"]] = mn.get(r["minute"], 0) + 1
        big = sum(v for v in mn.values() if v >= 5)
        o(f"Market episodes (UTC minutes with ≥ 5 coins starting): {sum(1 for v in mn.values() if v >= 5)}, holding {big} of {len(st)} episodes ({100 * big / len(st) if st else 0:.0f} %).\n")
        for tag in ("start", "end"):
            R = [r for r in rows if r["tag"] == tag]
            dr = 100 * sum(r["qm_drop"] for r in R) / len(R) if R else float("nan")
            o(f"- quasi-mid dropped the anchor ({tag}): {dr:.1f} % of {len(R)}" + (" — **> 30 %: the purest one-sided flushes are missing; read with the last-trade sensitivity below**" if dr > 30 else ""))
        o("")
        pm = [r for r in st if r["n_primary"] > 0]
        o(f"Primary match: {len(pm)} of {len(st)} start anchors matched ({100 * len(pm) / len(st) if st else 0:.0f} %)" + ("" if len(st) and len(pm) / len(st) >= 0.5 else " — **< 50 %: the read covers the mild " + f"{100 * len(pm) / len(st) if st else 0:.0f} % only; nothing is claimed for the rest**"))
        a1 = sorted([abs(r["r1"]) for r in st if r["r1"] == r["r1"]])
        if a1:
            q1, q2 = a1[len(a1) // 3], a1[2 * len(a1) // 3]
            for nm, f in (("lowest third |prior 1-min move|", lambda r: abs(r["r1"]) <= q1), ("middle third", lambda r: q1 < abs(r["r1"]) <= q2), ("highest third", lambda r: abs(r["r1"]) > q2)):
                g = [r for r in st if r["r1"] == r["r1"] and f(r)]
                o(f"  - {nm}: {sum(1 for r in g if r['n_primary'] > 0)} of {len(g)} matched")
        sets = [("all days", rows)]
        if mx > 0.25:
            sets.append((f"without {max(dc, key=dc.get)}", [r for r in rows if r["day"] != max(dc, key=dc.get)]))
        prim = None
        for label, R in sets:
            for line, nm, key in (("p", "primary (prior return + volatility)", None), ("v", "second line (volatility only)", None), ("p", "sensitivity: last trade price", "lt")):
                if label != "all days" and key:
                    continue
                res = b_tests(R, line, None) if not key else b_tests([dict(r, **{f"elt{h}": r[f"lt{h}"] for h in (60, 300)}) for r in R], "lt", None)
                o(f"\n### {label} — {nm}\n")
                o("| t | h | coins (≥ 3 ep.) | share > 0 | sign p | Holm p (4) | median bps | per-coin 10 / 25 / 50 / 75 / 90 % | days (≥ 5 ep.) · same dir · day p | market minutes (≥ 5 coins) share > 0 | episodes | pass |")
                o("|---|---|---|---|---|---|---|---|---|---|---|---|")
                for t in res:
                    o(f"| {t['tag']} | {t['h']} s | {t['coins']} | {100 * t['share']:.0f} % | {t['p']:.3g} | {t['holm']:.3g} | {t['median']:+.1f} | " + " / ".join(f"{x:+.1f}" for x in t["q"]) +
                      f" | {t['days']} · {100 * t['days_share']:.0f} % · {t['day_p']:.3g} | {t['mkt_minutes']} · {100 * t['mkt_share']:.0f} % | {t['episodes']} | {'yes' if t['pass'] else 'no'} |")
                if label == "all days" and line == "p" and not key:
                    prim = res
        if rows and "ep60d1" in rows[0]:
            o("\n### Forward clock — the anchor moved 1 s later (old regime: E ≈ T; forward data publish a print at E = T + 1.0 s median; horizons ≤ 15 s carry it) — descriptive, primary line, all days\n")
            o("| t | h | anchor | coins (≥ 3 ep.) | share > 0 | sign p (raw) | median bps |")
            o("|---|---|---|---|---|---|---|")
            for h in (5, 15, 60, 300):
                for tag in ("start", "end"):
                    for lab, sfx in (("detection", ""), ("detection + 1 s", "d1")):
                        t = next(x for x in b_tests(rows, "p", None, sfx, (h,)) if x["tag"] == tag)
                        o(f"| {tag} | {h} s | {lab} | {t['coins']} | {100 * t['share']:.0f} % | {t['p']:.3g} | {t['median']:+.1f} |")
        pos_b = bool(prim and any(t["pass"] for t in prim))
        passed = ", ".join("%s %s s" % (t["tag"], t["h"]) for t in (prim or []) if t["pass"])
        o("\n(b) primary: %s.\n" % ("the pre-registered rule fired — " + passed + " (a difference against the matched quiet moments, not a reaction of the price: see the decision line)" if pos_b else "not shown"))
    o("\n## Decision (PS-1353 §3 as amended, PS-1354 §8)\n")
    ran_a, ran_b = os.path.exists(f"{out}/a-rows.json"), bool(shards)
    la = "not run" if not ran_a else ("positive" if pos_a else "не ясно — the test could not decide: the event touches 11 of 616 trades and 4 of 42 stops; ceiling ≤ 0,3 pp a month (bound 0,6) against 0,7–1,8 pp of the next rung; STOPPED (Chronicle L-900), no re-read, no price-alone control; the tables above are the record of what was run (power per cell and whole-life window in `s1b-a-life.md`)")
    lb = "not run" if not ran_b else ("не ясно — the rule fired, the difference sits in a control selected with look-ahead (`control_grid` drops a quiet moment when a liquidation print follows within 5 min, so its forward return is biased up); the raw event return is ≈ 0 on the matched mild share; no priority from (b)" if pos_b else "not shown as defined (one definition, one month; variants listed in the card)")
    o(f"(a) {la}; (b) {lb} → "
      + ("priority for stages 2–4 (the positive part names the event)." if pos_a else
         ("**not shown at this resolution — not a closure**" if (ran_a and ran_b) else "**no verdict until both parts have run**")
         + " (one definition, 1-s bars, ≤ 1 print per second, no mark price). The result and the false-minus list (prereg-1b.md §3) go to the coordinator.") + "\n")
    open(md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    cmd, args = sys.argv[1], sys.argv[2:]

    def opt(name, default=None):
        return args[args.index(name) + 1] if name in args else default
    if cmd == "abuild":
        wl = opt("--windows")
        main_abuild(args[0], args[1], opt("--shard", "0/1"), wl.split(",") if wl else None)
    elif cmd == "aread":
        main_aread(args[0])
    elif cmd == "b":
        main_b(args[0], opt("--month", "2025-11"), opt("--shard", "0/1"), opt("--lives"))
    elif cmd == "read":
        read(args[0], args[1])
