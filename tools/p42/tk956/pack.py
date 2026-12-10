#!/usr/bin/env python3
"""TK-956: the trimmed columnar store (the TK-955 layout, `tools/p42/tk955/pack955.py` on its branch): columns of ints, delta-encoded where
asked, each column in the narrowest int type, the whole blob zstd.

Layout: MAGIC · u32 header length · header JSON {meta, cols: [[name, dtype, n, delta], …]} · zstd(column bytes, concatenated).
"""
import json
import os
import struct

import numpy as np
import zstandard

MAGIC = b"TK956\x01"
LEVEL = 9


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


def pack(cols, delta=(), meta=None, level=LEVEL):
    """cols: name -> 1-d int / bool array; delta: names stored as differences (first value as is)."""
    hdr, parts = [], []
    for name, a in cols.items():
        a = np.asarray(a)
        isb = a.dtype == bool
        d = name in delta and not isb
        x = np.diff(a.astype(np.int64), prepend=np.int64(0)) if d else a
        x = narrow(x)
        hdr.append([name, "bool" if isb else x.dtype.str, int(len(a)), int(d)])
        parts.append(x.tobytes())
    h = json.dumps(dict(meta=meta or {}, cols=hdr), default=str).encode()
    return MAGIC + struct.pack("<I", len(h)) + h + zstandard.ZstdCompressor(level=level, threads=0).compress(b"".join(parts))


def unpack(buf, only=None):
    assert buf[:6] == MAGIC, "not a TK-956 file"
    n = struct.unpack("<I", buf[6:10])[0]
    h = json.loads(buf[10: 10 + n])
    raw = zstandard.ZstdDecompressor().decompress(buf[10 + n:], max_output_size=1 << 34)
    out, off = {}, 0
    for name, dt, ln, d in h["cols"]:
        size = ln * (1 if dt == "bool" else np.dtype(dt).itemsize)
        if only is None or name in only:
            if dt == "bool":
                x = np.frombuffer(raw, np.uint8, ln, off).astype(bool)
            else:
                x = np.frombuffer(raw, np.dtype(dt), ln, off)
                x = np.cumsum(x, dtype=np.int64) if d else x.astype(np.int64)
            out[name] = x
        off += size
    return h["meta"], out


def write(path, cols, delta=(), meta=None, level=LEVEL):
    b = pack(cols, delta, meta, level)
    with open(path + ".tmp", "wb") as f:
        f.write(b)
    os.replace(path + ".tmp", path)
    return len(b)


def read(path, only=None):
    with open(path, "rb") as f:
        return unpack(f.read(), only)
