#!/usr/bin/env python3
"""TK-975 (H-363, I-01 approach leg): taker (or maker) entry when the price first comes within Z bps of an aged level, maker take
limit at the level + o bps, market stop −S, time stop τ. Prereg = kb/task/TK-975.md (before outcomes).

  python3 tk975.py coins <rankpit.csv> <out.txt>          coins with rank ≤ 100 in any tick-era month
  python3 tk975.py events <SYM> <rankpit.csv> <out_dir>   real events (X24, X168, L30) + virtual-level placebo → <out_dir>/<SYM>.npz

q-space: q = d·p (d = +1 long toward a ceiling, −1 short toward a floor), favourable = higher q. Prices int e8 (tick store, m42).
Stored per event and entry variant (E5, E250, M): 100 cells (o × S × τ) of gross bps ×10 (int16), kind (0 no trade, 1 take,
2 stop, 3 time, −1 path too short), exit offset s, gross with the 250-ms worst stop / time fill; fees are applied by report.py.
"""
import datetime as dt
import os
import struct
import sys

import numba
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42 as B  # noqa: E402

TICKS = os.environ.get("TK975_TICKS", "/data/p42-tk599/tick-store")
M42 = os.environ.get("TK975_M42", "/data/bars/m42")
FXC = os.environ.get("TK975_FX", "/data/tk973/fx-cache")
LV = os.environ.get("TK975_LV", "/data/tk973/lv")
D = 1440
DAY_MS = 86_400_000
LOAD0 = dt.date(2025, 11, 20)
EV0, EV1 = dt.date(2025, 12, 13), dt.date(2026, 12, 6)       # events, inclusive
FX_T0 = dt.date(2026, 11, 5)
ZS = [10, 20, 30, 50]
OS = [-5, -2, 0, 2, 5]
SS = [20, 30, 50, 100, 0]          # 0 = no hard stop
TAUS = [30, 60, 120, 300]           # s
CELLS = [(o, s, tau) for o in OS for s in SS for tau in TAUS]
NC = len(CELLS)
ENTRIES = ["E5", "E250", "M"]
DEFS = ["X24", "X168", "L30"]
XDEF = {"X24": (1440, 240), "X168": (10080, 1440)}
PL_EVERY_MIN = 120
PL_LOOK_MIN = 360
SPAN_MS = 60_000 + 10_000 + max(TAUS) * 1000 + 20_000
PRE_MS = 60_000
F_PX_INEXACT, F_QTY_BAD, F_QTY_F64 = 1, 2, 4
HEAD_LEN = 96


def aday(d):
    return (d - dt.date(1970, 1, 1)).days


# ---------------------------------------------------------------- data

def load_bars(sym, d0=LOAD0, d1=EV1):
    """→ (m0 abs minute of d0, o, h, l, ok) — m42 plus the forward bot cache after 24.11.2026 (TK-973 A3)."""
    b, days, _ = B.read_store(f"{M42}/{sym}.m42")
    a0, a1 = aday(d0), aday(d1)
    n = (a1 - a0 + 1) * D
    cols = np.zeros((5, n), np.int64)
    ok = np.zeros(n, bool)
    for d, off, ln in days:
        if a0 <= d <= a1:
            k = (d - a0) * D
            cols[:, k:k + D] = B.decode_day(b[off:off + ln])
            ok[k:k + D] = True
    fx = f"{FXC}/{sym}.b42"
    if os.path.exists(fx):
        nf, fc, _ = B.load_full(fx)
        f0 = aday(FX_T0) * D - a0 * D
        for k in range(0, nf, D):
            j = f0 + k
            if 0 <= j and j + D <= n and not ok[j:j + D].any() and (fc[1, k:k + D] > 0).any():
                cols[:, j:j + D] = fc[:, k:k + D]
                ok[j:j + D] = True
    ok &= cols[1] > 0
    return a0 * D, cols[0], cols[1], cols[2], ok


@numba.njit(cache=True)
def _varint(raw, i):
    z = np.uint64(0)
    s = 0
    m = raw.shape[0]
    while True:
        if i >= m or s > 63:
            return z, -1
        c = raw[i]
        i += 1
        z |= np.uint64(c & 0x7F) << np.uint64(s)
        if c < 0x80:
            return z, i
        s += 7


@numba.njit(cache=True)
def _decode(raw, n, day_base):
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    sd = np.empty(n, np.int8)       # aggressor: +1 buyer is taker (bm = 0), −1 seller is taker
    if raw.shape[0] < 16:
        return t, p, sd, np.int64(0), False
    px = np.int64(0)
    g = np.int64(0)
    for j in range(8):
        px |= np.int64(raw[j]) << np.int64(8 * j)
        g |= np.int64(raw[8 + j]) << np.int64(8 * j)
    i = 16
    off = np.int64(0)
    for k in range(n):
        z, i = _varint(raw, i)
        if i < 0:
            return t, p, sd, g, False
        px += (np.int64(z >> np.uint64(1)) ^ -np.int64(z & np.uint64(1))) * g
        w, i = _varint(raw, i)
        if i < 0:
            return t, p, sd, g, False
        off += np.int64(w >> np.uint64(1))
        t[k] = day_base + off
        p[k] = px
        sd[k] = -1 if (w & np.uint64(1)) else 1
    return t, p, sd, g, i == raw.shape[0]


@numba.njit(cache=True)
def _decode_q(raw, n, step):
    q = np.empty(n, np.float64)
    i = 0
    for k in range(n):
        z, i = _varint(raw, i)
        if i < 0:
            return q, False
        q[k] = np.float64(z * np.uint64(step))
    return q, i == raw.shape[0]


class Ticks:
    """Day cache of (t ms, p e8, aggressor side, $ per print, tick = GCD of the day's price steps), format v2."""

    def __init__(self, sym, keep=3):
        self.sym, self.keep, self.c, self.bad = sym, keep, {}, 0

    def day(self, a):
        if a not in self.c:
            if len(self.c) >= self.keep:
                self.c.pop(min(self.c))
            self.c[a] = self._read(a)
        return self.c[a]

    def _read(self, a):
        import pyarrow as pa
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=a)).isoformat()
        path = f"{TICKS}/{self.sym}/{self.sym}-{date}.tk"
        try:
            with open(path, "rb") as f:
                head = f.read(HEAD_LEN)
                if len(head) < HEAD_LEN or head[:4] != b"TK42":
                    self.bad += 1
                    return None
                ver, _, _, _, n = struct.unpack_from("<IQqII", head, 4)
                raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
                qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
                if ver != 2 or flags & F_PX_INEXACT:
                    self.bad += 1
                    return None
                body = f.read(comp_a)
                qbody = f.read(comp_q)
            raw = np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8)
            t, p, sd, g, ok = _decode(raw, n, a * DAY_MS)
            if not ok or g <= 0:
                self.bad += 1
                return None
            usd = np.full(n, np.nan)
            if not flags & (F_QTY_BAD | F_QTY_F64) and comp_q > 0:
                q, okq = _decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
                if okq:
                    usd = p / 1e8 * q / 10.0 ** qty_dec
            return t, p, sd, usd, int(g)
        except FileNotFoundError:
            return None

    def span(self, t0, t1):
        a0, a1 = t0 // DAY_MS, (t1 - 1) // DAY_MS
        parts, g = [], 0
        for a in range(a0, a1 + 1):
            v = self.day(a)
            if v is None:
                return None
            t = v[0]
            i, j = np.searchsorted(t, t0, "left"), np.searchsorted(t, t1, "left")
            parts.append([x[i:j] for x in v[:4]])
            g = max(g, v[4])
        return tuple(np.concatenate([pp[k] for pp in parts]) for k in range(4)) + (g,)


# ---------------------------------------------------------------- levels

@numba.njit(cache=True)
def roll_ext_idx(x, ok, w, need):
    """idx[m] = the latest index in [m − w, m − 1] with the max of x (−1 if fewer than `need` valid minutes). Monotonic deque."""
    n = x.shape[0]
    out = np.full(n, -1, np.int64)
    dq = np.empty(n, np.int64)
    hd, tl = 0, 0
    cnt = 0
    for m in range(n):
        # window for m is [m − w, m − 1]: add m − 1, drop m − w − 1
        a = m - 1
        if a >= 0:
            if ok[a]:
                while tl > hd and x[dq[tl - 1]] <= x[a]:
                    tl -= 1
                dq[tl] = a
                tl += 1
                cnt += 1
            r = m - w - 1
            if r >= 0 and ok[r]:
                cnt -= 1
            while tl > hd and dq[hd] < m - w:
                hd += 1
        if tl > hd and cnt >= need:
            out[m] = dq[hd]
    return out


def x_events(o, h, l, ok, m_lo, m_hi, w, age_min):
    """→ list of (minute, d, level px, level id) first zone entries per (level, Z) → dict Z → list."""
    res = {z: [] for z in ZS}
    for d, x in ((1, h.astype(np.float64)), (-1, -l.astype(np.float64))):
        idx = roll_ext_idx(x, ok, w, int(0.9 * w))
        mm = np.arange(len(x))
        valid = (idx >= 0) & ok & (mm >= m_lo) & (mm < m_hi)
        valid &= (mm - idx) >= age_min
        lvq = np.where(idx >= 0, x[np.maximum(idx, 0)], np.nan)      # level in q-space (d·price)
        oq = o.astype(np.float64) * d
        fq = x                                                          # favourable extreme in q-space
        for z in ZS:
            zq = lvq - np.abs(lvq) * z / 1e4
            cand = valid & (oq < zq) & (fq >= zq)
            seen = set()
            for m in np.nonzero(cand)[0]:
                k = int(idx[m])
                if k in seen:
                    continue
                seen.add(k)
                res[z].append((int(m), d, int(round(abs(lvq[m]))), k))
    return res


def l30_segments(sym, m0, n):
    """P-42 detector levels (TK-973 dumps) → array rows (start, end, d, px, level key) of live price versions, owned days."""
    import csv
    sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
    import nested as N
    wins = [(w, t0, lo, hi) for w, t0, lo, hi in N.W26 if w != "fwd"] + [("fx", None, "2026-11-25", EV1.isoformat())]
    rows = []
    key = 0
    for w, t0, lo, hi in wins:
        if t0 is None:
            p0 = f"{LV}/{w}.t0"
            if not os.path.exists(p0):
                continue
            t0 = open(p0).read().strip()
        for side, d in (("long", 1), ("short", -1)):
            p = f"{LV}/{w}-{side}.csv"
            if not os.path.exists(p):
                continue
            base = aday(dt.date.fromisoformat(t0)) * D - m0
            olo = aday(dt.date.fromisoformat(lo)) * D - m0
            ohi = (aday(dt.date.fromisoformat(hi)) + 1) * D - m0
            lv = {}
            with open(p) as f:
                for r in csv.DictReader(f):
                    if r["sym"] == sym:
                        lv.setdefault(r["lv"], []).append((int(r["born"]), int(r["end"]), int(r["from"]), abs(int(r["px_e8"]))))
            for segs in lv.values():
                segs.sort(key=lambda x: x[2])
                born, end = segs[0][0], segs[0][1]
                a = max(base + born, olo, 0)
                e = min(base + end if end < 4_000_000_000 else 10**12, ohi, n)
                key += 1
                for k, (_, _, fr, px) in enumerate(segs):
                    sa = max(a, base + fr)
                    se = min(e, base + segs[k + 1][2]) if k + 1 < len(segs) else e
                    if sa < se:
                        rows.append((sa, se, d, px, key))
    return np.array(rows, np.int64).reshape(-1, 5)


def l30_events(seg, o, h, l, ok, m_lo, m_hi):
    """First zone entry per (level key, Z) with the level not pierced inside its live segment before that minute."""
    res = {z: [] for z in ZS}
    done = {z: set() for z in ZS}
    for sa, se, d, px, key in seg:
        sa, se = max(sa, m_lo), min(se, m_hi)
        if sa >= se:
            continue
        sl = slice(sa, se)
        fq = (h[sl] if d == 1 else -l[sl]).astype(np.float64)
        oq = o[sl].astype(np.float64) * d
        lq = float(px * d)
        okk = ok[sl]
        pierced = np.maximum.accumulate(np.r_[False, (fq > lq)[:-1]] & np.r_[False, okk[:-1]]) if len(fq) else fq
        for z in ZS:
            if key in done[z]:
                continue
            zq = lq - abs(lq) * z / 1e4
            c = okk & ~pierced & (oq < zq) & (fq >= zq)
            if c.any():
                res[z].append((int(sa + np.argmax(c)), int(d), int(px), int(key)))
                done[z].add(key)
    return res


# ---------------------------------------------------------------- kernels

@numba.njit(cache=True)
def trade_kernel(tt, q, ag, usd, j0, jt, t_e, qe, e_abs, tick, qtakes, Ss, Taus, out_kind, out_g, out_g250, out_off, cap):
    """Path prints tt / q (= d·p) / ag (aggressor × d: +1 our entry side) / usd. Stop and time from j0, take from jt.
    Take o: limit qtakes[o] (tick-rounded); filled by the first print ≥ limit + tick. Stop S bps: trigger = the first print ≤ qe − S,
    fill = the first exit-side aggressor print from the trigger (g250: the worst print of [trigger, +250 ms]). Time τ: the first
    exit-side aggressor print at / after t_e + τ (g250: the worst of [t_e + τ, +250 ms] and that fill). cap[o] = $ traded ≥ 1 tick
    through the take limit within 1 s of the first through print."""
    n = tt.shape[0]
    no, ns, nh = qtakes.shape[0], Ss.shape[0], Taus.shape[0]
    KT = np.full(no, n, np.int64)
    KS = np.full(ns, n, np.int64)
    KH = np.full(nh, n, np.int64)
    for io in range(no):
        ql = qtakes[io]
        if ql > qe:
            for k in range(jt, n):
                if q[k] >= ql + tick:
                    KT[io] = k
                    break
        cap[io] = 0.0
        kt = KT[io]
        if kt < n:
            k = kt
            while k < n and tt[k] <= tt[kt] + 1000:
                if q[k] >= ql + tick and usd[k] == usd[k]:
                    cap[io] += usd[k]
                k += 1
    for iS in range(ns):
        if Ss[iS] > 0:
            qs = qe - e_abs * Ss[iS] / 1e4
            for k in range(j0, n):
                if q[k] <= qs:
                    KS[iS] = k
                    break
    for itau in range(nh):
        th = t_e + Taus[itau] * 1000
        for k in range(j0, n):
            if tt[k] >= th:
                KH[itau] = k
                break
    c = 0
    for io in range(no):
        ql = qtakes[io]
        kt = KT[io]
        for iS in range(ns):
            ks = KS[iS]
            for itau in range(nh):
                th = t_e + Taus[itau] * 1000
                kH = KH[itau]
                if ql <= qe:
                    out_kind[c] = 0
                    out_g[c] = 0.0
                    out_g250[c] = 0.0
                    out_off[c] = 0
                elif kt < kH and kt < ks and kt < n:
                    out_kind[c] = 1
                    out_g[c] = (ql - qe) / e_abs * 1e4
                    out_g250[c] = out_g[c]
                    out_off[c] = tt[kt] - t_e
                elif ks < kH and ks < n:
                    k = ks
                    while k < n - 1 and ag[k] != -1:
                        k += 1
                    v = q[k]
                    w = v
                    k2 = ks
                    while k2 < n and tt[k2] <= tt[ks] + 250:
                        if q[k2] < w:
                            w = q[k2]
                        k2 += 1
                    out_kind[c] = 2
                    out_g[c] = (v - qe) / e_abs * 1e4
                    out_g250[c] = (w - qe) / e_abs * 1e4
                    out_off[c] = tt[ks] - t_e
                elif kH < n:
                    k = kH
                    while k < n - 1 and ag[k] != -1:
                        k += 1
                    v = q[k]
                    w = v
                    k2 = kH
                    while k2 < n and tt[k2] <= th + 250:
                        if q[k2] < w:
                            w = q[k2]
                        k2 += 1
                    out_kind[c] = 3
                    out_g[c] = (v - qe) / e_abs * 1e4
                    out_g250[c] = (w - qe) / e_abs * 1e4
                    out_off[c] = th - t_e
                else:
                    out_kind[c] = -1
                    out_g[c] = 0.0
                    out_g250[c] = 0.0
                    out_off[c] = 0
                c += 1


SARR = np.array(SS, np.float64)
TARR = np.array(TAUS, np.int64)


def entry(t, p, ag, i0, d, kind):
    """→ (k fill index, t_e, qe) or None. E5 / E250: the worse of the worst print in [t0, t0 + lat] and the first own-side aggressor
    print at ≥ t0 + lat. M: limit at the touch price from t0 + 5 ms, filled by a print ≥ 1 tick through it within 10 s."""
    t0 = t[i0]
    q = p * d
    if kind == "M":
        return None
    lat = 5 if kind == "E5" else 250
    j = int(np.searchsorted(t, t0 + lat, "left"))
    own = np.nonzero(ag[j:] * d == 1)[0]
    if len(own) == 0:
        return None
    k = j + int(own[0])
    worst = q[i0:max(j, i0 + 1)].max()
    return k, int(t[k]), int(max(worst, q[k]))


def maker_entry(t, p, i0, d, tick):
    t0 = t[i0]
    q = p * d
    ql = q[i0]
    j = int(np.searchsorted(t, t0 + 5, "left"))
    j1 = int(np.searchsorted(t, t0 + 10_000, "right"))
    hit = np.nonzero(q[j:j1] <= ql - tick)[0]
    if len(hit) == 0:
        return None
    k = j + int(hit[0])
    return k, int(t[k]), int(ql)


def run_event(tk, t_min, d, lvl, z, extra_check=None):
    """One touch: t_min = ms of the zone-entry minute; lvl = level price e8. → dict or a loss reason (str)."""
    v = tk.span(t_min - PRE_MS, t_min + SPAN_MS)
    if v is None:
        return "tick"
    t, p, ag, usd, tick = v
    i_lo = int(np.searchsorted(t, t_min, "left"))
    i_hi = int(np.searchsorted(t, t_min + 60_000, "left"))
    q = p * d
    lq = lvl * d
    zq = lq - abs(lq) * z / 1e4
    hit = np.nonzero(q[i_lo:i_hi] >= zq)[0]
    if len(hit) == 0:
        return "notouch"
    i0 = i_lo + int(hit[0])
    if q[i0] >= lq:
        return "jumped"
    t0 = int(t[i0])
    k60 = int(np.searchsorted(t, t0 - 60_000, "left"))
    m60 = float((q[i0] - q[k60]) / abs(q[k60]) * 1e4) if k60 < i0 else 0.0
    agd = (ag * d).astype(np.int8)
    qtakes = np.array([int(np.ceil((lq + abs(lq) * o / 1e4) / tick)) * tick for o in OS], np.int64)
    res = dict(t0=t0, m60=m60, dist0=float((lq - q[i0]) / abs(lq) * 1e4))
    # entry-side liquidity proxy: own-side aggressor $ within + 2 bps of the touch price in the first second
    j1 = int(np.searchsorted(t, t0 + 1000, "right"))
    sl = slice(i0, j1)
    res["ecap"] = float(np.nansum(np.where((agd[sl] == 1) & (q[sl] <= q[i0] + abs(q[i0]) * 2 / 1e4), usd[sl], 0.0)))
    for en in ENTRIES:
        r = maker_entry(t, p, i0, d, tick) if en == "M" else entry(t, p, ag, i0, d, en)
        if r is None:
            res[en] = None
            continue
        k, t_e, qe = r
        if t[-1] < t_e + max(TAUS) * 1000:
            res[en] = None
            continue
        jt = int(np.searchsorted(t, t_e + 5, "right"))
        kind = np.zeros(NC, np.int8)
        g = np.zeros(NC)
        g250 = np.zeros(NC)
        off = np.zeros(NC, np.int64)
        cap = np.zeros(len(OS))
        trade_kernel(t, q, agd, usd, k + 1, jt, t_e, qe, float(abs(qe)), tick, qtakes, SARR, TARR, kind, g, g250, off, cap)
        res[en] = dict(t_e=t_e, e=abs(qe), kind=kind, g=g, g250=g250, off=off, cap=cap)
    return res


# ---------------------------------------------------------------- driver

def rank_months(rankpit, sym):
    """month 'YYYY-MM' → rank (≤ 100) for the coin."""
    out = {}
    with open(rankpit) as f:
        next(f)
        for line in f:
            m, r, s, _ = line.strip().split(",")
            if s == sym:
                out[m] = int(r)
    return out


def ym_of_ms(ms):
    d = dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc)
    return f"{d.year}-{d.month:02d}"


def cmd_coins(rankpit, out):
    months = set()
    m = EV0.replace(day=1)
    while m <= EV1:
        months.add(m.isoformat()[:7])
        m = (m.replace(day=28) + dt.timedelta(days=4)).replace(day=1)
    syms = set()
    with open(rankpit) as f:
        next(f)
        for line in f:
            mm, r, s, _ = line.strip().split(",")
            if mm in months and int(r) <= 100:
                syms.add(s)
    lv = set(open(os.path.join(os.path.dirname(LV), "lvsyms.txt")).read().split()) if os.path.exists(os.path.join(os.path.dirname(LV), "lvsyms.txt")) else set()
    order = sorted(syms, key=lambda s: (s not in lv, s))
    open(out, "w").write("\n".join(order) + "\n")
    print(len(order), "coins")


def cmd_events(sym, rankpit, out):
    ranks = rank_months(rankpit, sym)
    m0, o, h, l, ok = load_bars(sym)
    n = len(h)
    m_lo, m_hi = aday(EV0) * D - m0, (aday(EV1) + 1) * D - m0
    mins = np.arange(n)
    ym_min = np.array([ym_of_ms((m0 + m) * 60_000) for m in range(0, n, D)])

    def month_rank(m):
        return ranks.get(str(ym_min[m // D]), 999)

    eligible = np.array([month_rank(m) <= 100 for m in range(0, n, D)])
    elig_min = np.repeat(eligible, D)[:n]
    raw = {}
    for dn, (w, age) in XDEF.items():
        raw[dn] = x_events(o, h, l, ok & True, m_lo, m_hi, w, age)
    seg = l30_segments(sym, m0, n) if os.path.exists(f"{LV}/m01-long.csv") else np.zeros((0, 5), np.int64)
    raw["L30"] = l30_events(seg, o, h, l, ok, m_lo, m_hi) if len(seg) else {z: [] for z in ZS}
    # placebo starts: every PL_EVERY_MIN minutes at a random offset, both directions, every Z
    rng = np.random.default_rng(975 + sum(map(ord, sym)))
    idx24 = {d: roll_ext_idx((h if d == 1 else -l).astype(np.float64), ok, 1440, 1296) for d in (1, -1)}
    pl = {z: [] for z in ZS}
    lost = {}

    def lose(k):
        lost[k] = lost.get(k, 0) + 1
    for z in ZS:
        for d in (1, -1):
            starts = np.arange(m_lo, m_hi - PL_LOOK_MIN, PL_EVERY_MIN) + rng.integers(0, PL_EVERY_MIN, size=len(range(m_lo, m_hi - PL_LOOK_MIN, PL_EVERY_MIN)))
            fq_all = (h if d == 1 else -l).astype(np.float64)
            oq_all = o.astype(np.float64) * d
            for s in starts:
                if not (ok[s] and elig_min[s]):
                    continue
                ref = o[s]
                lvl = int(round(ref * (1 + d * 2 * z / 1e4)))
                lq = lvl * d
                zq = lq - abs(lq) * z / 1e4
                seg_ = slice(s + 1, min(s + 1 + PL_LOOK_MIN, m_hi))
                c = ok[seg_] & (fq_all[seg_] >= zq)
                if not c.any():
                    continue
                m = s + 1 + int(np.argmax(c))
                if oq_all[m] >= zq:
                    lose("pl_open_inside")
                    continue
                k = idx24[d][m]
                if k < 0:
                    continue
                ext = fq_all[k]                     # 24-h extreme in q-space
                if (ext - lq) / abs(lq) * 1e4 < z + 50:
                    lose("pl_near_x24")
                    continue
                if len(seg):
                    live = (seg[:, 0] <= m) & (seg[:, 1] > m) & (seg[:, 2] == d)
                    if live.any() and (np.abs(seg[live, 3] - lvl) / lvl * 1e4 <= z + 50).any():
                        lose("pl_near_l30")
                        continue
                pl[z].append((int(m), d, lvl, -1))
    jobs = []
    for di, dn in enumerate(DEFS):
        for z in ZS:
            for m, d, px, key in raw[dn][z]:
                if elig_min[m]:
                    jobs.append((m, di, z, d, px, key))
    for z in ZS:
        for m, d, px, key in pl[z]:
            jobs.append((m, 3, z, d, px, key))
    jobs.sort()
    tk = Ticks(sym)
    busy = {}
    recs = []
    for m, di, z, d, px, key in jobs:
        t_min = (m0 + m) * 60_000
        bk = (di, z, d)
        if t_min < busy.get(bk, -1):
            lose(f"{di}_busy")
            continue
        r = run_event(tk, t_min, d, px, z)
        if isinstance(r, str):
            lose(f"{di}_{r}")
            continue
        busy[bk] = r["t0"] + 10_000 + max(TAUS) * 1000 + 1000
        r.update(di=di, z=z, d=d, px=px, key=key, rank=month_rank(m))
        recs.append(r)
    N = len(recs)
    arr = dict(sym=np.array(sym), cells=np.array(CELLS), entries=np.array(ENTRIES), defs=np.array(DEFS + ["PL"]))
    for k in ("t0", "di", "z", "d", "px", "key", "rank"):
        arr[k] = np.array([r[k] for r in recs], np.int64)
    for k in ("m60", "dist0", "ecap"):
        arr[k] = np.array([r[k] for r in recs], np.float64)
    for en in ENTRIES:
        has = np.array([r[en] is not None for r in recs], bool)
        arr[f"{en}_has"] = has
        arr[f"{en}_te"] = np.array([r[en]["t_e"] if r[en] else 0 for r in recs], np.int64)
        arr[f"{en}_e"] = np.array([r[en]["e"] if r[en] else 0 for r in recs], np.int64)
        arr[f"{en}_kind"] = np.array([r[en]["kind"] if r[en] else np.full(NC, -1, np.int8) for r in recs], np.int8).reshape(N, NC)
        arr[f"{en}_g"] = np.array([np.clip(np.round(r[en]["g"] * 10), -30000, 30000) if r[en] else np.zeros(NC) for r in recs],
                                  np.int16).reshape(N, NC)
        arr[f"{en}_g250"] = np.array([np.clip(np.round(r[en]["g250"] * 10), -30000, 30000) if r[en] else np.zeros(NC) for r in recs],
                                     np.int16).reshape(N, NC)
        arr[f"{en}_off"] = np.array([np.clip(r[en]["off"] // 1000, 0, 32000) if r[en] else np.zeros(NC) for r in recs],
                                    np.int16).reshape(N, NC)
        arr[f"{en}_cap"] = np.array([r[en]["cap"] if r[en] else np.zeros(len(OS)) for r in recs], np.float32).reshape(N, len(OS))
    np.savez_compressed(f"{out}/{sym}.npz", **arr, lost_k=np.array(list(lost.keys())), lost_v=np.array(list(lost.values())))
    print(sym, "events", N, {DEFS[i] if i < 3 else "PL": int((arr["di"] == i).sum()) for i in range(4)}, "lost", lost,
          "bad days", tk.bad, flush=True)


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "coins":
        cmd_coins(sys.argv[2], sys.argv[3])
    elif c == "events":
        cmd_events(sys.argv[2], sys.argv[3], sys.argv[4])
