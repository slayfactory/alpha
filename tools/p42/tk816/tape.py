"""TK-816: reader of the tick-store (format v2) — price/time/bm/qty per day, no zip check (store is proven, B-?)."""
import datetime as dt, struct, os
import numba, numpy as np, pyarrow as pa
STORE = os.environ.get("TK816_STORE", "/data/p42-tk599/tick-store")
HEAD_LEN = 96
DAY_MS = 86_400_000
EPOCH = dt.date(1970, 1, 1)
UTC = dt.timezone.utc

@numba.njit(cache=True)
def _decode_a(raw, n, day_base, day_ms):
    t = np.empty(n, np.int64); p = np.empty(n, np.int64); bm = np.empty(n, np.uint8)
    m = raw.shape[0]
    if m < 16:
        return t, p, bm, False
    px = np.int64(0); g = np.int64(0)
    for j in range(8):
        px |= np.int64(raw[j]) << np.int64(8 * j)
        g |= np.int64(raw[8 + j]) << np.int64(8 * j)
    i = 16; off = np.int64(0)
    for k in range(n):
        z = np.uint64(0); s = 0
        while True:
            if i >= m or s > 63:
                return t, p, bm, False
            c = raw[i]; i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        d = np.int64(z >> np.uint64(1)) ^ -np.int64(z & np.uint64(1))
        px += d * g
        w = np.uint64(0); s = 0
        while True:
            if i >= m or s > 63:
                return t, p, bm, False
            c = raw[i]; i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        if off >= day_ms:
            return t, p, bm, False
        t[k] = day_base + off; p[k] = px; bm[k] = np.uint8(w & np.uint64(1))
    return t, p, bm, i == m

@numba.njit(cache=True)
def _decode_q(raw, n, step):
    q = np.empty(n, np.uint64); m = raw.shape[0]; i = 0
    for k in range(n):
        z = np.uint64(0); s = 0
        while True:
            if i >= m or s > 63:
                return q, False
            c = raw[i]; i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        q[k] = z * np.uint64(step)
    return q, i == m

def day_date(d):
    return (EPOCH + dt.timedelta(days=int(d))).isoformat()

ZIP_DIRS = ["/data/p42-tk621/n1/aggtrades", "/data/p42-tk621/wc/aggtrades"]

def read_day_zip(sym, d):
    """Fallback for days outside the tick-store (23-24.11): aggTrades zip of the window tree, same columns."""
    import zipfile
    import pandas as pd
    date = day_date(d)
    for root in ZIP_DIRS:
        zp = f"{root}/{sym}/{sym}-aggTrades-{date}.zip"
        if os.path.exists(zp):
            with zipfile.ZipFile(zp) as zf, zf.open(f"{sym}-aggTrades-{date}.csv") as fh:
                df = pd.read_csv(fh, usecols=["price", "quantity", "transact_time", "is_buyer_maker"], dtype={"price": np.float64, "quantity": np.float64, "transact_time": np.int64})
            t = df["transact_time"].to_numpy()
            p = np.rint(df["price"].to_numpy() * 1e8).astype(np.int64)
            q = df["quantity"].to_numpy()
            col = df["is_buyer_maker"]
            bm = col.to_numpy() if col.dtype == bool else col.astype(str).str.lower().eq("true").to_numpy()
            if len(t) > 1 and np.any(np.diff(t) < 0):
                o = np.argsort(t, kind="stable")
                t, p, q, bm = t[o], p[o], q[o], bm[o]
            return t, p, q, bm
    return None

def read_day(sym, d):
    """-> (t ms abs, px e8 int64, qty float, bm bool) or None."""
    path = f"{STORE}/{sym}/{sym}-{day_date(d)}.tk"
    try:
        with open(path, "rb") as f:
            head = f.read(HEAD_LEN)
            if len(head) < HEAD_LEN or head[:4] != b"TK42":
                return None
            ver, size, ms_, mn_, n = struct.unpack_from("<IQqII", head, 4)
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if ver != 2 or flags & 7 or qty_dec > 18:
                return None
            body = f.read(comp_a); qbody = f.read(comp_q)
        t, p, bm, ok = _decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, d * DAY_MS, DAY_MS)
        if not ok:
            return None
        q, ok = _decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
        if not ok:
            return None
    except (OSError, pa.ArrowInvalid):
        return None
    return t, p, q.astype(np.float64) / (10.0 ** qty_dec), bm == 1

class Tape:
    def __init__(self, sym, keep=3):
        self.sym, self.keep, self.cache, self.order = sym, keep, {}, []
    def day(self, d):
        if d in self.cache:
            return self.cache[d]
        v = read_day(self.sym, d)
        if v is None:
            v = read_day_zip(self.sym, d)
        self.cache[d] = v; self.order.append(d)
        while len(self.order) > self.keep:
            self.cache.pop(self.order.pop(0), None)
        return v
    def span(self, a, b):
        """prints with a <= t <= b (abs ms): t, px_e8, qty, bm (bm=True: seller aggressor)."""
        ts, ps, qs, bs = [], [], [], []
        for d in range(a // DAY_MS, b // DAY_MS + 1):
            x = self.day(d)
            if x is None:
                continue
            t, p, q, bm = x
            i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "right")
            ts.append(t[i0:i1]); ps.append(p[i0:i1]); qs.append(q[i0:i1]); bs.append(bm[i0:i1])
        if not ts:
            return np.empty(0, np.int64), np.empty(0, np.int64), np.empty(0), np.empty(0, bool)
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(qs), np.concatenate(bs)
