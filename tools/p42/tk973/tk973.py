#!/usr/bin/env python3
"""TK-973 (H-362): «guaranteed 0,3 %» on big breaks — taker entry after the break sweep, maker limit exit +T (fill only THROUGH the
tick-rounded limit, after the limit exists), market stop −S, time stop H; funding paid on held stamps. Prereg + amendments (critic FIX
F1–F10, N1–N6, before reading the grid) = kb/task/TK-973.md.

  python3 tk973.py rankpit <out.csv>                     point-in-time turnover rank: month M ← quote volume of the previous 90 days (m42, all USDT coins)
  python3 tk973.py events <SYM> <lvdir> <out_dir>        events + features + cell outcomes (+ placebo pool) of one coin → <out_dir>/<SYM>.npz

Prices are int e8 (tick store and m42 share the aggTrades source). Directions in «q» space: q = d·p, favourable = higher q.
Variants (tick era): E0 = break print (upper bound, old rule) · E5 = the worse of (worst print within 5 ms, first print with our side as
aggressor after 5 ms; side = the bm bit of the tick store) — MAIN ·
E5s = E5 with stop / time exits at the worst print of the next 250 ms · E50 / E250 = worst within 50 / 250 ms · FADE = the opposite side,
maker limit resting 1 tick beyond the broken level (fills on a print 1 tick through it), maker take.
Storage: net bps ×10 int16 (clipped ±3000 bps), kind int8, exit offset s int16.
"""
import datetime as dt
import os
import struct
import sys

import numpy as np
import numba

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42 as B  # noqa: E402

TICKS = os.environ.get("TK973_TICKS", "/data/p42-tk599/tick-store")
M42 = os.environ.get("TK973_M42", "/data/bars/m42")
D = 1440
DAY_MS = 86_400_000
LOAD0 = dt.date(2024, 12, 12)           # m42 start: warm-up of the long windows
BAR0 = dt.date(2025, 1, 1)              # events from here
TICK0, TICK1 = dt.date.fromisoformat(os.environ.get("TK973_TICK0", "2025-12-12")), dt.date(2026, 12, 7)   # tick era, inclusive
TICKS25 = os.environ.get("TK973_TICKS25", "/data/tk973/ticks25")       # v3: 2025 days from the downloaded aggTrades (dl25.py)
END = TICK1
FX_T0 = dt.date(2026, 11, 5)
TS = [5, 10, 20, 30, 40, 50]
SS = [20, 30, 40, 50, 60, 80, 100]
HS = [1, 5, 15, 60]
CELLS = [(t, s, h) for h in HS for t in TS for s in SS]
SUB = [(t, s, h) for h in (15, 60) for t in (10, 30) for s in (50, 100)]      # cells stored for the side variants
FEE_TAKER, FEE_MAKER = 5.0, 2.0
HZ_MS = [1_000, 5_000, 15_000, 30_000, 60_000, 300_000, 900_000, 1_800_000, 3_600_000]
NS = [1, 2, 4, 12, 24, 72, 168, 720]
DEFS = [f"H{n}" for n in NS] + ["HALL", "L30", "H72p12"]
if os.environ.get("TK973_DEFS"):          # v3: only these definitions
    DEFS = os.environ["TK973_DEFS"].split(",")
VARS = ["E0", "E5", "E5s", "E50", "E250", "FADE"]
F_PX_INEXACT = 1
EXIT_TAKE, EXIT_STOP, EXIT_TIME = 1, 2, 3
POOL_PER_BUCKET = 40
HMAX_MS = max(HS) * 60_000
ROUND = {"BTCUSDT": 1000 * 10**8, "ETHUSDT": 100 * 10**8}


def aday(d):
    return (d - dt.date(1970, 1, 1)).days


# ---------------------------------------------------------------- data

def load_bars(sym, d0=LOAD0, d1=END):
    """→ (m0 abs minute of d0, o, h, l, c, qv, ok, fund) over d0…d1; fund = (abs ms, rate) ascending; missing days ok = False."""
    b, days, fund = B.read_store(f"{M42}/{sym}.m42")
    a0, a1 = aday(d0), aday(d1)
    n = (a1 - a0 + 1) * D
    cols = np.zeros((5, n), np.int64)
    ok = np.zeros(n, bool)
    for d, off, ln in days:
        if a0 <= d <= a1:
            k = (d - a0) * D
            cols[:, k:k + D] = B.decode_day(b[off:off + ln])
            ok[k:k + D] = True
    fr = {m: r / 1e8 for m, r, _ in fund}
    fx = os.environ.get("TK973_FX", "/data/tk973/fx-cache") + f"/{sym}.b42"
    if os.path.exists(fx):       # m42 ends 24.11.2026: later days from the forward bot's full minute cache (grid start FX_T0)
        nf, fc, ff = B.load_full(fx)
        f0 = aday(FX_T0) * D - a0 * D
        for k in range(0, nf, D):
            j = f0 + k
            if 0 <= j and j + D <= n and not ok[j:j + D].any() and (fc[1, k:k + D] > 0).any():
                cols[:, j:j + D] = fc[:, k:k + D]
                ok[j:j + D] = True
        for m, r, _ in ff:
            fr.setdefault(aday(FX_T0) * D + m, r / 1e8)
    ok &= cols[1] > 0
    fm = np.array(sorted(fr), np.int64)
    fund = (fm * 60_000, np.array([fr[m] for m in fm]))
    return a0 * D, cols[0], cols[1], cols[2], cols[3], cols[4], ok, fund


@numba.njit(cache=True)
def _decode(raw, n, day_base):
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    sd = np.empty(n, np.int8)       # aggressor: +1 buyer is taker (bm = 0), −1 seller is taker (bm = 1)
    m = raw.shape[0]
    if m < 16:
        return t, p, sd, np.int64(0), False
    px = np.int64(0)
    g = np.int64(0)
    for j in range(8):
        px |= np.int64(raw[j]) << np.int64(8 * j)
        g |= np.int64(raw[8 + j]) << np.int64(8 * j)
    i = 16
    off = np.int64(0)
    for k in range(n):
        z = np.uint64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return t, p, sd, g, False
            c = raw[i]
            i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        d = np.int64(z >> np.uint64(1)) ^ -np.int64(z & np.uint64(1))
        px += d * g
        w = np.uint64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return t, p, sd, g, False
            c = raw[i]
            i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        t[k] = day_base + off
        p[k] = px
        sd[k] = -1 if (w & np.uint64(1)) else 1
    return t, p, sd, g, i == m


class Ticks:
    """Day cache of (t ms, p e8, tick = GCD of the day's price steps) from the tick store (format v2, src/breakout/store.rs)."""

    def __init__(self, sym, keep=3):
        self.sym, self.keep, self.c = sym, keep, {}
        self.bad = 0

    def day(self, a):
        if a in self.c:
            return self.c[a]
        if len(self.c) >= self.keep:
            self.c.pop(min(self.c))
        v = self._read(a)
        self.c[a] = v
        return v

    def _read(self, a):
        import pyarrow as pa
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=a)).isoformat()
        path = f"{TICKS}/{self.sym}/{self.sym}-{date}.tk"
        try:
            with open(path, "rb") as f:
                head = f.read(96)
                if len(head) < 96 or head[:4] != b"TK42":
                    self.bad += 1
                    return None
                ver, _, _, _, n = struct.unpack_from("<IQqII", head, 4)
                raw_a, comp_a, flags = struct.unpack_from("<III", head, 64)
                if ver != 2 or flags & F_PX_INEXACT:
                    self.bad += 1
                    return None
                body = f.read(comp_a)
            raw = np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8)
            t, p, sd, g, ok = _decode(raw, n, a * DAY_MS)
            if not ok or g <= 0:
                self.bad += 1
                return None
            return t, p, sd, int(g)
        except FileNotFoundError:
            p25 = f"{TICKS25}/{self.sym}/{self.sym}-{date}.npz"
            if os.path.exists(p25):
                import dl25
                return dl25.load25(p25)
            return None

    def span(self, t0, t1):
        """Prints with t0 ≤ t < t1 → (t, p, aggressor side, tick) or None if a needed day is missing."""
        a0, a1 = t0 // DAY_MS, (t1 - 1) // DAY_MS
        ts, ps, ss, g = [], [], [], 0
        for a in range(a0, a1 + 1):
            v = self.day(a)
            if v is None:
                return None
            t, p, sd, gg = v
            g = max(g, gg)
            i, j = np.searchsorted(t, t0, "left"), np.searchsorted(t, t1, "left")
            ts.append(t[i:j])
            ps.append(p[i:j])
            ss.append(sd[i:j])
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(ss), g


# ---------------------------------------------------------------- events

def roll_extreme(h, l, ok, w):
    import pandas as pd
    hs = pd.Series(np.where(ok, h, np.nan).astype(float))
    ls = pd.Series(np.where(ok, l, np.nan).astype(float))
    need = int(0.9 * w)
    return (hs.rolling(w, min_periods=need).max().shift(1).to_numpy(), ls.rolling(w, min_periods=need).min().shift(1).to_numpy())


def hn_events(h, l, ok, w, cool, e0):
    """→ [(minute index, dir, thr)] of the w-minute high / low break (cooldown `cool` minutes per direction), minutes ≥ e0.
    w = None → the all-history extreme (from the load start, ≥ 30 days of history)."""
    if w is None:
        hh = np.maximum.accumulate(np.where(ok, h, 0)).astype(float)
        ll = np.minimum.accumulate(np.where(ok, l, np.iinfo(np.int64).max)).astype(float)
        hi = np.r_[np.nan, hh[:-1]]
        lo = np.r_[np.nan, ll[:-1]]
        hi[:30 * D] = np.nan
        lo[:30 * D] = np.nan
    else:
        hi, lo = roll_extreme(h, l, ok, w)
    out = []
    for dr, cand, thr in ((1, ok & (h > np.nan_to_num(hi, nan=np.inf)), hi), (-1, ok & (l < np.nan_to_num(lo, nan=-np.inf)), lo)):
        last = -10**9
        for m in np.nonzero(cand)[0]:
            if m >= e0 and m - last >= cool:
                out.append((int(m), dr, int(thr[m])))
                last = m
            elif m - last < cool:
                pass
    return out


def hn_features(h, l, ok, m, dr, thr, w):
    """Age (minutes since the bar that set the broken extreme) and touches (other bars within 10 bps of it) inside the window."""
    a = max(0, m - (w if w else m))
    seg = (h[a:m] if dr == 1 else l[a:m]).astype(float)
    okk = ok[a:m]
    if not okk.any():
        return np.nan, np.nan
    seg = np.where(okk, seg, np.nan)
    hit = np.nonzero(seg == thr)[0]
    age = m - (a + hit[-1]) if len(hit) else np.nan
    near = (seg >= thr * (1 - 1e-3)) if dr == 1 else (seg <= thr * (1 + 1e-3))
    return age, max(int(np.nansum(near)) - 1, 0)


def l30_events(lvdir, sym, m0, h, l, ok):
    """Levels of the P-42 detector (levels-dump per window, owned days) → [(minute index, dir, px, born index)] first pierce per level.
    `born` = the first minute after the close of the bar that gave the N-th bounce (src/breakout/levels.rs `Level::born`)."""
    import csv
    sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
    import nested as N
    wins = [(w, t0, lo, hi) for w, t0, lo, hi in N.W25 + N.W26 if w != "fwd"] + [("fx", None, "2026-11-25", END.isoformat())]
    out = []
    for w, t0, lo, hi in wins:
        if t0 is None:
            t0 = open(f"{lvdir}/{w}.t0").read().strip()
        for side, dr in (("long", 1), ("short", -1)):
            p = f"{lvdir}/{w}-{side}.csv"
            if not os.path.exists(p):
                continue
            base = aday(dt.date.fromisoformat(t0)) * D - m0
            olo = aday(dt.date.fromisoformat(lo)) * D - m0
            ohi = (aday(dt.date.fromisoformat(hi)) + 1) * D - m0
            lv = {}
            for r in csv.DictReader(open(p)):
                if r["sym"] != sym:
                    continue
                lv.setdefault(r["lv"], []).append((int(r["born"]), int(r["end"]), int(r["from"]), abs(int(r["px_e8"]))))
            for segs in lv.values():
                segs.sort(key=lambda x: x[2])
                born, end = segs[0][0], segs[0][1]
                a = max(base + born, olo, 0)
                e = min(base + end if end < 4_000_000_000 else 10**12, ohi, len(h))
                for k, (_, _, fr, px) in enumerate(segs):
                    sa = max(a, base + fr)
                    se = min(e, base + segs[k + 1][2]) if k + 1 < len(segs) else e
                    if sa >= se:
                        continue
                    hit = (h[sa:se] > px) if dr == 1 else (l[sa:se] < px)
                    hit &= ok[sa:se]
                    if hit.any():
                        out.append((int(sa + np.argmax(hit)), dr, px, base + born))
                        break
    return out


# ---------------------------------------------------------------- outcome kernels

@numba.njit(cache=True)
def cells_kernel(tt, q, ag, j0, jt, t_e, qe, e, tick, Ts, Ss, Hs, fee_take, fee_oth, w250, out):
    """Prints tt / q (q = d·p) of the path; stop / time from index j0, take from jt (limit exists). Fills: take at the tick-rounded limit
    on a print ≥ limit + 1 tick; stop: triggered by the first print ≤ stop, filled at the first exit-side taker print (ag = −1) from
    there (w250: the worst print of the next 250 ms); time: the first exit-side taker print at / after t_e + H (w250: worst of the
    next 250 ms). ag = aggressor side × d (+1 our entry side, −1 our exit side). out[c] = (kind, net bps, exit ms)."""
    n = tt.shape[0]
    ns = max(n - j0, 0)
    nt = max(n - jt, 0)
    cmin = np.empty(ns, np.int64)
    cmax = np.empty(nt, np.int64)
    for i in range(ns):
        v = q[j0 + i]
        cmin[i] = v if i == 0 or v < cmin[i - 1] else cmin[i - 1]
    for i in range(nt):
        v = q[jt + i]
        cmax[i] = v if i == 0 or v > cmax[i - 1] else cmax[i - 1]
    negmin = -cmin
    for c in range(Ts.shape[0]):
        T, S, H = Ts[c], Ss[c], Hs[c]
        ql = qe + e * T / 1e4
        qlr = np.int64(np.ceil(ql / tick)) * tick
        qs = qe - e * S / 1e4
        th = t_e + H * 60_000
        kH = np.searchsorted(tt, th)            # first print at / after the time stop
        kt = jt + np.searchsorted(cmax, qlr + tick) if nt > 0 else n
        ks = j0 + np.searchsorted(negmin, -qs) if ns > 0 else n
        if kt < kH and kt < ks and kt < n:
            out[c, 0] = 1
            out[c, 1] = (qlr - qe) / e * 1e4 - fee_take
            out[c, 2] = tt[kt]
        elif ks < kH and ks < n:
            k = ks
            while k < n - 1 and ag[k] != -1:
                k += 1
            v = q[k]
            if w250:
                k = ks
                while k < n and tt[k] <= tt[ks] + 250:
                    if q[k] < v:
                        v = q[k]
                    k += 1
            out[c, 0] = 2
            out[c, 1] = (v - qe) / e * 1e4 - fee_oth
            out[c, 2] = tt[ks]
        else:
            k = max(kH, j0)
            while k < n - 1 and ag[k] != -1:
                k += 1
            if k >= n:
                k = n - 1
            v = q[k]
            if w250:
                k2 = kH
                while k2 < n and tt[k2] <= th + 250:
                    if q[k2] < v:
                        v = q[k2]
                    k2 += 1
            out[c, 0] = 3
            out[c, 1] = (v - qe) / e * 1e4 - fee_oth
            out[c, 2] = th


@numba.njit(cache=True)
def bar_kernel(fav, adv, ro, Ts, Ss, Hs, fee_take, fee_oth, out):
    """Bar rule (prereg): fav / adv / ro = favourable extreme / adverse extreme / open per minute (bps; adv[0] = close of the break
    minute). Take if fav > T; stop if adv ≤ −S (fill min(−S, open) after minute 0); both in a minute → stop; time = open of minute H."""
    for c in range(Ts.shape[0]):
        T, S, H = Ts[c], Ss[c], Hs[c]
        done = False
        for k in range(H):
            if adv[k] <= -S:
                f = -S if k == 0 else min(-S, ro[k])
                out[c, 0] = 2
                out[c, 1] = f - fee_oth
                out[c, 2] = k
                done = True
                break
            if fav[k] > T:
                out[c, 0] = 1
                out[c, 1] = T - fee_take
                out[c, 2] = k
                done = True
                break
        if not done:
            out[c, 0] = 3
            out[c, 1] = ro[H] - fee_oth
            out[c, 2] = H


CT = np.array([c[0] for c in CELLS], np.float64)
CS = np.array([c[1] for c in CELLS], np.float64)
CH = np.array([c[2] for c in CELLS], np.int64)
ST = np.array([c[0] for c in SUB], np.float64)
SS_ = np.array([c[1] for c in SUB], np.float64)
SH = np.array([c[2] for c in SUB], np.int64)


def funding_cost(fund, d, t_e, ex):
    """bps paid by side d for every funding stamp in (t_e, ex]: positive rate → longs pay."""
    ft, fr = fund
    if len(ft) == 0:
        return np.zeros_like(ex)
    cs = np.r_[0.0, np.cumsum(fr)]
    a = np.searchsorted(ft, t_e, "right")
    b = np.searchsorted(ft, ex, "right")
    return d * (cs[b] - cs[a]) * 1e4


def pack(res, t_e, fund, d):
    """float (C, 3) → (net ×10 int16, kind int8, exit offset s int16), funding applied."""
    net = res[:, 1] - funding_cost(fund, d, t_e, res[:, 2])
    return (np.clip(np.round(net * 10), -30000, 30000).astype(np.int16), res[:, 0].astype(np.int8),
            np.clip(np.round((res[:, 2] - t_e) / 1000), -1, 32000).astype(np.int16))


def tick_variant(t, p, ag0, tick, i_b, d, lat, w250, cells):
    """lat 0 → entry at the break print (upper bound, old rule). lat > 0 → entry at the worse of (the worst print in [t_b, t_b + lat],
    the first print with our side as aggressor at t ≥ t_b + lat) — the stop-market is queued behind the sweep (critic F2)."""
    Tc, Sc, Hc = cells
    t_b = t[i_b]
    ag = (ag0 * d).astype(np.int8)
    if lat == 0:
        e, t_e, j0 = p[i_b], t_b, i_b + 1
        jt = j0
    else:
        j = np.searchsorted(t, t_b + lat, "left")
        k = j + np.nonzero(ag[j:] == 1)[0][:1]
        if len(k) == 0:
            return None
        k = int(k[0])
        w = p[i_b:max(j, i_b + 1)]
        worst = w.max() if d == 1 else w.min()
        e = max(worst, p[k]) if d == 1 else min(worst, p[k])
        t_e = t[k]
        j0 = k + 1
        jt = np.searchsorted(t, t_e + 5, "right")
    if t[-1] < t_e + HMAX_MS - 60_000:
        return None
    out = np.zeros((len(Tc), 3))
    cells_kernel(t, p * d, ag, j0, jt, t_e, float(e * d), float(e), tick, Tc, Sc, Hc, FEE_TAKER + FEE_MAKER, 2 * FEE_TAKER, w250, out)
    return out, t_e, e, j0


def fade_variant(t, p, ag0, tick, i_b, d, thr):
    """Fade: side −d, maker limit at thr + d·tick (1 tick beyond the broken level), filled on the first print ≥ 1 tick through it."""
    lim = thr + d * tick
    thru = (p >= lim + tick) if d == 1 else (p <= lim - tick)
    k = np.nonzero(thru[i_b:])[0]
    if len(k) == 0:
        return None
    i_f = i_b + k[0]
    t_e = t[i_f]
    if t[-1] < t_e + HMAX_MS - 60_000:
        return None
    fd = -d
    out = np.zeros((len(CT), 3))
    jt = np.searchsorted(t, t_e + 5, "right")
    cells_kernel(t, p * fd, (ag0 * fd).astype(np.int8), i_f + 1, jt, t_e, float(lim * fd), float(lim), tick, CT, CS, CH,
                 2 * FEE_MAKER, FEE_MAKER + FEE_TAKER, False, out)
    return out, t_e


RT_OFF = [0, 10]          # maker retest entry: bps back inside the broken level (0 = at the level)
RT_WAIT_MS = 15 * 60_000


def retest_variant(t, p, ag0, tick, i_b, d, thr, off):
    """Maker entry WITH the break (coordinator 09.12): after the break print + 5 ms a limit on side d rests at the broken level moved
    `off` bps back inside (tick-rounded inside); filled on the first print ≥ 1 tick through it within 15 min, else no trade.
    Take = maker, stop / time = taker → fees 2·maker / maker + taker."""
    lim = thr * (1 - d * off / 1e4)
    lim = (int(np.floor(lim / tick)) * tick) if d == 1 else (int(np.ceil(lim / tick)) * tick)
    j = np.searchsorted(t, t[i_b] + 5, "right")
    jw = np.searchsorted(t, t[i_b] + RT_WAIT_MS, "right")
    thru = (p[j:jw] <= lim - tick) if d == 1 else (p[j:jw] >= lim + tick)
    k = np.nonzero(thru)[0]
    if len(k) == 0:
        return None
    i_f = j + int(k[0])
    t_e = t[i_f]
    if t[-1] < t_e + HMAX_MS - 60_000:
        return None
    out = np.zeros((len(CT), 3))
    jt = np.searchsorted(t, t_e + 5, "right")
    cells_kernel(t, p * d, (ag0 * d).astype(np.int8), i_f + 1, jt, t_e, float(lim * d), float(lim), tick, CT, CS, CH,
                 2 * FEE_MAKER, FEE_MAKER + FEE_TAKER, False, out)
    return out, t_e


def mfe_mae(t, p, j0, t_e, e, d):
    hz = np.full((len(HZ_MS), 2), np.nan)
    r = (p[j0:] / e - 1.0) * 1e4 * d
    tt = t[j0:]
    if len(r) == 0:
        return hz
    cmax = np.maximum.accumulate(r)
    cmin = np.minimum.accumulate(r)
    for k, hm in enumerate(HZ_MS):
        q = np.searchsorted(tt, t_e + hm, "left") - 1
        if q >= 0:
            hz[k] = cmax[q], cmin[q]
    return hz


def bar_path(m, dr, e, o, h, l, c, ok):
    hmax = max(HS)
    seg = slice(m, m + hmax + 1)
    if m + hmax + 1 > len(h) or not ok[seg].all():
        return None
    f = lambda x: (x[seg] / e - 1.0) * 1e4 * dr  # noqa: E731
    fav = f(h) if dr == 1 else f(l)
    adv = (f(l) if dr == 1 else f(h)).copy()
    adv[0] = f(c)[0]
    out = np.zeros((len(CT), 3))
    bar_kernel(fav, adv, f(o), CT, CS, CH, FEE_TAKER + FEE_MAKER, 2 * FEE_TAKER, out)
    return out


def realized_vol(c, ok):
    import pandas as pd
    r = pd.Series(np.where(ok, np.log(np.where(c > 0, c, 1)), np.nan)).diff()
    return r.rolling(60, min_periods=50).std().shift(1).to_numpy()


def cmd_events(sym, lvdir, out):
    m0, o, h, l, c, qv, ok, fund = load_bars(sym)
    tk = Ticks(sym)
    e0 = (aday(BAR0) * D) - m0
    vol = realized_vol(c, ok)
    t_tick0 = aday(TICK0) * DAY_MS
    tick_lo, tick_hi = aday(TICK0) * D - m0, (aday(TICK1) + 1) * D - m0
    vv = vol[tick_lo:tick_hi]
    terc = np.nanquantile(vv, [1 / 3, 2 / 3]) if np.isfinite(vv).any() else np.array([np.inf, np.inf])
    rp = os.environ.get("TK973_RANK", "/data/tk973/rankpit.csv")
    pit = None                  # critic F7: only the months in which the coin is inside the point-in-time top-50 (pooled lines use no other)
    if os.path.exists(rp):
        import csv
        pit = {r["month"] for r in csv.DictReader(open(rp)) if r["sym"] == sym and int(r["rank"]) <= 50}
    mon_of = lambda mm: str(np.datetime64(int(m0 + mm) * 60, "s").astype("datetime64[M]"))  # noqa: E731
    raw = {}
    for n_h in NS:
        if f"H{n_h}" in DEFS:
            raw[f"H{n_h}"] = [(m, dr, thr, n_h * 60) for m, dr, thr in hn_events(h, l, ok, 60 * n_h, 60 * n_h, e0)]
    if "H72p12" in DEFS:       # v3: 72-hour break with a 12-hour pause per direction
        raw["H72p12"] = [(m, dr, thr, 72 * 60) for m, dr, thr in hn_events(h, l, ok, 72 * 60, 12 * 60, e0)]
    if "HALL" in DEFS:
        raw["HALL"] = [(m, dr, thr, None) for m, dr, thr in hn_events(h, l, ok, None, D, e0)]
    if "L30" in DEFS:
        raw["L30"] = [(m, dr, px, -born) for m, dr, px, born in l30_events(lvdir, sym, m0, h, l, ok)]
    hi72, lo72 = roll_extreme(h, l, ok, 72 * 60)
    cols = {k: [] for k in ("def", "dir", "era", "t_b", "e5", "thr", "tick", "age", "touch", "hour", "wday", "vol", "terc", "fund10", "round", "in72")}
    R_bar, R_main, R_fade, R_sub, HZ = [], [], [], [], []
    R_rt = []
    NONE = (np.full(len(CT), -32768, np.int16), np.zeros(len(CT), np.int8), np.zeros(len(CT), np.int16))
    lost = {}
    busy_minutes = {1: set(), -1: set()}

    def lose(k):
        lost[k] = lost.get(k, 0) + 1
    for dname in DEFS:
        evs = sorted(raw[dname])
        busy = {1: -1, -1: -1}
        di = DEFS.index(dname)
        for m, dr, thr, w in evs:
            tmin = (m0 + m) * 60_000
            if pit is not None and mon_of(m) not in pit:
                lose(dname + "_pit")
                continue
            if tmin < busy[dr]:
                lose(dname + "_busy")
                continue
            for k in range(-5, 6):
                busy_minutes[dr].add(m + k)
            eb = max(o[m], thr) if dr == 1 else min(o[m], thr)
            bres = bar_path(m, dr, eb, o, h, l, c, ok)
            if bres is None:
                lose(dname + "_bar")
                continue
            era = 0
            main = fade = None
            sub = np.full((4, len(SUB), 3), np.nan)
            hz = np.full((len(HZ_MS), 2), np.nan)
            tick = 0
            t_b = tmin
            e5 = eb
            if tmin >= t_tick0:
                v = tk.span(tmin, tmin + 60_000 + RT_WAIT_MS + HMAX_MS + 5_000)
                if v is None:
                    lose(dname + "_tick")
                    continue
                t, p, ag0, tick = v
                j = np.nonzero((p > thr) if dr == 1 else (p < thr))[0]
                if len(j) == 0 or t[j[0]] >= tmin + 60_000:
                    lose(dname + "_tick")
                    continue
                i_b = int(j[0])
                a = tick_variant(t, p, ag0, tick, i_b, dr, 5, False, (CT, CS, CH))
                if a is None:
                    lose(dname + "_path")
                    continue
                main, t_e, e5, j0 = a
                hz = mfe_mae(t, p, j0, t_e, e5, dr)
                sub_te = [0, 0, 0, 0]
                for vi, (lat, w250) in enumerate(((0, False), (5, True), (50, False), (250, False))):
                    s_ = tick_variant(t, p, ag0, tick, i_b, dr, lat, w250, (ST, SS_, SH))
                    if s_ is not None:
                        sub[vi] = s_[0]
                        sub_te[vi] = s_[1]
                fv = fade_variant(t, p, ag0, tick, i_b, dr, thr)
                fade = fv
                rts = [retest_variant(t, p, ag0, tick, i_b, dr, thr, off) for off in RT_OFF]
                t_b = int(t[i_b])
                era = 1
            # pack
            t_ref = t_b
            pb = pack(np.c_[bres[:, :2], t_ref + bres[:, 2] * 60_000], t_ref, fund, dr)
            R_bar.append(pb)
            if main is not None:
                R_main.append(pack(main, t_e, fund, dr))
                R_fade.append(pack(fade[0], fade[1], fund, -dr) if fade is not None else NONE)
                R_rt.append([pack(r[0], r[1], fund, dr) if r is not None else NONE for r in rts])
                sp = []
                for vi in range(4):
                    if np.isnan(sub[vi, 0, 0]):
                        sp.append((np.full(len(SUB), -32768, np.int16), np.zeros(len(SUB), np.int8), np.zeros(len(SUB), np.int16)))
                    else:
                        sp.append(pack(sub[vi], sub_te[vi], fund, dr))
                R_sub.append(sp)
            else:
                R_main.append(None)
                R_fade.append(None)
                R_sub.append(None)
            HZ.append(hz)
            ex = t_ref + int(np.nanmax(bres[:, 2])) * 60_000
            busy[dr] = ex if dname == "L30" else tmin
            if w is not None and w < 0:
                age, touch = m + w, np.nan       # L30: minutes since the level was born
            else:
                age, touch = hn_features(h, l, ok, m, dr, thr, w)
            when = dt.datetime.fromtimestamp(t_b / 1000, dt.timezone.utc)
            fs = fund[0]
            k = np.searchsorted(fs, t_b)
            near = min([abs(t_b - fs[x]) for x in (k - 1, k) if 0 <= x < len(fs)] or [10**12]) <= 600_000
            rd = ROUND.get(sym)
            rnd = bool(rd and (thr // rd) != ((thr + dr * max(1, thr // 1000)) // rd)) if rd else False
            if rd:
                lo_, hi_ = sorted((thr, e5))
                rnd = (hi_ // rd) > ((lo_ - 1) // rd) or abs(thr - round(thr / rd) * rd) <= thr * 1e-3
            vt = vol[m]
            for k_, v_ in (("def", di), ("dir", dr), ("era", era), ("t_b", t_b), ("e5", e5), ("thr", thr), ("tick", tick), ("age", age),
                           ("touch", touch), ("hour", when.hour), ("wday", when.weekday()), ("vol", vt),
                           ("terc", -1 if not np.isfinite(vt) else int(np.searchsorted(terc, vt))), ("fund10", int(near)), ("round", int(rnd)),
                           ("in72", int(bool(h[m] > hi72[m]) if dr == 1 else bool(l[m] < lo72[m])))):
                cols[k_].append(v_)
    # placebo pool (tick era): minutes not within ± 5 min of any break of that direction, matched later by (dir, hour, vol tercile)
    rng = np.random.default_rng(973)
    pool = {k: [] for k in ("dir", "hour", "terc", "t_b")}
    P_main = []
    mins = np.arange(tick_lo, min(tick_hi, len(h)) - max(HS) - 2)
    mins = mins[ok[mins]]
    if pit is not None:
        mm = (m0 + mins).astype("datetime64[m]").astype("datetime64[M]").astype(str)
        mins = mins[np.isin(mm, sorted(pit))]
    hours = ((m0 + mins) // 60) % 24
    tcs = np.where(np.isfinite(vol[mins]), np.searchsorted(terc, np.nan_to_num(vol[mins], nan=0.0)), -1)
    picks = []
    for dr in (1, -1):
        free = np.array([x not in busy_minutes[dr] for x in mins], dtype=bool)
        for hr in range(24):
            for tc in range(3):
                cand = mins[free & (hours == hr) & (tcs == tc)]
                if len(cand) == 0:
                    continue
                for m in rng.choice(cand, size=min(POOL_PER_BUCKET, len(cand)), replace=False):
                    picks.append((int(m), dr, hr, tc))
    for m, dr, hr, tc in sorted(picks):          # time order: each tick day is decoded once
        tmin = (m0 + m) * 60_000
        v = tk.span(tmin, tmin + 60_000 + HMAX_MS + 5_000)
        if v is None or len(v[0]) == 0:
            continue
        t, p, ag0, tick = v
        a = tick_variant(t, p, ag0, tick, 0, dr, 5, False, (CT, CS, CH))
        if a is None:
            continue
        P_main.append(pack(a[0], a[1], fund, dr))
        for k_, v_ in (("dir", dr), ("hour", hr), ("terc", tc), ("t_b", int(t[0]))):
            pool[k_].append(v_)
    n = len(cols["def"])
    has = np.array([r is not None for r in R_main])
    stack = lambda L, i: np.stack([x[i] for x in L]) if L else np.zeros((0, len(CT)))  # noqa: E731
    RM = [r for r in R_main if r is not None]
    RF = [r for r in R_fade if r is not None]
    RS = [r for r in R_sub if r is not None]
    np.savez_compressed(
        f"{out}/{sym}.npz", defs=np.array(DEFS), cells=np.array(CELLS), sub_cells=np.array(SUB), hz_ms=np.array(HZ_MS), terc=terc,
        **{f"ev_{k}": np.array(v, dtype=np.float64) for k, v in cols.items()}, has_tick=has,
        bar_net=stack(R_bar, 0), bar_kind=stack(R_bar, 1), bar_off=stack(R_bar, 2),
        main_net=stack(RM, 0), main_kind=stack(RM, 1), main_off=stack(RM, 2),
        fade_net=stack(RF, 0), fade_kind=stack(RF, 1), fade_off=stack(RF, 2), rt_off=np.array(RT_OFF),
        rt_net=np.array([[r[i][0] for i in range(len(RT_OFF))] for r in R_rt]).reshape(-1, len(RT_OFF), len(CT)),
        rt_kind=np.array([[r[i][1] for i in range(len(RT_OFF))] for r in R_rt]).reshape(-1, len(RT_OFF), len(CT)),
        sub_net=np.array([[s[i][0] for i in range(4)] for s in RS]).reshape(-1, 4, len(SUB)),
        sub_kind=np.array([[s[i][1] for i in range(4)] for s in RS]).reshape(-1, 4, len(SUB)),
        hz=np.array(HZ).reshape(-1, len(HZ_MS), 2),
        **{f"pool_{k}": np.array(v, dtype=np.float64) for k, v in pool.items()},
        pool_net=stack(P_main, 0), pool_kind=stack(P_main, 1), pool_off=stack(P_main, 2))
    print(sym, "events", n, "tick", int(has.sum()), "pool", len(P_main), "lost", lost, "bad tick days", tk.bad, flush=True)


def cmd_follow(alt, btc_npz, out):
    """v3 line d: the alt entered at the BTC break moment (same direction), E0 = first alt print at / after the BTC break print,
    E5 = worse of (worst alt print within 5 ms, first own-side aggressor alt print after 5 ms) → <out>/<ALT>-follow.npz."""
    z = np.load(btc_npz)
    fund = load_bars(alt)[7]
    tk = Ticks(alt)
    defs = list(z["defs"])
    keep = [i for i in range(len(z["ev_def"])) if defs[int(z["ev_def"][i])] in ("H72p12", "H72") and z["ev_era"][i] == 1]
    rows, nets, kinds = [], [], []
    for i in keep:
        t_b, dr = int(z["ev_t_b"][i]), int(z["ev_dir"][i])
        v = tk.span(t_b, t_b + 60_000 + HMAX_MS + 5_000)
        if v is None or len(v[0]) == 0:
            continue
        t, p, ag0, tick = v
        res = []
        for lat in (0, 5):
            a = tick_variant(t, p, ag0, tick, 0, dr, lat, False, (CT, CS, CH))
            res.append(None if a is None else pack(a[0], a[1], fund, dr))
        if res[1] is None:
            continue
        if res[0] is None:
            res[0] = res[1]
        rows.append((int(z["ev_def"][i]), dr, t_b))
        nets.append([r[0] for r in res])
        kinds.append([r[1] for r in res])
    r = np.array(rows, np.int64).reshape(-1, 3)
    np.savez_compressed(f"{out}/{alt}-follow.npz", defs=np.array(defs), cells=np.array(CELLS), ev_def=r[:, 0], ev_dir=r[:, 1],
                        ev_t_b=r[:, 2], net=np.array(nets).reshape(-1, 2, len(CT)), kind=np.array(kinds).reshape(-1, 2, len(CT)))
    print(alt, "follow", len(rows), "of", len(keep), flush=True)


MM_CELLS = [(50, 60, 60), (30, 50, 60)]
MM_WAIT = [1, 5]                      # minutes an exit limit rests before the taker fallback


def mm_exit(t, q, ag, j0, jt, t_e, qe, e, tick, T, S, H, wait_ms):
    """Maker entry already filled at qe (q space). Exits all as limits (owner 10.12 «вход и выход лимитками»): take = limit +T;
    stop: on the first print ≤ −S a limit at the stop price, filled if a later print trades ≥ 1 tick THROUGH it within `wait`;
    time: at entry + H a limit at that print's price, same fill rule; unfilled → taker at the first exit-side aggressor print after
    the wait. → (gross bps, exit ms, exit kind 1 take / 2 stop / 3 time, maker exit 1 / taker 0)."""
    n = len(t)
    qlr = np.ceil((qe + e * T / 1e4) / tick) * tick
    qs = qe - e * S / 1e4
    th = t_e + H * 60_000
    kH = int(np.searchsorted(t, th))
    up = np.nonzero(q[jt:] >= qlr + tick)[0]
    kt = jt + int(up[0]) if len(up) else n
    dn = np.nonzero(q[j0:] <= qs)[0]
    ks = j0 + int(dn[0]) if len(dn) else n
    if kt < kH and kt < ks and kt < n:
        return (qlr - qe) / e * 1e4, t[kt], 1, 1
    if ks < kH and ks < n:
        k0, lim, kind = ks, np.ceil(qs / tick) * tick, 2
    else:
        k0 = min(kH, n - 1)
        lim, kind = q[k0], 3
    t0 = t[k0]
    kw = int(np.searchsorted(t, t0 + wait_ms))
    f = np.nonzero(q[k0 + 1:kw] >= lim + tick)[0]
    if len(f):
        return (lim - qe) / e * 1e4, t[k0 + 1 + int(f[0])], kind, 1
    k = min(kw, n - 1)
    while k < n - 1 and ag[k] != -1:
        k += 1
    return (q[k] - qe) / e * 1e4, t[k], kind, 0


def cmd_mm(sym, ev_npz, out):
    """v3 delta (owner 10.12): RT0 maker entry + all-limit exits for MM_CELLS × MM_WAIT on the events of ev_npz → <out>/<SYM>-mm.npz."""
    z = np.load(ev_npz)
    fund = load_bars(sym)[7]
    tk = Ticks(sym)
    defs = list(z["defs"])
    rows, res = [], []
    for i in np.nonzero(z["has_tick"])[0]:
        t_b, dr, thr = int(z["ev_t_b"][i]), int(z["ev_dir"][i]), int(z["ev_thr"][i])
        v = tk.span(t_b, t_b + RT_WAIT_MS + HMAX_MS + 10 * 60_000)
        out_i = np.full((len(MM_CELLS), len(MM_WAIT), 4), np.nan)
        filled = 0
        if v is not None and len(v[0]):
            t, p, ag0, tick = v
            i_b = 0
            lim = thr
            lim = (int(np.floor(lim / tick)) * tick) if dr == 1 else (int(np.ceil(lim / tick)) * tick)
            j = np.searchsorted(t, t[i_b] + 5, "right")
            jw = np.searchsorted(t, t[i_b] + RT_WAIT_MS, "right")
            thru = (p[j:jw] <= lim - tick) if dr == 1 else (p[j:jw] >= lim + tick)
            k = np.nonzero(thru)[0]
            if len(k):
                filled = 1
                i_f = j + int(k[0])
                t_e = int(t[i_f])
                jt = int(np.searchsorted(t, t_e + 5, "right"))
                q = p * dr
                ag = (ag0 * dr).astype(np.int8)
                for ci, (T, S, H) in enumerate(MM_CELLS):
                    for wi, w in enumerate(MM_WAIT):
                        g, ex, kind, mk = mm_exit(t, q, ag, i_f + 1, jt, t_e, float(lim * dr), float(lim), tick, T, S, H, w * 60_000)
                        g -= funding_cost(fund, dr, t_e, np.array([float(ex)]))[0]
                        out_i[ci, wi] = (g, kind, mk, (ex - t_e) / 1000)
        rows.append((int(z["ev_def"][i]), dr, t_b, filled))
        res.append(out_i)
    r = np.array(rows, np.int64).reshape(-1, 4)
    np.savez_compressed(f"{out}/{sym}-mm.npz", defs=np.array(defs), mm_cells=np.array(MM_CELLS), mm_wait=np.array(MM_WAIT),
                        ev_def=r[:, 0], ev_dir=r[:, 1], ev_t_b=r[:, 2], filled=r[:, 3], res=np.array(res).reshape(-1, len(MM_CELLS), len(MM_WAIT), 4))
    print(sym, "mm", len(rows), "entry filled", int(r[:, 3].sum()) if len(r) else 0, flush=True)


SL_DELAYS = [5, 50, 250]
SL_CELL = (50, 60, 60)


def sl_entry(t, p, ag0, tick, d, thr, delay, cell=SL_CELL):
    """v4 (PS-1322): exchange-side stop-limit resting before the break — trigger = the break print t[0], limit = the broken level
    tick-rounded inside, in the book at t[0] + delay; filled on the first print ≥ 1 tick THROUGH it after that, within 15 min.
    Exit cell T / S / H: take = limit (maker), stop / time = market (first exit-side aggressor print). → (gross bps before fees,
    kind 1 take / 2 stop / 3 time, entry ms, exit ms) or None (not filled / path too short)."""
    lim = (int(np.floor(thr / tick)) * tick) if d == 1 else (int(np.ceil(thr / tick)) * tick)
    j = np.searchsorted(t, t[0] + delay, "right")
    jw = np.searchsorted(t, t[0] + RT_WAIT_MS, "right")
    thru = (p[j:jw] <= lim - tick) if d == 1 else (p[j:jw] >= lim + tick)
    k = np.nonzero(thru)[0]
    if len(k) == 0:
        return None
    i_f = j + int(k[0])
    t_e = int(t[i_f])
    if t[-1] < t_e + cell[2] * 60_000 - 60_000:
        return None
    out = np.zeros((1, 3))
    jt = np.searchsorted(t, t_e + 5, "right")
    cells_kernel(t, p * d, (ag0 * d).astype(np.int8), i_f + 1, jt, t_e, float(lim * d), float(lim), tick,
                 np.array([float(cell[0])]), np.array([float(cell[1])]), np.array([int(cell[2])], np.int64), 0.0, 0.0, False, out)
    return float(out[0, 1]), int(out[0, 0]), t_e, int(out[0, 2])


def cmd_sl(sym, ev_npz, out):
    """v4 (PS-1322): stop-limit entry with delay rows SL_DELAYS on the H72p12 events of ev_npz → <out>/<SYM>-sl.npz;
    res[event, delay] = (gross bps after funding, kind, entry ms, exit ms), NaN = not filled."""
    z = np.load(ev_npz)
    fund = load_bars(sym)[7]
    tk = Ticks(sym)
    di = list(z["defs"]).index("H72p12")
    rows, res = [], []
    for i in np.nonzero(z["has_tick"] & (z["ev_def"] == di))[0]:
        t_b, dr, thr = int(z["ev_t_b"][i]), int(z["ev_dir"][i]), int(z["ev_thr"][i])
        v = tk.span(t_b, t_b + RT_WAIT_MS + HMAX_MS + 10 * 60_000)
        r_i = np.full((len(SL_DELAYS), 4), np.nan)
        if v is not None and len(v[0]):
            t, p, ag0, tick = v
            for k, dl in enumerate(SL_DELAYS):
                r = sl_entry(t, p, ag0, tick, dr, thr, dl)
                if r is not None:
                    g, kind, t_e, ex = r
                    g -= funding_cost(fund, dr, t_e, np.array([float(ex)]))[0]
                    r_i[k] = (g, kind, t_e, ex)
        rows.append((dr, t_b))
        res.append(r_i)
    r = np.array(rows, np.int64).reshape(-1, 2)
    np.savez_compressed(f"{out}/{sym}-sl.npz", delays=np.array(SL_DELAYS), cell=np.array(SL_CELL), ev_dir=r[:, 0], ev_t_b=r[:, 1],
                        res=np.array(res).reshape(-1, len(SL_DELAYS), 4))
    print(sym, "sl", len(rows), "filled", [int(np.isfinite(np.array(res)[:, k, 0]).sum()) for k in range(len(SL_DELAYS))] if res else 0, flush=True)


def cmd_rankpit(out):
    """month M (2025-01 … 2026-12) → rank of every USDT coin by quote volume over the 90 days before the 1st of M (m42 + no look-ahead)."""
    import glob
    months = []
    y, mo = 2025, 1
    while (y, mo) <= (2026, 12):
        months.append(dt.date(y, mo, 1))
        y, mo = (y + 1, 1) if mo == 12 else (y, mo + 1)
    vol = {}
    for f in sorted(glob.glob(f"{M42}/*USDT.m42")):
        sym = os.path.basename(f)[:-4]
        b, days, _ = B.read_store(f)
        dv = {d: int(B.decode_day(b[off:off + ln])[4].sum()) / 1e5 for d, off, ln in days}
        vol[sym] = dv
    with open(out, "w") as fo:
        fo.write("month,rank,sym,quote_volume_90d\n")
        for m in months:
            a1 = aday(m)
            a0 = a1 - 90
            r = sorted(((sum(v for d, v in dv.items() if a0 <= d < a1), s) for s, dv in vol.items()), reverse=True)
            for k, (q, s) in enumerate(r[:100]):
                if q > 0:
                    fo.write(f"{m.isoformat()[:7]},{k + 1},{s},{q:.0f}\n")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "rankpit":
        cmd_rankpit(sys.argv[2])
    elif cmd == "mm":
        cmd_mm(sys.argv[2], sys.argv[3], sys.argv[4])
    elif cmd == "sl":
        cmd_sl(sys.argv[2], sys.argv[3], sys.argv[4])
    elif cmd == "follow":
        cmd_follow(sys.argv[2], sys.argv[3], sys.argv[4])
    elif cmd == "events":
        cmd_events(sys.argv[2], sys.argv[3], sys.argv[4])
