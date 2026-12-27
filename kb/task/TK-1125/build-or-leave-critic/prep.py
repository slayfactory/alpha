# TK-1125 critic, H-618: the stored lots of cell 3404 with marks known at the send, own reader (funding rows, minute bars, metrics snapshots). Analysis only.
import sys, os, struct, ctypes, zipfile, glob, bisect, pickle, collections, datetime
sys.path.insert(0, "/data/tk1125/early-sign-critic")
import numpy as np
from lib import load, NEW, SEEN
Z = ctypes.CDLL("libzstd.so.1"); Z.ZSTD_decompress.restype = ctypes.c_size_t
D = 1440; MIN = 60000; DAY = 86400000; H = 3600000
def day_(z):
    out = ctypes.create_string_buffer(5 * 8 * D); n = Z.ZSTD_decompress(out, 5 * 8 * D, z, len(z)); assert n == 5 * 8 * D
    u = np.frombuffer(out.raw, np.uint8).reshape(5, 8, D).transpose(0, 2, 1).copy().view("<u8").reshape(5, D)
    u = (u >> np.uint64(1)).astype(np.int64) ^ -((u & np.uint64(1)).astype(np.int64)); do, dh, dl, dc, dq = u
    c = np.cumsum(do + dc); o = c - dc
    return np.maximum(o, c) + dh, np.minimum(o, c) - dl, c, np.cumsum(dq)
class Bars:
    """high, low, close by minute of the days lo..hi; funding rows (ms, %)"""
    def __init__(s, sym, lo, hi):
        s.lo, n = lo * D, (hi - lo + 1) * D; s.h, s.l, s.c, s.q = (np.full(n, np.nan) for _ in range(4)); s.f = {}
        for m in range(2, 8):
            for d in ("/data/tk1125/fund-month/", "/data/tk1125/build-or-leave/fund-month/"):
                p = f"{d}{sym}-fundingRate-2026-{m:02d}.zip"
                if os.path.exists(p):
                    z = zipfile.ZipFile(p)
                    for r in z.read(z.namelist()[0]).decode().split("\n")[1:]:
                        q = r.split(",")
                        if q[0].isdigit() and lo <= int(q[0]) // DAY <= hi: s.f[int(q[0]) // MIN] = float(q[2]) * 100
                    break
        p = f"/data/bars/m42/{sym}.m42"; s.has = os.path.exists(p)
        if s.has:
            b = open(p, "rb").read(); nd, nf = struct.unpack("<II", b[4:12])
            for k in range(nd):
                d, off, ln = struct.unpack("<iII", b[12 + 12 * k:24 + 12 * k])
                if lo <= d <= hi:
                    h, l, c, q = day_(b[off:off + ln]); i = (d - lo) * D; ok = c > 0
                    for a, v in ((s.h, h), (s.l, l), (s.c, c)): a[i:i + D] = np.where(ok, v / 1e8, np.nan)
                    s.q[i:i + D] = q / 1e5
            for k in range(nf):
                m, r, _ = struct.unpack("<qqq", b[12 + 12 * nd + 24 * k:36 + 12 * nd + 24 * k])
                if lo * D <= m < (hi + 1) * D: s.f.setdefault(m, r / 1e6)
        s.fm = sorted(s.f); s.fr = [s.f[m] for m in s.fm]
    def close(s, m):
        for x in range(m, m - 60, -1):
            i = x - s.lo
            if 0 <= i < len(s.c) and s.c[i] == s.c[i]: return s.c[i]
    def win(s, a, m, w):
        i = m - w - s.lo
        if i < 0: return None
        v = a[i:m - s.lo]; v = v[v == v]; return v if len(v) else None
def oi_day(sym, d, memo={}):
    if (sym, d) in memo: return memo[(sym, d)]
    dt = (datetime.date(1970, 1, 1) + datetime.timedelta(d)).isoformat(); r = {}
    for p in [f"/data/tk1125/{x}/{sym}-{dt}.zip" for x in ("passport/metrics", "micro/metrics", "open-interest/metrics", "build-or-leave/metrics")] + [f"{x}/{sym}/{sym}-metrics-{dt}.zip" for x in ("/data/tk1125/passport/metrics", "/data/tk1125/micro/metrics", "/data/tk1125/open-interest/metrics", "/data/p42-tk599/metrics-jun-jul")]:
        if os.path.exists(p):
            z = zipfile.ZipFile(p)
            for x in z.read(z.namelist()[0]).decode().split("\n")[1:]:
                q = x.split(",")
                if len(q) > 3:
                    try: t = int(datetime.datetime.strptime(q[0], "%Y-%m-%d %H:%M:%S").replace(tzinfo=datetime.timezone.utc).timestamp() * 1000); v = float(q[2])
                    except ValueError: continue
                    if v > 0: r[t // (5 * MIN)] = v
            break
    if len(memo) > 40: memo.clear()
    memo[(sym, d)] = r; return r
def oi(sym, t):
    """the snapshot stamped 10 minutes or more before t (safe for files stamped five minutes early)"""
    k = t // (5 * MIN) - 2
    for x in range(k, k - 4, -1):
        v = oi_day(sym, x * 5 * MIN // DAY).get(x)
        if v: return v
def marks(b, sym, sd, tb, p_in, lo):
    m = tb // MIN; o = {}
    k = bisect.bisect_left(b.fm, m)
    if k and m - b.fm[k - 1] <= 480:
        o["rate"] = b.fr[k - 1]; o["gap"] = (b.fm[k - 1] - b.fm[k - 2]) / 60 if k > 1 else None
        s = lambda x: sum(b.fr[bisect.bisect_left(b.fm, x - D):bisect.bisect_left(b.fm, x)]) if x - D >= lo * D else None
        o["s24"], o["s24_1"], o["s24_3"], o["s24_8h"] = s(m), s(m - D), s(m - 3 * D), s(m - 480)
    c = b.close(m - 1)
    if c:
        for n, w in (("p4", 240), ("p24", D), ("p72", 3 * D), ("p168", 7 * D)):
            x = b.close(m - 1 - w); o[n] = c / x - 1 if x else None
        for n, w in (("4h", 240), ("24h", D), ("72h", 3 * D), ("168h", 7 * D)):
            hi, lw = b.win(b.h, m, w), b.win(b.l, m, w)
            if hi is not None: o["hi" + n], o["lo" + n] = hi.max(), lw.min()
        cl = b.win(b.c, m, 240)
        if cl is not None: o["r4"] = cl.max() / cl.min() - 1
        # how often it renewed its 24 h high / low over the 3 days before: hours whose high is above every high of the 24 h before that hour
        if m - 4 * D >= lo * D:
            i = m - b.lo - 4 * D; hh = b.h[i:i + 4 * D].reshape(96, 60); ll = b.l[i:i + 4 * D].reshape(96, 60)
            with np.errstate(all="ignore"):
                import warnings; warnings.simplefilter("ignore"); hh, ll = np.nanmax(hh, 1), np.nanmin(ll, 1)
            o["newhi"] = sum(hh[j] > np.nanmax(hh[j - 24:j]) for j in range(24, 96)); o["newlo"] = sum(ll[j] < np.nanmin(ll[j - 24:j]) for j in range(24, 96))
        o["ref"] = c
    a = oi(sym, tb)
    if a:
        for n, w in (("oi4", 4 * H), ("oi24", 24 * H), ("oi72", 72 * H)):
            if tb - w >= lo * DAY:
                x = oi(sym, tb - w); o[n] = (a / x - 1) * 100 if x else None
    return o
def main(q):
    O, runs, walk, pool, lo, hi = {"fj": (NEW, "sn", "walk-news.tsv", None, 20485, 20665), "od": (SEEN, "sn", "walk-news.tsv", None, 20727, 20805)}[q]
    L = load(O, runs, walk, {3404}, 1504, pool); by = collections.defaultdict(list)
    for l in L: by[l["coin"]].append(l)
    for c, v in by.items():
        b = Bars(c, lo, hi); memo = {}
        for l in v:
            k = (l["sd"], l["tb"])
            if k not in memo: memo[k] = marks(b, c, l["sd"], l["tb"], l["p_in"], lo)
            l["m"] = memo[k]; l["bars"] = b.has
    pickle.dump(L, open(f"/data/tk1125/bol-critic/{q}.pkl", "wb")); print(q, len(L), sum(l["usd"] for l in L) / 4, sum(l["fine"] for l in L), "no bars", sum(not l["bars"] for l in L), "no rate", sum("rate" not in l["m"] for l in L), "no oi24", sum(l["m"].get("oi24") is None for l in L))
main(sys.argv[1])
