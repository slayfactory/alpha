"""TK-1107: a minimal reader of the stored `.m42` minute store (format: src/breakout/bars42.rs) and the engine's NATR (src/breakout/data.rs `natr_of`).

`zstd` command line for the day chunks (no python zstd on srv).  Prices are x1e8 integers as stored.
"""
import struct
import subprocess

import numpy as np

_cache = {}


def _index(path):
    if path not in _cache:
        b = open(path, "rb").read()
        assert b[:4] == b"M42\x01", path
        nd, _nf = struct.unpack_from("<II", b, 4)
        idx = {}
        for i in range(nd):
            d, off, ln = struct.unpack_from("<iII", b, 12 + 12 * i)
            idx[d] = (off, ln)
        _cache[path] = (b, idx)
    return _cache[path]


def day_ohlc(path, abs_day):
    """(o, h, l, c) int64 arrays of 1440 minutes of the UTC day, 0 where the minute has no bar; None if the day is absent."""
    b, idx = _index(path)
    if abs_day not in idx:
        return None
    off, ln = idx[abs_day]
    raw = subprocess.run(["zstd", "-dc"], input=b[off:off + ln], capture_output=True, check=True).stdout
    a = np.frombuffer(raw, dtype=np.uint8).reshape(5, 8, 1440)
    v = np.zeros((5, 1440), dtype=np.uint64)
    for k in range(8):
        v |= a[:, k, :].astype(np.uint64) << np.uint64(8 * k)
    s = (v >> np.uint64(1)).astype(np.int64) ^ (-(v & np.uint64(1)).astype(np.int64))
    d_o, d_h, d_l, d_c, _ = s
    o = np.zeros(1440, dtype=np.int64)
    h, l, c = o.copy(), o.copy(), o.copy()
    prev = 0
    for i in range(1440):
        o[i] = prev + d_o[i]
        c[i] = o[i] + d_c[i]
        h[i] = max(o[i], c[i]) + d_h[i]
        l[i] = min(o[i], c[i]) - d_l[i]
        prev = c[i]
    return o, h, l, c


def natr30(path, ent_ms, p=30):
    """NATR (fraction of the price) over the p last closed minutes before the minute of `ent_ms`; nan if fewer than p/2 bars with data.
    TR of a bar = max(h - l, |h - prev close|, |l - prev close|), prev close = the last known close (engine `tr_prefix`)."""
    m = ent_ms // 60000 - 1  # the last closed minute
    d0 = (m - p) // 1440
    bars = []
    for ad in range(d0, m // 1440 + 1):
        r = day_ohlc(path, ad)
        if r is None:
            bars.append(tuple(np.zeros(1440, dtype=np.int64) for _ in range(4)))
        else:
            bars.append(r)
    o = np.concatenate([x[0] for x in bars])
    h = np.concatenate([x[1] for x in bars])
    l = np.concatenate([x[2] for x in bars])
    c = np.concatenate([x[3] for x in bars])
    base = d0 * 1440
    lo, hi = m - p + 1 - base, m - base
    prevc = 0
    # prev close before the window: the last known close before lo (look back inside the loaded span)
    for i in range(lo - 1, -1, -1):
        if o[i] != 0:
            prevc = c[i]
            break
    tr_sum, k = 0, 0
    for i in range(lo, hi + 1):
        if o[i] == 0:
            continue
        tr = h[i] - l[i]
        if prevc:
            tr = max(tr, abs(h[i] - prevc), abs(l[i] - prevc))
        prevc = c[i]
        tr_sum += tr
        k += 1
    if k * 2 < p or o[hi] == 0:
        return float("nan")
    return tr_sum / (k * c[hi])
