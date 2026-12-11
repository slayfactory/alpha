"""TK-990 minute bars + NATR30: reads the merged minute store `<root>/<SYM>.m42` (format: src/breakout/bars42.rs, Python twin tools/p42/bars42.py;
the zstd chunk is decoded with pyarrow because `zstandard` is not installed on srv) and computes the engine's NATR (`src/breakout/data.rs`
`tr_prefix` + `natr_of`) at one minute. Pure reader, no engine, no window grid.

NATR30 of a signal at ms `s`: the 30 closed minute bars `m-30 .. m-1`, m = s // 60000 (the signal minute is NOT used); TR_j = max(h-l, |h-prevc|, |l-prevc|)
(prevc = the close of the last non-empty bar before j; the first bar of a day-0 grid uses h-l) on non-empty bars (o != 0); k = number of non-empty bars,
need 2k >= 30; NATR = sum TR / k / c_{m-1} (a fraction; percent = x 100).
"""
from __future__ import annotations

import struct

import numpy as np

D = 1440
ROOT = "/data/bars/m42"
P = 30


def _unzz(u):
    return (u >> np.uint64(1)).astype(np.int64) ^ -(u & np.uint64(1)).astype(np.int64)


def decode_day(z: bytes) -> np.ndarray:
    """One day chunk -> int64 (5, 1440) = o h l c qv (price e8)."""
    import pyarrow as pa
    raw = np.frombuffer(pa.decompress(z, decompressed_size=5 * 8 * D, codec="zstd"), np.uint8)
    assert raw.size == 5 * 8 * D
    u = raw.reshape(5, 8, D).transpose(0, 2, 1).copy().view("<u8").reshape(5, D)
    do, dh, dl, dc, dq = _unzz(u)
    c = np.cumsum(do + dc)
    o = c - dc
    q = np.cumsum(dq)
    return np.stack([o, np.maximum(o, c) + dh, np.minimum(o, c) - dl, c, q])


class Bars:
    """Minute bars of one coin from the merged store; keeps the last `keep` coins' file bytes in memory."""

    def __init__(self, root: str = ROOT, keep: int = 2):
        self.root, self.keep = root, keep
        self.files: dict = {}
        self.order: list = []
        self.days: dict = {}

    def _file(self, sym: str):
        if sym in self.files:
            return self.files[sym]
        try:
            b = open(f"{self.root}/{sym}.m42", "rb").read()
        except OSError:
            b = None
        idx = None
        if b is not None and b[:4] == b"M42\x01":
            nd, _nf = struct.unpack_from("<II", b, 4)
            idx = {struct.unpack_from("<i", b, 12 + 12 * k)[0]: struct.unpack_from("<II", b, 16 + 12 * k) for k in range(nd)}
        self.files[sym] = (b, idx)
        self.order.append(sym)
        while len(self.order) > self.keep:
            old = self.order.pop(0)
            self.files.pop(old, None)
            for k in [k for k in self.days if k[0] == old]:
                self.days.pop(k)
        return self.files[sym]

    def day(self, sym: str, d: int):
        """(5, 1440) int64 of the UTC day `d` (days since epoch) or None (no store / day missing)."""
        key = (sym, d)
        if key in self.days:
            return self.days[key]
        b, idx = self._file(sym)
        v = None
        if idx is not None and d in idx:
            off, ln = idx[d]
            v = decode_day(b[off:off + ln])
        self.days[key] = v
        return v

    def span(self, sym: str, m0: int, m1: int):
        """Bars of absolute minutes m0 <= m < m1 -> (5, m1 - m0) int64, zero where missing."""
        out = np.zeros((5, max(0, m1 - m0)), np.int64)
        for d in range(m0 // D, (m1 - 1) // D + 1) if m1 > m0 else ():
            x = self.day(sym, d)
            if x is None:
                continue
            a, e = max(m0, d * D), min(m1, (d + 1) * D)
            out[:, a - m0:e - m0] = x[:, a - d * D:e - d * D]
        return out


def natr_from_bars(o, h, l, c, prevc0: int = 0):
    """Engine NATR at the LAST of `P` + lead bars: arrays of the bars `m-P-lead .. m-1` (oldest first); returns the fraction or None.
    Bars before the last P only seed `prevc` (the engine's prefix keeps prevc across empty bars)."""
    n = len(c)
    prevc = prevc0
    sum_tr, k = 0, 0
    for j in range(n):
        if o[j] == 0:
            continue
        tr = h[j] - l[j]
        if prevc != 0:
            tr = max(tr, abs(h[j] - prevc), abs(l[j] - prevc))
        prevc = int(c[j])
        if j >= n - P:
            sum_tr += int(tr)
            k += 1
    if k * 2 < P or c[n - 1] == 0:
        return None
    return sum_tr / k / float(c[n - 1])


def natr_at(bars: Bars, sym: str, sig_ms: int, lead: int = 60):
    """NATR30 (fraction) for a signal at `sig_ms`: bars m-30-lead .. m-1, m = sig_ms // 60000."""
    m = sig_ms // 60000
    x = bars.span(sym, m - P - lead, m)
    return natr_from_bars(x[0], x[1], x[2], x[3])
