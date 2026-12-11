#!/usr/bin/env python3
"""TK-985 amendment 10 (PS-1347 / PS-1348): the tape of the event rules — per trade of the two lines, 1-s bars from the tick store + BTCUSDT minutes + liquidations.

  python3 ev_tape.py <p3 run root> <out dir> [--per-store N] [--windows y08,m01,...] [--shard i/n] [--keys sym-sig,...]     (srv; numpy + pyarrow; no pandas)

Trades: base cells `x_e25_cn` (K0N + e) and `k5n_e25` (K5N + e) of `<root>/<w>/<cell>/short-{trades,lots,orders,setup}.csv`, 16 windows (amendment 6);
a trade = one row per (window, sym, level, signal); first-come flag per cell as TK-983 `slots_check.first_come` (sorted by (entry, sym), kept when entry >= the exit of the last kept).
Only trades with fc = 1 in at least one line are extracted; an identical K0N / K5N trade (same outcome) is one record, line = both.
Times in the engine files are ms from the window start T0; here every time is absolute ms (UTC). Money = engine net x 5 (as lib / dump3).

Tape (format v2 `.tk`, `src/breakout/store.rs`; decoder = `tools/p42/tk701_tape.py` `_decode_a` / `_decode_q`; the store is proven: no zip cross-check, no size / mtime test):
  windows y08..y12 -> the 2025 store (`$P42_TICKS25` = /data/tk904/w/ticks, days 28.06-31.12.2025), the others -> /data/p42-tk599/tick-store; a day missing in the
  primary root is looked up in the other one (the 31.12 -> 01.01 border); days >= 2026-11-14 are NEVER opened (isolation, C4): a trade entering on or after that day is
  `iso` (no bars), a trade that enters before and exits after it is `cut` (C2).
Bars (1 s, grid = whole seconds, bar k covers [(b0 + k) * 1000, (b0 + k + 1) * 1000), b0 = sig // 1000 - 1800, n bars up to min(exit + 15 min, 2026-11-14 00:00)):
  hi, lo, first, last (price e8; an empty second carries the last price, cnt = 0), bv / sv = taker-buy / taker-sell notional (price x qty, quote units), qty (base),
  cnt, ok (the day of this second was readable), xp / xt (n + 1 values, index j = the boundary at the START of bar j: price / time of the first trade strictly after
  start_j + 4 ms = the counterfactual fill `latx` of a rule that fires at that boundary; 0 when the tape holds no later trade),
  liq_long / liq_short (CHD notional of the coin per second; side SELL = a long liquidated, any other side = a short liquidated), liq_long_n (number of long-liquidation prints of the
  coin per second, amendment 13 / E8 cluster), liq_ok (the hour file exists and is not a dead stream),
  BTCUSDT minute closes (btc_m0 = first minute index since epoch, btc_c e8, btc_ok) over [sig - 60 min, exit];
  btc_liq_short / btc_liq_ok (amendment 13 / E4): BTCUSDT short-liquidation notional (side BUY = a short liquidated, mirrored from the coin: not SELL) per minute of the same grid as
  btc_c, and the coverage flag of that minute (the hour file exists and is not a dead stream; an uncovered minute is NOT «no liquidations»).
Out: <out>/<sym>-<sig>.npz and <out>/meta.jsonl (one line per (trade, line) record: ids, outcome, level, compact order log, tape status).
"""
from __future__ import annotations

import csv
import datetime as dt
import functools
import json
import os
import struct
import sys
import time

import numpy as np

try:  # the decoder is jitted on srv; the unit tests need no numba
    import numba
    _jit = numba.njit(cache=True)
except Exception:  # pragma: no cover
    def _jit(f):
        return f

DAY_MS = 86_400_000
UTC = dt.timezone.utc
HEAD_LEN = 96
F_PX_INEXACT, F_QTY_BAD, F_QTY_F64 = 1, 2, 4
LAST_MS = int(dt.datetime(2026, 11, 14, tzinfo=UTC).timestamp() * 1000)    # isolation: tick days >= 14.11.2026 are never opened
PRE_MS = 1_800_000
POST_MS = 900_000
BTC_PRE_MS = 3_600_000
LATX = 4
ROOT25 = os.environ.get("P42_TICKS25", "/data/tk904/w/ticks")
ROOT26 = os.environ.get("P42_TICKS26", "/data/p42-tk599/tick-store")
LIQ_ROOT = os.environ.get("TK985_LIQ", "/data/tk931/liq/all")
CELLS = (("K0N", "x_e25_cn"), ("K5N", "k5n_e25"))

# window -> (T0, first owned entry day, last owned entry day); as /data/tk960/code/cmp.py W25 + W26 restricted to the 16 windows of amendment 6
WINDOWS = {
    "y08": ("2025-07-12", "2025-08-01", "2025-08-31"), "y09": ("2025-08-12", "2025-09-01", "2025-09-30"), "y10": ("2025-09-11", "2025-10-01", "2025-10-31"),
    "y11": ("2025-10-12", "2025-11-01", "2025-11-30"), "y12": ("2025-11-11", "2025-12-01", "2025-12-31"),
    "m01": ("2025-12-12", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28"), "m03": ("2026-02-09", "2026-03-01", "2026-03-31"),
    "m04": ("2026-03-12", "2026-04-01", "2026-04-30"), "m05": ("2026-04-11", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
    "wa": ("2026-06-17", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24"), "wc": ("2026-09-01", "2026-09-25", "2026-11-13"),
    "n1": ("2026-10-25", "2026-11-14", "2026-11-24"), "fwd": ("2026-11-05", "2026-11-25", "2026-12-04"),
}
FWD_FORCED_AFTER = "2026-12-03"
W2025 = ("y08", "y09", "y10", "y11", "y12")


def ms_of(d: str) -> int:
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=UTC).timestamp() * 1000)


def day_str(t_ms: int) -> str:
    return dt.datetime.fromtimestamp(t_ms / 1000, UTC).date().isoformat()


def period_of(w: str) -> str:
    return "2025" if w in W2025 else "2026"


# ───────────────────────────── trades ─────────────────────────────

KEEP_ROLES = {("e1", "fill"), ("e2", "place"), ("e2", "fill"), ("e2", "cancel"), ("stop", "place"), ("stop", "reprice"), ("stop", "fill"), ("take", "fill"), ("rt", "fill")}


def load_cell(root: str, cell: str, windows=None) -> list[dict]:
    """All owned trades of a cell, absolute ms, money = engine net x 5, compact order log, level price; rows sorted by (entry, sym) with the first-come flag `fc`."""
    out = []
    for w in (windows or WINDOWS):
        t0, lo, hi = WINDOWS[w]
        b = ms_of(t0)
        p = f"{root}/{w}/{cell}"
        if not os.path.exists(f"{p}/short-trades.csv"):
            continue
        orders: dict[tuple, list] = {}
        for r in csv.DictReader(open(f"{p}/short-orders.csv", encoding="utf-8")):
            role = "take" if r["role"].startswith("take") else r["role"]
            if (role, r["event"]) not in KEEP_ROLES:
                continue
            aux = int(r["aux_ms"])
            orders.setdefault((r["sym"], r["level"], r["sig_ms"]), []).append(
                [int(r["lot"]), role, r["event"], b + int(r["ms"]), int(r["px_e8"]), int(r["size_u"]), r["note"], b + aux if aux else 0])
        levels = {}
        for r in csv.DictReader(open(f"{p}/short-setup.csv", encoding="utf-8")):
            if r["role"] == "level":
                levels[(r["sym"], r["level"], r["sig_ms"])] = int(r["px_e8"])
        for r in csv.DictReader(open(f"{p}/short-trades.csv", encoding="utf-8")):
            ent = b + int(r["entry_ms"])
            d = day_str(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > FWD_FORCED_AFTER and r["kind"] == "forced":
                continue
            k = (r["sym"], r["level"], r["sig_ms"])
            pnl = float(r["net"]) * 5
            out.append(dict(w=w, sym=r["sym"], level=int(r["level"]), sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d, mo=d[:7],
                            period=period_of(w), kind=r["kind"], pnl=pnl, gross=float(r["gross"]) * 5, fees=float(r["fees"]) * 5, fund=float(r["funding"]) * 5,
                            cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small", ent_px=int(r["entry_px_e8"]), level_e8=levels.get(k, 0),
                            orders=orders.get(k, [])))
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    for r in out:                      # first-come (TK-983 slots_check.first_come)
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy = r["ext"]
    return out


def records(root: str, windows=None) -> list[dict]:
    """One record per (trade, line group): fc0 / fc5 = first-come flag in K0N / K5N (None = the cell has no such trade); only records with a flag = 1 are kept."""
    cells = {name: {(r["w"], r["sym"], r["level"], r["sig"]): r for r in load_cell(root, cell, windows)} for name, cell in CELLS}
    keys = sorted(set(cells["K0N"]) | set(cells["K5N"]))
    out = []
    for k in keys:
        a, c = cells["K0N"].get(k), cells["K5N"].get(k)
        same = a is not None and c is not None and (a["ent"], a["ext"], a["pnl"], a["kind"]) == (c["ent"], c["ext"], c["pnl"], c["kind"])
        groups = [("both", a, a["fc"], c["fc"])] if same else [x for x in (("K0N", a, a["fc"] if a else None, None), ("K5N", c, None, c["fc"] if c else None)) if x[1] is not None]
        for line, r, f0, f5 in groups:
            if not ((f0 == 1) or (f5 == 1)):
                continue
            rec = {kk: v for kk, v in r.items() if kk != "fc"}
            rec.update(line=line, fc0=f0, fc5=f5, id=f"{r['sym']}-{r['sig']}")
            out.append(rec)
    return out


# ───────────────────────────── store reader (format v2) ─────────────────────────────

@_jit
def _decode_a(raw, n, day_base):
    """Block A -> (t absolute ms, price e8, bm 0/1, ok). (tk701_tape.py, unchanged)"""
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    bm = np.empty(n, np.uint8)
    m = raw.shape[0]
    if m < 16:
        return t, p, bm, False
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
                return t, p, bm, False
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
                return t, p, bm, False
            c = raw[i]
            i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        if off >= 86_400_000:
            return t, p, bm, False
        t[k] = day_base + off
        p[k] = px
        bm[k] = np.uint8(w & np.uint64(1))
    return t, p, bm, i == m


@_jit
def _decode_q(raw, n, step):
    """Block Q -> quantity as an integer in units of 10^-qty_dec (varint x step), ok. (tk701_tape.py, unchanged)"""
    q = np.empty(n, np.uint64)
    m = raw.shape[0]
    i = 0
    for k in range(n):
        z = np.uint64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return q, False
            c = raw[i]
            i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        q[k] = z * np.uint64(step)
    return q, i == m


def read_day_file(path: str, day: int):
    """One `.tk` day -> (t ms, price e8, notional, taker_buy) or None (missing / not v2 / flagged / bad block). No zip, no size / mtime test."""
    import pyarrow as pa
    try:
        with open(path, "rb") as f:
            head = f.read(HEAD_LEN)
            if len(head) < HEAD_LEN or head[:4] != b"TK42":
                return None
            ver, _size, _ms, _mn, n = struct.unpack_from("<IQqII", head, 4)
            if ver != 2:
                return None
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if flags & (F_PX_INEXACT | F_QTY_BAD | F_QTY_F64) or qty_dec > 18:
                return None
            body = f.read(comp_a)
            qbody = f.read(comp_q)
        if len(body) != comp_a or len(qbody) != comp_q:
            return None
        t, p, bm, ok = _decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, day * DAY_MS)
        if not ok:
            return None
        q, ok = _decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
        if not ok:
            return None
    except (OSError, pa.ArrowInvalid):
        return None
    qty = q.astype(np.float64) / (10.0 ** qty_dec)
    return t, p, p.astype(np.float64) / 1e8 * qty, bm == 0


class Store:
    """Days of one coin from the primary root of a window family (other root as the fallback per day); LRU by day. `status[d]` = 'ok' | 'missing' | 'bad' | 'iso'."""

    def __init__(self, primary: str, secondary: str, keep: int = 3, reader=read_day_file):
        self.roots, self.keep, self.reader = (primary, secondary), keep, reader
        self.cache: dict = {}
        self.order: list = []
        self.status: dict = {}

    def day(self, sym: str, d: int):
        key = (sym, d)
        if key in self.cache:
            return self.cache[key]
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=int(d))).isoformat()
        if d * DAY_MS >= LAST_MS:
            v, st = None, "iso"                         # never opened
        else:
            v, st = None, "missing"
            for root in self.roots:
                path = f"{root}/{sym}/{sym}-{date}.tk"
                if os.path.exists(path):
                    v = self.reader(path, d)
                    st = "ok" if v is not None else "bad"
                    if v is not None:
                        break
        self.status[key] = st
        self.cache[key] = v
        self.order.append(key)
        while len(self.order) > self.keep:
            self.cache.pop(self.order.pop(0), None)
        return v

    def span(self, sym: str, a: int, b: int):
        """Trades with a <= t < b (b clipped to the isolation line): (T, P, V, B, ok_days dict day -> bool)."""
        b = min(b, LAST_MS)
        ts, ps, vs, bs, okd = [], [], [], [], {}
        for d in (range(a // DAY_MS, (b - 1) // DAY_MS + 1) if b > a else ()):
            x = self.day(sym, d)
            okd[d] = x is not None
            if x is None:
                continue
            t, p, v, bb = x
            i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "left")
            ts.append(t[i0:i1]); ps.append(p[i0:i1]); vs.append(v[i0:i1]); bs.append(bb[i0:i1])
        if not ts:
            return np.empty(0, np.int64), np.empty(0, np.int64), np.empty(0), np.empty(0, bool), okd
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(vs), np.concatenate(bs), okd


# ───────────────────────────── bars ─────────────────────────────

def make_bars(T, P, V, B, b0: int, n: int, okd: dict | None = None) -> dict:
    """1-s bars of the ticks T (ms, sorted) over seconds b0 .. b0 + n - 1 (see the module docstring). Pure numpy; the unit tests feed synthetic ticks."""
    bounds = (b0 + np.arange(n + 1, dtype=np.int64)) * 1000
    idx = np.searchsorted(T, bounds, "left")
    cnt = np.diff(idx)
    nz = cnt > 0
    last = np.zeros(n, np.int64)
    first = np.zeros(n, np.int64)
    hi = np.zeros(n, np.int64)
    lo = np.zeros(n, np.int64)
    bv = np.zeros(n)
    sv = np.zeros(n)
    qty = np.zeros(n)
    if nz.any():
        Pw, Vw, Bw = P[: idx[-1]], V[: idx[-1]], B[: idx[-1]]
        st = idx[:-1][nz]
        hi[nz] = np.maximum.reduceat(Pw, st)
        lo[nz] = np.minimum.reduceat(Pw, st)
        first[nz] = Pw[st]
        last[nz] = Pw[idx[1:][nz] - 1]
        bv[nz] = np.add.reduceat(np.where(Bw, Vw, 0.0), st)
        sv[nz] = np.add.reduceat(np.where(Bw, 0.0, Vw), st)
        qty[nz] = np.add.reduceat(Vw / (Pw / 1e8), st)
        ptr = np.maximum.accumulate(np.where(nz, np.arange(n), -1))   # empty second: carry the last price of the previous non-empty one
        ptr = np.where(ptr < 0, np.argmax(nz), ptr)                    # leading empty seconds: the first price of the window
        carry = last[ptr]
        e = ~nz
        last[e] = first[e] = hi[e] = lo[e] = carry[e]
    ok = np.ones(n, bool)
    if okd is not None:
        sec_day = (b0 + np.arange(n, dtype=np.int64)) // 86_400
        for d, good in okd.items():
            if not good:
                ok[sec_day == d] = False
    ix = np.searchsorted(T, bounds + LATX, "right")
    have = ix < len(T)
    xp = np.zeros(n + 1, np.int64)
    xt = np.zeros(n + 1, np.int64)
    xp[have] = P[ix[have]]
    xt[have] = T[ix[have]]
    return dict(b0=np.int64(b0), hi=hi, lo=lo, first=first, last=last, bv=bv, sv=sv, qty=qty, cnt=cnt.astype(np.int32), ok=ok, xp=xp, xt=xt)


def minute_closes(T, P, day: int) -> np.ndarray:
    """Last price of every minute of the day (e8; an empty minute carries the previous one; 0 before the first trade)."""
    bounds = day * DAY_MS + np.arange(1441, dtype=np.int64) * 60_000
    idx = np.searchsorted(T, bounds, "left")
    c = np.zeros(1440, np.int64)
    cur = 0
    for m in range(1440):
        if idx[m + 1] > idx[m]:
            cur = P[idx[m + 1] - 1]
        c[m] = cur
    return c


def btc_minutes(store: Store, a: int, b: int, cache: dict):
    """BTCUSDT minute closes over the minutes of [a, b): (m0, close e8, ok)."""
    m0, m1 = a // 60_000, (min(b, LAST_MS) - 1) // 60_000
    if m1 < m0:
        return m0, np.zeros(0, np.int64), np.zeros(0, bool)
    closes, oks = [], []
    for d in range(m0 * 60_000 // DAY_MS, m1 * 60_000 // DAY_MS + 1):
        key = ("BTCUSDT", d, id(store.roots))
        if key not in cache:
            x = store.day("BTCUSDT", d)
            cache[key] = (minute_closes(x[0], x[1], d), True) if x is not None else (np.zeros(1440, np.int64), False)
            if len(cache) > 8:
                cache.pop(next(iter(cache)))
        c, good = cache[key]
        lo_m, hi_m = max(m0, d * 1440), min(m1, d * 1440 + 1439)
        closes.append(c[lo_m - d * 1440: hi_m - d * 1440 + 1])
        oks.append(np.full(hi_m - lo_m + 1, good))
    c = np.concatenate(closes)
    for i in range(1, len(c)):                                      # a minute without a close (day start before the first trade) carries the previous one
        if c[i] == 0:
            c[i] = c[i - 1]
    return m0, c, np.concatenate(oks)


@functools.lru_cache(maxsize=4)
def _hour_table(path: str):
    """the hour file of all coins (cached: the coin and BTCUSDT of one trade read the same hour)."""
    import pyarrow.parquet as pq
    return pq.read_table(path, columns=["sym", "side", "event_time", "notional"])


def read_liq_hour(path: str, sym: str):
    """(rows in the hour file, {side, event_time, notional} of the coin; the clock is the print's own E = event_time, critic round 18 A1: from 14.04.2026 E = T + 1.0 s median) — a file with no row at all is a dead stream (TK-931)."""
    import pyarrow.compute as pc
    tb = _hour_table(path)
    if tb.num_rows == 0:
        return 0, None
    return tb.num_rows, tb.filter(pc.equal(tb["sym"], sym)).to_pydict()


def liq_arrays(sym: str, b0: int, n: int, root: str = LIQ_ROOT, reader=read_liq_hour):
    """CHD liquidations of the coin per second: (long, short, ok, long_n). A missing hour file or a file without any row (dead stream, TK-931) = not ok.
    long / short = notional (side SELL = a long liquidated, any other side = a short liquidated); long_n = the number of long-liquidation prints of the second (amendment 13, E8 cluster)."""
    lng, sht, ok, cnt = np.zeros(n), np.zeros(n), np.zeros(n, bool), np.zeros(n)
    a, e = b0 * 1000, (b0 + n) * 1000
    h = a // 3_600_000 * 3_600_000
    while h < e:
        name = dt.datetime.fromtimestamp(h / 1000, UTC).strftime("%Y-%m-%d_%H")
        path = f"{root}/{name}.parquet"
        lo_s, hi_s = max(h, a) // 1000 - b0, min(h + 3_600_000, e) // 1000 - b0
        if os.path.exists(path):
            rows, d = reader(path, sym)
            if rows > 0:
                ok[lo_s:hi_s] = True
                for s, tt, nt in zip(d["side"], d["event_time"], d["notional"]):
                    k = tt // 1000 - b0
                    if 0 <= k < n:
                        if s == "SELL":
                            lng[k] += nt
                            cnt[k] += 1
                        else:
                            sht[k] += nt
        h += 3_600_000
    return lng, sht, ok, cnt


def btc_liq_minutes(m0: int, n: int, **kw):
    """BTCUSDT short-liquidation notional per minute (amendment 13, E4): minutes m0 .. m0 + n - 1 (the grid of `btc_minutes`) -> (notional, ok) of length n;
    the seconds of `liq_arrays('BTCUSDT')` summed per minute, a minute is ok only if every second of it is (the hour file of the minute exists and has rows)."""
    if n <= 0:
        return np.zeros(0), np.zeros(0, bool)
    _lng, sht, ok, _cnt = liq_arrays("BTCUSDT", m0 * 60, n * 60, **kw)
    return sht.reshape(n, 60).sum(axis=1), ok.reshape(n, 60).all(axis=1)


# ───────────────────────────── one trade ─────────────────────────────

def extract(rec: dict, store: Store, out_dir: str, btc_cache: dict, ends: dict | None = None) -> dict:
    """Write <out>/<id>.npz for the record; return the meta line (record without the huge parts + the tape status)."""
    meta = {k: v for k, v in rec.items()}
    sig, ext = rec["sig"], rec["ext"]
    end_want = (ends or {}).get(rec["id"], ext) + POST_MS
    b0 = (sig - PRE_MS) // 1000
    end = min(end_want, LAST_MS)
    n = max(0, (end - b0 * 1000) // 1000)
    iso = rec["ent"] >= LAST_MS
    meta.update(b0=int(b0), n=int(n), iso=bool(iso), cut=bool(not iso and ext >= (b0 + n) * 1000), miss_days=[], liq_miss_s=0)
    if iso or n == 0:
        meta.update(iso=True, n=0)
        return meta
    T, P, V, B, okd = store.span(rec["sym"], b0 * 1000, (b0 + n) * 1000)
    bars = make_bars(T, P, V, B, b0, n, okd)
    lng, sht, lok, lcn = liq_arrays(rec["sym"], b0, n)
    bm0, bc, bok = btc_minutes(store, sig - BTC_PRE_MS, min(ext, LAST_MS - 1) + 1, btc_cache)
    bls, blo = btc_liq_minutes(int(bm0), len(bc))
    np.savez_compressed(f"{out_dir}/{rec['id']}.npz", **bars, liq_long=lng, liq_short=sht, liq_ok=lok, liq_long_n=lcn, btc_m0=np.int64(bm0), btc_c=bc, btc_ok=bok,
                        btc_liq_short=bls, btc_liq_ok=blo)
    meta.update(miss_days=sorted(int(d) for d, g in okd.items() if not g), liq_miss_s=int((~lok).sum()), ticks=int(len(T)), bars_nonempty=int((bars["cnt"] > 0).sum()),
                btc_minutes=int(len(bc)), btc_missing=int((~bok).sum()), btc_liq_missing=int((~blo).sum()))
    return meta


def main(argv):
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("root")
    ap.add_argument("out")
    ap.add_argument("--per-store", type=int, default=0, help="smoke: at most N records per store family (no counts are read)")
    ap.add_argument("--windows", default="")
    ap.add_argument("--shard", default="0/1")
    ap.add_argument("--keys", default="")
    a = ap.parse_args(argv)
    os.makedirs(a.out, exist_ok=True)
    wl = a.windows.split(",") if a.windows else None
    recs = records(a.root, wl)
    if a.keys:
        want = set(a.keys.split(","))
        recs = [r for r in recs if r["id"] in want]
    if a.per_store:
        keep, seen = [], {"25": 0, "26": 0}
        for r in recs:
            f = "25" if r["w"] in W2025 else "26"
            if not (r["ent"] >= LAST_MS) and seen[f] < a.per_store:
                seen[f] += 1
                keep.append(r)
        recs = keep
    i, nsh = (int(x) for x in a.shard.split("/"))
    ends = {}
    for r in recs:
        ends[r["id"]] = max(ends.get(r["id"], 0), r["ext"])
    recs = sorted(recs, key=lambda r: (r["w"] in W2025, r["sym"], r["sig"]))
    recs = [r for j, r in enumerate(recs) if j % nsh == i]
    stores = {"25": Store(ROOT25, ROOT26), "26": Store(ROOT26, ROOT25)}
    cache: dict = {}
    t0 = time.time()
    path = f"{a.out}/meta.jsonl" if nsh == 1 else f"{a.out}/meta-{i}.jsonl"
    with open(path, "w", encoding="utf-8") as fh:
        for r in recs:
            m = extract(r, stores["25" if r["w"] in W2025 else "26"], a.out, cache, ends)
            fh.write(json.dumps(m, ensure_ascii=False) + "\n")
            fh.flush()
            print(r["id"], r["w"], r["line"], "n", m["n"], "iso", m["iso"], "cut", m["cut"], "miss_days", m["miss_days"], "ticks", m.get("ticks"), "nonempty", m.get("bars_nonempty"),
                  "btc_miss", m.get("btc_missing"), "liq_miss_s", m["liq_miss_s"], "btc_liq_miss", m.get("btc_liq_missing"), flush=True)
    print("done", len(recs), "records", round(time.time() - t0, 1), "s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
