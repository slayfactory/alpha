#!/usr/bin/env python3
"""TK-955: one coin-hour file = columnar ints, each column transformed, narrowed to the smallest int type, the whole blob zstd.

Per-column ops (a string of tokens, applied in this order; decoded in reverse):
  d      delta to the previous row (first value as is);
  D:<c>  delta to the previous row with the same value of column <c> (decoded earlier: <c> must come first in cols);
  g      divide by the gcd of the column (stored in the header);
  s      byte shuffle: the bytes of the narrowed ints stored plane by plane (low bytes of all rows, then the next byte, …).
Layout: b"TK955" · u32 header length · header JSON {meta, cols: [[name, dtype, n, ops, gcd], …]} · zstd(column bytes, concatenated).
Version 1 files (header cols [name, dtype, n, delta 0/1]) still read.
"""
import json
import struct

import numpy as np
import zstandard

MAGIC = b"TK955"
MAGIC1 = b"TK955"
LEVEL = 16  # zstd 16: +1,6 % bytes vs 19 at a third of the compress time (sample 08.12: 3,20 vs 3,15 MB, 4,4 vs 13,1 s per coin-hour)
# the TK-955 coin-hour columns (sample 07.12: −20 % vs plain delta + zstd 19; sizes are 60 % of the bytes)
ENC = dict(bt="d", bp="D:bk s", bq="g s", tt="d", tid="d", tp="d", tq="g s", lt="d")


def narrow(a):
    if a.dtype == bool:
        return a.astype(np.uint8)
    if not len(a):
        return a.astype(np.int8)
    lo, hi = int(a.min()), int(a.max())
    for dt in (np.int8, np.int16, np.int32, np.int64):
        ii = np.iinfo(dt)
        if ii.min <= lo and hi <= ii.max:
            return a.astype(dt)
    raise OverflowError


def _gdelta(a, by):
    x = np.empty_like(a)
    for v in np.unique(by):
        m = by == v
        x[m] = np.diff(a[m], prepend=np.int64(0))
    return x


def _gcumsum(x, by):
    a = np.empty_like(x)
    for v in np.unique(by):
        m = by == v
        a[m] = np.cumsum(x[m])
    return a


def pack(cols, delta=(), meta=None, level=LEVEL, enc=None):
    """cols: name -> 1-d int / bool array; enc: name -> ops string (see the module doc); delta: names with ops «d» (old form)."""
    enc = dict(enc or {})
    for name in delta:
        enc.setdefault(name, "d")
    hdr, parts = [], []
    for name, a in cols.items():
        a = np.asarray(a)
        if a.dtype == bool:
            hdr.append([name, "bool", int(len(a)), "", 1])
            parts.append(a.astype(np.uint8).tobytes())
            continue
        ops = enc.get(name, "").split()
        x = a.astype(np.int64)
        for op in ops:
            if op == "d":
                x = np.diff(x, prepend=np.int64(0))
            elif op.startswith("D:"):
                x = _gdelta(x, np.asarray(cols[op[2:]]).astype(np.int64))
        g = 1
        if "g" in ops and len(x):
            g = int(np.gcd.reduce(np.abs(x))) or 1
            x = x // g
        x = narrow(x)
        b = x.tobytes()
        if "s" in ops and x.itemsize > 1:
            b = np.frombuffer(b, np.uint8).reshape(-1, x.itemsize).T.tobytes()
        hdr.append([name, x.dtype.str, int(len(a)), " ".join(ops), g])
        parts.append(b)
    h = json.dumps(dict(meta=meta or {}, cols=hdr)).encode()
    return MAGIC + struct.pack("<I", len(h)) + h + zstandard.ZstdCompressor(level=level).compress(b"".join(parts))


def unpack(buf):
    v1 = buf[:6] == MAGIC1
    assert v1 or buf[:6] == MAGIC, "not a TK-955 file"
    n = struct.unpack("<I", buf[6:10])[0]
    h = json.loads(buf[10: 10 + n])
    raw = zstandard.ZstdDecompressor().decompress(buf[10 + n:])
    out, off = {}, 0
    for c in h["cols"]:
        if v1:
            name, dt, ln, d = c
            ops, g = ["d"] if d else [], 1
        else:
            name, dt, ln, ops, g = c
            ops = ops.split()
        if dt == "bool":
            out[name] = np.frombuffer(raw, np.uint8, ln, off).astype(bool)
            off += ln
            continue
        it = np.dtype(dt).itemsize
        b = raw[off: off + ln * it]
        off += ln * it
        if "s" in ops and it > 1:
            b = np.frombuffer(b, np.uint8).reshape(it, ln).T.tobytes()
        x = np.frombuffer(b, np.dtype(dt), ln).astype(np.int64)
        if g != 1:
            x = x * g
        for op in reversed(ops):
            if op == "d":
                x = np.cumsum(x, dtype=np.int64)
            elif op.startswith("D:"):
                x = _gcumsum(x, out[op[2:]])
        out[name] = x
    return h["meta"], out


def write(path, cols, delta=(), meta=None, level=LEVEL, enc=None):
    b = pack(cols, delta, meta, level, enc)
    with open(path + ".tmp", "wb") as f:
        f.write(b)
    import os

    os.replace(path + ".tmp", path)
    return len(b)


def read(path):
    with open(path, "rb") as f:
        return unpack(f.read())
