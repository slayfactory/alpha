#!/usr/bin/env python3
"""TK-1045 (PS-1385) shared pieces: the setup pool of the base cell, BTC minute closes of the whole period, the post-touch exits of the far part (H1 / H2 / H3 / H0).

Pool = every owned-day setup row of the base `x_e25_cn` in the 14 windows that hold entries <= 13.11.2026 (y08..y12, m01..m06, wa, wb, wc; n1 / fwd own only later days: 0 seen rows),
absolute ms, first-come flag `fc` by `ev_tape.load_cell`. Every tick read goes through `ev_tape.Store` (isolation: days >= 14.11.2026 are never opened).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python -c "import common45"
"""
import os

import numpy as np

import ev_tape as T

MIN = 60_000
HOUR = 3_600_000
DAY = 86_400_000
LAT = 4
R_PCT = 2.5
RUN = "/data/tk1024/run"
BASE = "x_e25_cn"
WINS = ("y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc")
LAST_DAY = "2026-11-13"
STORES = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
OUT = os.environ.get("T45_OUT", "/data/tk1045/out")


def pool():
    """all owned-day setup rows of the base cell, entries <= 13.11.2026 (626 expected; 615 first-come)."""
    rows = [r for r in T.load_cell(RUN, BASE, windows=WINS) if r["day"] <= LAST_DAY]
    for r in rows:
        r["per"] = r["period"]
    return rows


def btc_minute_array(path=None):
    """BTCUSDT minute closes (e8) of every minute 2025-06-28 .. 2026-11-13 (carry forward over empty minutes and day starts): (m0, closes, ok-per-day mask). Cached as npy."""
    path = path or f"{OUT}/btc_min.npz"
    if os.path.exists(path):
        z = np.load(path)
        return int(z["m0"]), z["c"]
    d0 = T.ms_of("2025-06-28") // DAY
    d1 = T.ms_of(LAST_DAY) // DAY
    cs = []
    for d in range(d0, d1 + 1):
        st = STORES["2025"] if d * DAY < T.ms_of("2026-01-01") else STORES["2026"]
        x = st.day("BTCUSDT", d)
        cs.append(T.minute_closes(x[0], x[1], d) if x is not None else np.zeros(1440, np.int64))
    c = np.concatenate(cs)
    for i in range(1, len(c)):
        if c[i] == 0:
            c[i] = c[i - 1]
    np.savez_compressed(path, m0=d0 * 1440, c=c)
    return d0 * 1440, c


def minute_closes_from_ticks(t, p, a_min, n):
    b = (a_min + np.arange(n + 1, dtype=np.int64)) * MIN
    ix = np.searchsorted(t, b, "left")
    c = np.zeros(n, np.int64)
    cur = 0
    for k in range(n):
        if ix[k + 1] > ix[k]:
            cur = int(p[ix[k + 1] - 1])
        c[k] = cur
    return c


def bar_closes(t, p, j0, n, offset_ms=0):
    """last print before the end of each bar j0 .. j0+n-1; bars are HOUR long, aligned at `offset_ms` (carry forward; 0 before the first print)."""
    b = offset_ms + (j0 + np.arange(n + 1, dtype=np.int64)) * HOUR
    ix = np.searchsorted(t, b, "left")
    c = np.zeros(n, np.int64)
    cur = 0
    for k in range(n):
        if ix[k + 1] > ix[k]:
            cur = int(p[ix[k + 1] - 1])
        c[k] = cur
    return c


def sma_series(cl, p):
    """SMA over p bars incl. the current; 0 where fewer than p valid (non-zero) closes."""
    n = len(cl)
    out = np.zeros(n)
    for i in range(p - 1, n):
        w = cl[i - p + 1:i + 1]
        if (w > 0).all():
            out[i] = w.mean()
    return out


def first_ge(t, p, thr, i0=0):
    """index of the first print >= thr at or after i0; -1 when none."""
    seg = p[i0:] >= thr
    return i0 + int(np.argmax(seg)) if seg.any() else -1


def first_le(t, p, thr, i0=0):
    seg = p[i0:] <= thr
    return i0 + int(np.argmax(seg)) if seg.any() else -1


def post_touch(t, p, a, e, k, cap_ms, sma_p=20, off_ms=0, hist_h=62):
    """Raw coin path from the lot-0 fill `a` (ms) at price e (e8): the +kR touch (first print <= e x (1 - k x 2,5 %)) and the exits of the four arms after it.
    Arms (decision moments; the engine / model adds the exit latency): H1 = first 1-h bar close >= SMA(sma_p) at the touch bar's close or later (bars aligned at `off_ms`, UTC hours at 0),
    H2 = distance trail 1,5R (3,75 % of the fill) above the running low since the touch, H3 = the touch itself, H0 = the cap. Returns None when no touch inside [a, a + cap_ms].
    Each arm = (decision ms, price index of the first print >= decision + LAT in the array, or -1 when the path ends first); H1 decision None = no bar close inside the cap."""
    end = a + cap_ms
    i0 = int(np.searchsorted(t, a, "left"))
    i1 = int(np.searchsorted(t, end, "right"))
    if i1 <= i0:
        return None
    lo = e * (1 - k * R_PCT / 100)
    it = first_le(t, p, lo, i0)
    if it < 0 or it >= i1:
        return None
    tt = int(t[it])
    res = dict(touch_i=it, touch_ms=tt, touch_px=int(p[it]), i_end=i1)
    # H2: trail from the running low since the touch
    dist = e * 0.0375
    runlow = np.minimum.accumulate(p[it:i1])
    hit = p[it:i1] >= runlow + dist
    res["h2_i"] = it + int(np.argmax(hit)) if hit.any() else -1
    # H1: bar closes
    j_t = (tt - off_ms) // HOUR
    nb = int((end - off_ms) // HOUR - j_t + 1) + sma_p + 1
    j0 = j_t - sma_p
    cl = bar_closes(t[: i1], p[: i1], j0, nb, off_ms)
    sma = sma_series(cl, sma_p)
    h1 = None
    for i in range(sma_p, nb):
        close_ms = off_ms + (j0 + i + 1) * HOUR
        if close_ms > end:
            break
        if sma[i] > 0 and cl[i] >= sma[i]:
            h1 = close_ms
            break
    res["h1_ms"] = h1
    return res


def first_at_or_after(t, ms, i_from=0):
    return int(np.searchsorted(t, ms, "left")) if i_from == 0 else i_from + int(np.searchsorted(t[i_from:], ms, "left"))
