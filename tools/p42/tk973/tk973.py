#!/usr/bin/env python3
"""TK-973 (H-362): «guaranteed 0,3 %» on big breaks — taker entry at the break print, maker limit exit +T (fill only through T),
market stop −S, time stop H. Prereg = kb/task/TK-973.md (written before outcomes).

  python3 tk973.py rank <out.csv>                                   turnover ranking (m42 qv, 12.12.2025–07.12.2026)
  python3 tk973.py events <SYM> <lvdir> <out_dir>                   events + paths + cell outcomes of one coin → <out_dir>/<SYM>.npz
Prices are int e8 (tick store and m42 share the aggTrades source). Returns are simple, signed for the side (short = 1 − p/e).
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
BAR0 = dt.date(2025, 1, 1)
TICK0, TICK1 = dt.date(2025, 12, 12), dt.date(2026, 12, 7)   # tick era, inclusive
END = TICK1
FX_T0 = dt.date(2026, 11, 5)
TS = [10, 20, 30, 40, 50]
SS = [20, 30, 40, 50, 60, 80, 100]
HS = [15, 60]
CELLS = [(t, s, h) for h in HS for t in TS for s in SS]
FEE_TAKER, FEE_MAKER = 5.0, 2.0
HZ_MS = [1_000, 5_000, 15_000, 30_000, 60_000, 300_000, 900_000, 1_800_000, 3_600_000]
NS = [1, 2, 4, 12, 24]
LAT_MS = 250
F_PX_INEXACT = 1
EXIT_TAKE, EXIT_STOP, EXIT_TIME = 1, 2, 3


def aday(d):
    return (d - dt.date(1970, 1, 1)).days


# ---------------------------------------------------------------- data

def load_bars(sym, d0=BAR0, d1=END):
    """→ (m0 abs minute of d0, o, h, l, c, qv, ok) over d0…d1 inclusive; missing days ok = False."""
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
    fx = os.environ.get("TK973_FX", "/data/tk973/fx-cache") + f"/{sym}.b42"
    if os.path.exists(fx):       # m42 ends 24.11.2026: later days from the forward bot's full minute cache (grid start FX_T0)
        nf, fc, _ = B.load_full(fx)
        f0 = aday(FX_T0) * D - a0 * D
        for k in range(0, nf, D):
            j = f0 + k
            if 0 <= j and j + D <= n and not ok[j:j + D].any() and (fc[1, k:k + D] > 0).any():
                cols[:, j:j + D] = fc[:, k:k + D]
                ok[j:j + D] = True
    ok &= cols[1] > 0
    return a0 * D, cols[0], cols[1], cols[2], cols[3], cols[4], ok


@numba.njit(cache=True)
def _decode(raw, n, day_base):
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    m = raw.shape[0]
    if m < 16:
        return t, p, False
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
                return t, p, False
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
                return t, p, False
            c = raw[i]
            i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        t[k] = day_base + off
        p[k] = px
    return t, p, i == m


class Ticks:
    """Day cache of (t ms, p e8) from the tick store (format v2, src/breakout/store.rs); None if missing / inexact / broken."""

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
            t, p, ok = _decode(raw, n, a * DAY_MS)
            if not ok:
                self.bad += 1
                return None
            return t, p
        except FileNotFoundError:
            return None

    def span(self, t0, t1):
        """Prints with t0 ≤ t < t1 (crosses day boundaries) → (t, p) or None if a needed day is missing."""
        a0, a1 = t0 // DAY_MS, (t1 - 1) // DAY_MS
        ts, ps = [], []
        for a in range(a0, a1 + 1):
            v = self.day(a)
            if v is None:
                return None
            t, p = v
            i, j = np.searchsorted(t, t0, "left"), np.searchsorted(t, t1, "left")
            ts.append(t[i:j])
            ps.append(p[i:j])
        return np.concatenate(ts), np.concatenate(ps)


# ---------------------------------------------------------------- events

def hn_events(m0, h, l, ok, n_hours):
    """→ [(minute index, dir, thr)] of the N-hour break with an N-hour cooldown per direction (dir +1 up / −1 down)."""
    w = 60 * n_hours
    import pandas as pd
    hs = pd.Series(np.where(ok, h, np.nan).astype(float))
    ls = pd.Series(np.where(ok, l, np.nan).astype(float))
    need = int(0.9 * w)
    hi = hs.rolling(w, min_periods=need).max().shift(1).to_numpy()
    lo = ls.rolling(w, min_periods=need).min().shift(1).to_numpy()
    out = []
    for dr, cand, thr in ((1, ok & (h > np.nan_to_num(hi, nan=np.inf)), hi), (-1, ok & (l < np.nan_to_num(lo, nan=-np.inf)), lo)):
        last = -10**9
        for m in np.nonzero(cand)[0]:
            if m - last >= w:
                out.append((int(m), dr, int(thr[m])))
                last = m
    return out


def l30_events(lvdir, sym, m0, h, l, ok):
    """Levels of the P-42 detector (levels-dump per window, owned days) → [(minute index, dir, px)] first pierce per level."""
    import csv
    sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
    import nested as N
    wins = [(w, t0, lo, hi) for w, t0, lo, hi in N.W25 + N.W26 if w != "fwd"] + [("fx", None, "2026-11-25", END.isoformat())]
    out = []
    for w, t0, lo, hi in wins:
        for side, dr in (("long", 1), ("short", -1)):
            p = f"{lvdir}/{w}-{side}.csv"
            if not os.path.exists(p):
                continue
            if t0 is None:
                t0 = open(f"{lvdir}/{w}.t0").read().strip()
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
                        out.append((int(sa + np.argmax(hit)), dr, px))
                        break
    return out


# ---------------------------------------------------------------- paths

def tick_path(tk, t_min_ms, dr, thr, hmax_ms):
    """First print of the minute strictly beyond thr → (t_break, e, idx) + path after it; None if not found."""
    v = tk.span(t_min_ms, t_min_ms + 60_000 + hmax_ms + 1_000)
    if v is None:
        return None
    t, p = v
    j = np.nonzero((p > thr) if dr == 1 else (p < thr))[0]
    if len(j) == 0 or t[j[0]] >= t_min_ms + 60_000:
        return None
    return t, p, int(j[0])


def outcomes(t, p, i0, dr):
    """Entry at print i0: cell outcomes (kind, net bps, exit ms) for CELLS + MFE / MAE at HZ_MS."""
    e = p[i0]
    te = t[i0]
    tt = t[i0 + 1:]
    r = (p[i0 + 1:] / e - 1.0) * 1e4 * dr
    hz = np.full((len(HZ_MS), 2), np.nan)
    res = np.zeros((len(CELLS), 3))
    if len(r) == 0:
        return None
    cmax = np.maximum.accumulate(r)
    cmin = np.minimum.accumulate(r)
    for k, hm in enumerate(HZ_MS):
        q = np.searchsorted(tt, te + hm, "left") - 1
        if q >= 0:
            hz[k] = cmax[q], cmin[q]
    if tt[-1] < te + max(HS) * 60_000 - 60_000:   # the path must cover the longest time stop (within the last minute)
        return None
    kt = {T: np.searchsorted(cmax, T, "right") for T in TS}
    ks = {S: np.searchsorted(-cmin, S, "left") for S in SS}
    for c, (T, S, H) in enumerate(CELLS):
        kH = np.searchsorted(tt, te + H * 60_000, "left")
        a, b = kt[T], ks[S]
        if a < kH and a < b:
            res[c] = EXIT_TAKE, T - FEE_TAKER - FEE_MAKER, tt[a]
        elif b < kH and b <= a:
            res[c] = EXIT_STOP, r[b] - 2 * FEE_TAKER, tt[b]
        else:
            q = max(kH - 1, 0)
            res[c] = EXIT_TIME, r[q] - 2 * FEE_TAKER, te + H * 60_000
    return e, te, res, hz


def bar_outcomes(m, dr, e, o, h, l, c, ok, te, m0):
    """Bar-era rule (prereg): break minute — take if the favorable extreme trades through, stop only if the close is at / beyond;
    later minutes — both inside → stop; stop fill = min(−S, open return) for gaps; time stop = close of minute m + H − 1… (open of m + H)."""
    hmax = max(HS)
    seg = slice(m, m + hmax + 1)
    if m + hmax + 1 > len(h) or not ok[seg].all():
        return None
    f = lambda x: (x[seg] / e - 1.0) * 1e4 * dr  # noqa: E731
    fav = f(h) if dr == 1 else f(l)
    adv = f(l) if dr == 1 else f(h)
    ro, rc = f(o), f(c)
    adv = adv.copy()
    adv[0] = rc[0]                 # break minute: only the close is known to be after the pierce
    res = np.zeros((len(CELLS), 3))
    for ci, (T, S, H) in enumerate(CELLS):
        kind = None
        for k in range(0, H + 1):
            if k == H:
                kind = (EXIT_TIME, ro[k] - 2 * FEE_TAKER, te + H * 60_000)
                break
            st, tk = adv[k] <= -S, fav[k] > T
            if st:
                fill = -S if k == 0 else min(-S, ro[k])
                kind = (EXIT_STOP, fill - 2 * FEE_TAKER, (m0 + m + k) * 60_000)
                break
            if tk:
                kind = (EXIT_TAKE, T - FEE_TAKER - FEE_MAKER, (m0 + m + k) * 60_000)
                break
        res[ci] = kind
    return res


def cmd_events(sym, lvdir, out):
    m0, o, h, l, c, qv, ok = load_bars(sym)
    tk = Ticks(sym)
    defs = {f"H{n}": hn_events(m0, h, l, ok, n) for n in NS}
    defs["L30"] = l30_events(lvdir, sym, m0, h, l, ok)
    t_tick0 = aday(TICK0) * DAY_MS
    rows, cells, hzs, cal = [], [], [], []
    lost = {}
    for dname, evs in defs.items():
        evs.sort()
        busy = {1: -1, -1: -1}
        for m, dr, thr in evs:
            tmin = (m0 + m) * 60_000
            if tmin < busy[dr]:
                lost[dname + "_busy"] = lost.get(dname + "_busy", 0) + 1
                continue
            eb = max(o[m], thr) if dr == 1 else min(o[m], thr)
            bres = bar_outcomes(m, dr, eb, o, h, l, c, ok, tmin, m0)
            if tmin >= t_tick0:
                v = tick_path(tk, tmin, dr, thr, max(HS) * 60_000 + LAT_MS)
                if v is None:
                    lost[dname + "_tick"] = lost.get(dname + "_tick", 0) + 1
                    continue
                t, p, i0 = v
                a = outcomes(t, p, i0, dr)
                il = int(np.searchsorted(t, t[i0] + LAT_MS, "left"))
                b = outcomes(t, p, il, dr) if il < len(t) else None
                if a is None or b is None:
                    lost[dname + "_path"] = lost.get(dname + "_path", 0) + 1
                    continue
                e, te, res, hz = a
                era = 1
                cal.append(bres if bres is not None else np.full((len(CELLS), 3), np.nan))
                lat = b[2]
            else:
                if bres is None:
                    lost[dname + "_bar"] = lost.get(dname + "_bar", 0) + 1
                    continue
                e, te, res, era = eb, tmin, bres, 0
                hz = np.full((len(HZ_MS), 2), np.nan)
                q = slice(m, m + 61)
                f = (h[q] if dr == 1 else l[q]) / e - 1.0
                g = (l[q] if dr == 1 else h[q]) / e - 1.0
                for k, hm in enumerate(HZ_MS):
                    if hm >= 60_000:
                        km = hm // 60_000
                        hz[k] = np.max(f[1:km + 1] * dr) * 1e4, np.min(g[1:km + 1] * dr) * 1e4
                cal.append(np.full((len(CELLS), 3), np.nan))
                lat = np.full((len(CELLS), 3), np.nan)
            ex = np.nanmax(res[:, 2])
            busy[dr] = ex if dname == "L30" else tmin
            rows.append((list(defs).index(dname), dr, era, te, e, thr, qv[m]))
            cells.append(np.stack([res, lat]))
            hzs.append(hz)
    np.savez_compressed(f"{out}/{sym}.npz", defs=np.array(list(defs)), cells_def=np.array(CELLS), hz_ms=np.array(HZ_MS),
                        ev=np.array(rows, dtype=np.float64).reshape(-1, 7), res=np.array(cells).reshape(-1, 2, len(CELLS), 3),
                        hz=np.array(hzs).reshape(-1, len(HZ_MS), 2), cal=np.array(cal).reshape(-1, len(CELLS), 3))
    print(sym, "events", len(rows), "lost", lost, "bad tick days", tk.bad, flush=True)


def cmd_rank(out):
    import glob
    a0, a1 = aday(TICK0), aday(TICK1)
    rows = []
    for f in sorted(glob.glob(f"{M42}/*USDT.m42")):
        sym = os.path.basename(f)[:-4]
        if not os.path.isdir(f"{TICKS}/{sym}"):
            continue
        b, days, _ = B.read_store(f)
        qv, nd = 0, 0
        for d, off, ln in days:
            if a0 <= d <= a1:
                qv += int(B.decode_day(b[off:off + ln])[4].sum())   # qv cumulative per day? decode gives per-minute qv
                nd += 1
        rows.append((qv / 1e5, nd, sym))
    rows.sort(reverse=True)
    with open(out, "w") as fo:
        fo.write("rank,sym,quote_volume_usd,days\n")
        for k, (q, nd, s) in enumerate(rows):
            fo.write(f"{k + 1},{s},{q:.0f},{nd}\n")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "rank":
        cmd_rank(sys.argv[2])
    elif cmd == "events":
        cmd_events(sys.argv[2], sys.argv[3], sys.argv[4])
