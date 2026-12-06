"""TK-899 (B2, В-258): the merged minute-bar store `.m42` and the window reference `.b42` (`B42\\x02`) — Python side of src/breakout/bars42.rs
(the format is described there). load(path) → int64 array (5, n_min) = o, h, l, c (×1e8), qv (×1e5) of either `.b42` kind; build: bars_merge.py."""
import os
import struct

import numpy as np

MAGIC_FULL, MAGIC_REF, MAGIC_STORE = b"B42\x01", b"B42\x02", b"M42\x01"
D = 1440


def _zz(x):
    return ((x << 1) ^ (x >> 63)).astype(np.uint64)


def _unzz(u):
    return ((u >> np.uint64(1)).astype(np.int64)) ^ -((u & np.uint64(1)).astype(np.int64))


def encode_day(day, level=19):
    """day: int64 (5, 1440) → zstd chunk (byte-equal to bars42::encode_day at the same level)."""
    import zstandard
    o, h, l, c, q = (day[k].astype(np.int64) for k in range(5))
    pc = np.concatenate([[0], c[:-1]])
    pq = np.concatenate([[0], q[:-1]])
    dd = np.stack([o - pc, h - np.maximum(o, c), np.minimum(o, c) - l, c - o, q - pq])
    raw = _zz(dd).astype("<u8").view(np.uint8).reshape(5, D, 8).transpose(0, 2, 1).tobytes()
    return zstandard.ZstdCompressor(level=level).compress(raw)


def decode_day(z):
    import zstandard
    raw = zstandard.ZstdDecompressor().decompress(z, max_output_size=5 * 8 * D)
    assert len(raw) == 5 * 8 * D
    u = np.frombuffer(raw, np.uint8).reshape(5, 8, D).transpose(0, 2, 1).copy().view("<u8").reshape(5, D)
    do, dh, dl, dc, dq = _unzz(u)
    c = np.cumsum(do + dc)          # o_i = c_{i−1} + do_i, c_i = o_i + dc_i → c = Σ (do + dc)
    o = c - dc
    q = np.cumsum(dq)
    return np.stack([o, np.maximum(o, c) + dh, np.minimum(o, c) - dl, c, q])


def store_bytes(days, fund):
    """days: [(abs_day, chunk)] ascending; fund: [(abs_min, rate_e8, mark)] ascending → `.m42` bytes."""
    head = MAGIC_STORE + struct.pack("<II", len(days), len(fund))
    off = 12 + 12 * len(days) + 24 * len(fund)
    idx = []
    for d, z in days:
        idx.append(struct.pack("<iII", d, off, len(z)))
        off += len(z)
    return head + b"".join(idx) + b"".join(struct.pack("<qqq", *f) for f in fund) + b"".join(z for _, z in days)


def ref_bytes(n_min, t0_ms, end_ms, fund_last_min, store):
    p = store.encode()
    return MAGIC_REF + struct.pack("<Iqqq", n_min, t0_ms, end_ms, fund_last_min) + struct.pack("<I", len(p)) + p


def read_store(path):
    b = open(path, "rb").read()
    assert b[:4] == MAGIC_STORE, path
    nd, nf = struct.unpack_from("<II", b, 4)
    days = [struct.unpack_from("<iII", b, 12 + 12 * k) for k in range(nd)]
    fp = 12 + 12 * nd
    fund = [struct.unpack_from("<qqq", b, fp + 24 * k) for k in range(nf)]
    return b, days, fund


def load_full(path):
    """(n, cols int64 (5, n), funding [(min, rate, mark)]) of either `.b42` kind."""
    with open(path, "rb") as f:
        hd = f.read(8)
    n = struct.unpack_from("<I", hd, 4)[0]
    if hd[:4] == MAGIC_FULL:
        m = np.fromfile(path, dtype="<i8", offset=8, count=5 * n).reshape(5, n)
        with open(path, "rb") as f:
            f.seek(8 + 40 * n)
            nf = struct.unpack("<I", f.read(4))[0]
            fund = [struct.unpack("<qqq", f.read(24)) for _ in range(nf)]
        return n, m, fund
    assert hd[:4] == MAGIC_REF, f"{path}: not a .b42"
    rb = open(path, "rb").read()
    _, t0, end, flast = struct.unpack_from("<Iqqq", rb, 4)
    ln = struct.unpack_from("<I", rb, 32)[0]
    store = rb[36:36 + ln].decode()
    b, days, fund = read_store(store)
    cols = np.zeros((5, n), np.int64)
    t0m, endm = t0 // 60000, min(end // 60000, t0 // 60000 + n)
    for d, off, ln in days:
        m0 = d * D
        a, e = max(m0, t0m), min(m0 + D, endm)
        if a >= e:
            continue
        cols[:, a - t0m:e - t0m] = decode_day(b[off:off + ln])[:, a - m0:e - m0]
    fr = [(m - t0m, r, k) for m, r, k in fund if t0m <= m <= flast and m - t0m < n]
    return n, cols, fr


def load(path):
    return load_full(path)[1]


def full_bytes(n, cols, fund):
    return MAGIC_FULL + struct.pack("<I", n) + np.ascontiguousarray(cols, "<i8").tobytes() + struct.pack("<I", len(fund)) + b"".join(struct.pack("<qqq", *f) for f in fund)


if __name__ == "__main__":      # self-check: a synthetic day round-trips
    rng = np.random.default_rng(1)
    o = rng.integers(1, 10**12, D)
    c = o + rng.integers(-1000, 1000, D)
    day = np.stack([o, np.maximum(o, c) + 5, np.minimum(o, c) - 5, c, rng.integers(0, 10**15, D)])
    day[:, ::7] = 0
    assert (decode_day(encode_day(day, 3)) == day).all()
    print("ok", os.path.basename(__file__))
