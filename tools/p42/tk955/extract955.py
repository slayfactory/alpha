#!/usr/bin/env python3
"""TK-955: continuous CryptoHFTData data for every K5N setup — the book within ±1,5 % of the mid (replayed from snapshots + every
diff, trimmed at every message), clean trades, liquidations — packed per coin-hour (ints, delta, zstd).

  python3 extract955.py <setups.csv> <rawdir> <outdir> [jobs=6] [--keep-raw] [--only SYM,SYM] [--limit N] [--flags tk952/out2.jsonl]
                        [--level 19] [--nosnap]

Per setup (setups.py): the window [w0, w1] = [anchor − 3 min, max(trade exit, anchor + 60 min)] — one rule for every setup, its
ends do not depend on whether the price later reaches L. Its data = the coin-hour files covering [w0, w1].
Per coin: setups -> replay segments [anchor − 90 min, end of w1's hour] (overlapping ones merged; 90 min of warm-up as TK-930);
one integer replay per segment (replay955.IntBook: the full book, chain rule and snapshots as tk930/l2) emits the ±VIEW of the mid
after every message; an output hour starts with a keyframe (reset + the whole view). A missing orderbook hour = a reset (empty book)
+ its file flagged. Trades: zero-price / zero-size rows dropped (TK-937), repeated trade ids dropped (TK-952); liquidations as given.
Per setup also: t (TK-930's centre: signal; touch = the lowest clean trade of the pivot minute), L (no-fill: the last trade at the
signal), the tick (the dominant price grid of the segment's raw book: >= 99,9 % of rows, not the gcd), the TK-930 normal (every 2 s in [max(verified-from, t − 60 min), t − 60 s], from the view: levels within 1 % of the mid),
and the coverage record (meta["cov"]).
Raw hour files are deleted after their segment (unless --keep-raw); the raw dir is held under RAW_CAP_GB.
--nosnap (TK-968 Fable 968-A, the «warm» variant): the provider's snapshot rows are dropped, as a 2025 hour file has none — the book is
built from the diffs alone, empty at anchor − 90 min, a chain break restarts it, nothing repairs it (cov.exact is then False); every
setup is its own segment (no merge: the warm-up at the signal is 90 min) and its hour files are named <hour>~<anchor>.tk955 (two setups
of a coin may share an hour); cov.snaps_ignored_rel_w0 = the dropped snapshot messages, cov.gaps_segment_rel_w0 = every chain break of the
segment (the usual cov.gaps_rel_ms holds the breaks inside [w0, w1] only), ms relative to w0.
Out: <outdir>/h/<sym>/<YYYY-MM-DD-HH>.tk955 (pack955), <outdir>/n/<sym>-<anchor>.npz (normals), <outdir>/meta.jsonl, bytes.log.
"""
import csv
import json
import os
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
sys.path.insert(0, HERE)
import chft  # noqa: E402
import pack955  # noqa: E402
import replay955 as R  # noqa: E402

H = 3_600_000
PRE_REPLAY = 90 * 60_000
WARM = 30 * 60_000
NORM = 60 * 60_000
WIN = 60_000
STEP_NORM = 2_000
RAW_CAP_GB = 40.0
RAW = OUT = None
KEEP = False
NOSNAP = False
LEVEL = pack955.LEVEL
FLAGS = {}


def hstart(t):
    return t // H * H


def hname(h):
    import datetime as dt

    x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
    return f"{x.date().isoformat()}-{x.hour:02d}"


def raw_gb():
    n = 0
    for root, _, files in os.walk(RAW):
        for f in files:
            try:
                n += os.path.getsize(os.path.join(root, f))
            except OSError:
                pass
    return n / 1e9


class Files:
    def __init__(self, sym):
        self.sym, self.bytes, self.nfiles, self.n404 = sym, 0, 0, []

    def path(self, h, kind):
        return f"{RAW}/{self.sym}/{hname(h)}-{kind}.pq"

    def get(self, h, kind):
        p = self.path(h, kind)
        if os.path.exists(p):
            return p
        if os.path.exists(p + ".404"):
            return None
        os.makedirs(os.path.dirname(p), exist_ok=True)
        d, hh = hname(h)[:10], int(hname(h)[11:])
        st, n = chft.fetch(self.sym, d, hh, kind, p)
        if st == "ok":
            self.bytes += n
            self.nfiles += 1
            return p
        if st == "404":
            open(p + ".404", "w").close()
            self.n404.append(f"{hname(h)}-{kind}")
            return None
        raise RuntimeError(f"{self.sym} {hname(h)} {kind}: {st}")

    def drop(self, h, kind):
        if KEEP:
            return
        p = self.path(h, kind)
        for x in (p, p + ".404"):
            if os.path.exists(x):
                os.remove(x)


def load_trades(path):
    """-> (clean dict t, id, p (1e-8), q (1e-3), bm; zero-row times; repeated-id times)."""
    t = chft.read(path, ["trade_time", "price", "quantity", "is_buyer_maker", "trade_id"])
    x = dict(t=t.column("trade_time").to_numpy(), id=t.column("trade_id").to_numpy(), p=R.to_int(t.column("price"), R.PX),
             q=R.to_int(t.column("quantity"), R.QX), bm=t.column("is_buyer_maker").to_numpy(zero_copy_only=False))
    good = (x["p"] > 0) & (x["q"] > 0)
    _, first = np.unique(x["id"], return_index=True)
    keep = np.zeros(len(good), bool)
    keep[first] = True
    m = good & keep
    return {k: v[m] for k, v in x.items()}, x["t"][~good], x["t"][good & ~keep]


def load_liq(path):
    import pyarrow as pa
    import pyarrow.compute as pc

    t = chft.read(path, ["trade_time", "side", "price", "average_price", "quantity", "last_filled_quantity", "filled_quantity", "order_status"])
    f = lambda c, s: np.rint(pc.cast(t.column(c), pa.float64()).to_numpy(zero_copy_only=False) * s).astype(np.int64)  # noqa: E731
    return dict(t=t.column("trade_time").to_numpy(), sell=pc.equal(t.column("side"), "SELL").to_numpy(zero_copy_only=False), p=f("price", R.PX),
                avg=f("average_price", R.PX), q=f("quantity", R.QX), last=f("last_filled_quantity", R.QX), fill=f("filled_quantity", R.QX),
                filled=pc.equal(t.column("order_status"), "FILLED").to_numpy(zero_copy_only=False))


def verified_from(x, seg0, holes, gaps, snaps):
    """the TK-930 rule at ms x: 30 min after the replay start / the last missing hour / the last chain break, or at once after a
    checkpoint that follows them."""
    he = max([e for _, e in holes if e <= x] + [seg0])
    G = [g for g in gaps if he <= g <= x]
    S = [s for s in snaps if he <= s <= x]
    v = he + WARM
    if G:
        g = max(G)
        v = max(v, min(g + WARM, min([s for s in S if s > g], default=g + WARM)))
    if S and not (G and max(G) > max(S)):
        v = min(v, max(S))
    return v


def unverified(w0, w1, seg0, holes, gaps, snaps):
    sp = []
    for h0, h1 in holes:
        e = min([s for s in snaps if s >= h1], default=h1 + WARM)
        sp.append([h0, min(h1 + WARM, e)])
    for g in gaps:
        e = min([s for s in snaps if s > g], default=g + WARM)
        sp.append([g, min(g + WARM, e)])
    sp.append([seg0, seg0 + WARM])
    out = []
    for x0, x1 in sorted(sp):
        x0, x1 = max(x0, w0), min(x1, w1)
        if x1 <= x0:
            continue
        if out and x0 <= out[-1][1]:
            out[-1][1] = max(out[-1][1], x1)
        else:
            out.append([x0, x1])
    return out


TICK_KS = (1000, 500, 250, 200, 100, 50, 25, 20, 10, 5, 4, 2)
TICK_SHARE = 0.999


def dom_tick(prices):
    """int price arrays (1e-8) -> the book's tick: the largest k·gcd with >= 99,9 % of the rows on its grid (TK-968: the gcd alone is
    10× / 5× / 2× too fine when a few off-grid rows exist); None if there are no rows."""
    p = np.concatenate([np.asarray(x, np.int64) for x in prices]) if prices else np.zeros(0, np.int64)
    p = p[p > 0]
    if not len(p):
        return None
    g = int(np.gcd.reduce(p))
    for k in TICK_KS:
        if np.count_nonzero(p % (k * g) == 0) >= TICK_SHARE * len(p):
            return k * g
    return g


def book_prices(path):
    """the price column of a raw orderbook hour (int 1e-8)."""
    return R.to_int(chft.read(path, ["price"]).column("price"), R.PX)


def seg_tick(paths):
    """the dominant tick of a segment's raw orderbook hours."""
    return dom_tick([book_prices(p) for p in paths if p is not None])


def profile_view(bk, D, g=None):
    """bid / ask $ per tick distance 0..D from the best price, levels within 1 % of the mid (the TK-930 normal), from the view;
    g = the tick in 1e-8 (default: the gcd of every price seen)."""
    if bk.bb is None or bk.ba is None or bk.bb >= bk.ba or not bk.vb or not bk.va:
        return None
    g = g or bk.g
    mid = (bk.bb + bk.ba) / 2
    out = np.zeros((2, D + 2))
    bp = np.fromiter(bk.vb.keys(), np.int64, len(bk.vb))
    bq = np.fromiter(bk.vb.values(), np.int64, len(bk.vb))
    m = bp >= mid * 0.99
    out[0] = np.bincount(np.minimum((bk.bb - bp[m]) // g, D + 1), weights=bp[m] / R.PX * bq[m] / R.QX, minlength=D + 2)
    ap = np.fromiter(bk.va.keys(), np.int64, len(bk.va))
    aq = np.fromiter(bk.va.values(), np.int64, len(bk.va))
    m = ap <= mid * 1.01
    out[1] = np.bincount(np.minimum((ap[m] - bk.ba) // g, D + 1), weights=ap[m] / R.PX * aq[m] / R.QX, minlength=D + 2)
    return out


def drop_snapshots(d):
    """the warm variant (TK-968 968-A): the provider's snapshot rows removed (a 2025 hour file has none) -> (d, times of the dropped
    snapshot messages)."""
    st = R.messages(d)[:-1]
    ts = d["t"][st][d["snap"][st]].tolist()
    if not ts:
        return d, []
    m = ~d["snap"]
    return {k: v[m] for k, v in d.items()}, ts


def segments(ss, merge=True):
    segs = []
    for s in sorted(ss, key=lambda s: s["anchor"] - PRE_REPLAY):
        a, e = s["anchor"] - PRE_REPLAY, hstart(s["w1"]) + H
        if merge and segs and a <= segs[-1][1]:
            segs[-1][1] = max(segs[-1][1], e)
            segs[-1][2].append(s)
        else:
            segs.append([a, e, [s]])
    return segs


def do_segment(F, seg0, seg1, ss, ex):
    outh = sorted({h for s in ss for h in range(hstart(s["w0"]), s["w1"] + 1, H)})
    obh = list(range(hstart(seg0), seg1, H))
    want = [(h, "orderbook") for h in obh] + [(h, k) for h in outh for k in ("trades", "liquidations")]
    while raw_gb() > RAW_CAP_GB:
        time.sleep(10)
    try:
        paths = dict(zip(want, ex.map(lambda x: F.get(*x), want)))
        return _segment(F, seg0, seg1, ss, outh, obh, paths)
    finally:  # raw hours go right after their segment (also on an error)
        for x in want:
            F.drop(*x)


def _segment(F, seg0, seg1, ss, outh, obh, paths):
    sym = F.sym
    TR, LQ, ZT, DT = {}, {}, {}, {}
    for h in outh:
        p = paths[(h, "trades")]
        if p is not None:
            TR[h], ZT[h], DT[h] = load_trades(p)
        p = paths[(h, "liquidations")]
        if p is not None:
            LQ[h] = load_liq(p)

    def trades(a, b):
        parts = [x for h, x in sorted(TR.items()) if h + H > a and h <= b]
        if not parts:
            return None
        c = {k: np.concatenate([x[k] for x in parts]) for k in parts[0]}
        m = (c["t"] >= a) & (c["t"] <= b)
        return {k: v[m] for k, v in c.items()}

    metas = []
    for s in ss:  # the centre t and L
        s["cov"] = {}
        s["t"] = s["anchor"]
        if s["ev"] == "touch":
            tr = trades(s["anchor"], s["anchor"] + 59_999)
            if tr is None or not len(tr["t"]):
                s["cov"]["pivot_no_trades"] = True
            else:
                s["t"] = int(tr["t"][int(np.argmin(tr["p"]))])
        if s["L"]:
            s["L"], s["L_src"] = float(s["L"]), "level"
        else:
            tr = trades(s["w0"], s["t"])
            tr2 = trades(s["t"], s["w1"])
            if tr is not None and len(tr["t"]):
                s["L"], s["L_src"] = float(tr["p"][-1]) / R.PX, "signal_trade"
            elif tr2 is not None and len(tr2["t"]):
                s["L"], s["L_src"] = float(tr2["p"][0]) / R.PX, "first_trade_after"
            else:
                s["L"], s["L_src"] = None, "none"
        s["samples"], s["D"] = [], None
    stops = sorted((x, i) for i, s in enumerate(ss) for x in range(s["t"] - NORM, s["t"] - WIN, STEP_NORM))
    k = 0
    sfx = f"~{ss[0]['anchor']}" if NOSNAP else ""  # --nosnap: one setup per segment, its own hour files
    ign = []  # --nosnap: times of the dropped snapshot messages
    tick = seg_tick([paths[(h, "orderbook")] for h in obh])  # the dominant grid, not the gcd (TK-968 defect: 117 setups)
    bk = R.IntBook()
    holes, outset = [], set(outh)
    files = {}
    cur = None

    crossed0 = [0]

    def finalize(h):
        rows = bk.out
        bt = np.array([r[0] for r in rows], np.int64)
        kk = np.array([r[1] for r in rows], np.int8)
        bp = np.array([r[2] for r in rows], np.int64)
        bq = np.array([r[3] for r in rows], np.int64)
        tr = TR.get(h)
        lq = LQ.get(h)
        g = int(np.gcd.reduce(np.concatenate([[bk.g or 1], bp[kk != 2], tr["p"] if tr is not None else []]).astype(np.int64)))
        cols = dict(bt=bt, bk=kk, bp=bp // g, bq=bq)
        if tr is not None:
            cols.update(tt=tr["t"], tid=tr["id"], tp=tr["p"] // g, tq=tr["q"], tbm=tr["bm"])
        if lq is not None:
            cols.update({"l" + k_: v for k_, v in lq.items()})
        meta = dict(sym=sym, hour=hname(h), h=h, seg0=seg0, g=g, px=R.PX, qx=R.QX, view_pm=R.VIEW_PM, ob_missing=paths[(h, "orderbook")] is None,
                    tr_missing=tr is None, liq_absent=lq is None, gaps=[x for x in bk.gaps if h <= x < h + H], snaps=[x for x in bk.snaps if h <= x < h + H], crossed_msgs=bk.crossed - crossed0[0],
                    zero_dropped=int(len(ZT.get(h, []))), dup_dropped=int(len(DT.get(h, []))))
        os.makedirs(f"{OUT}/h/{sym}", exist_ok=True)
        p = f"{OUT}/h/{sym}/{hname(h)}{sfx}.tk955"
        files[h] = dict(name=f"{sym}/{hname(h)}{sfx}.tk955", bytes=pack955.write(p, cols, meta=meta, level=LEVEL, enc=pack955.ENC),
                        rows=len(bt), trades=0 if tr is None else len(tr["t"]), crossed=bk.crossed - crossed0[0])
        crossed0[0] = bk.crossed

    def stop(x, i):
        s = ss[i]
        if s["L"] is None or x < verified_from(x, seg0, holes, bk.gaps, bk.snaps) or not bk.g:
            return
        if s["D"] is None:
            if bk.bb is None or bk.ba is None:
                return
            s["D"] = int(np.ceil(0.01 * (bk.bb + bk.ba) / 2 / (tick or bk.g))) + 2
        pr = profile_view(bk, s["D"], tick)
        if pr is not None:
            s["samples"].append(pr)

    for h in obh:
        if cur is not None:
            finalize(cur)
            cur = None
        bk.out = []
        d = None if paths[(h, "orderbook")] is None else R.load_book(paths[(h, "orderbook")])
        if d is not None and NOSNAP:
            d, ts = drop_snapshots(d)
            ign += ts
        if d is None:
            holes.append((h, h + H))
            bk.clear(h)
            bk.last_u = None
        if h in outset:
            cur = h
            if d is not None:  # CHFT hour files may start a few ms before the hour (sample: −11 … −117 ms): the keyframe goes there
                bk.keyframe(min(h, int(d["t"][0])) if len(d["t"]) else h)
        if d is None:
            while k < len(stops) and stops[k][0] < h + H:
                k += 1  # no book: no normal sample
            continue
        if h == hstart(seg0):
            m = d["t"] >= seg0
            d = {kk: v[m] for kk, v in d.items()}
        bk.add_g(d["p"])
        st = R.messages(d)
        T, S, U, PU = d["t"].tolist(), d["snap"].tolist(), d["u"].tolist(), d["pu"].tolist()
        B, P, Q = d["bid"].tolist(), d["p"].tolist(), d["q"].tolist()
        msg = bk.message
        for j in range(len(st) - 1):
            i0, i1 = st[j], st[j + 1]
            t = T[i0]
            while k < len(stops) and stops[k][0] <= t:
                stop(*stops[k])
                k += 1
            msg(t, S[i0], U[i0], PU[i0], B[i0:i1], P[i0:i1], Q[i0:i1])
        while k < len(stops) and stops[k][0] < h + H:
            stop(*stops[k])
            k += 1
    if cur is not None:
        finalize(cur)

    for s in ss:
        w0, w1 = s["w0"], s["w1"]
        hs = list(range(hstart(w0), w1 + 1, H))
        m = {k_: s[k_] for k_ in ("ev", "src", "w", "sym", "anchor", "L", "L_src", "out", "kind", "pnl", "exit", "w0", "w1", "day", "t")}
        m["t_in"] = s["anchor"]
        m["files"] = [files[h]["name"] for h in hs if h in files]
        m["bytes"] = sum(files[h]["bytes"] for h in hs if h in files)
        m["crossed_msgs_hours"] = sum(files[h]["crossed"] for h in hs if h in files)
        cov = s["cov"]
        ob_miss = [hname(h) for h, _ in holes if h in hs]
        tr_miss = [hname(h) for h in hs if h not in TR]
        gw = [x for x in bk.gaps if w0 <= x <= w1]
        unv = unverified(w0, w1, seg0, holes, bk.gaps, bk.snaps)
        tr = trades(w0, w1)
        zt = sum(int(((ZT[h] >= w0) & (ZT[h] <= w1)).sum()) for h in hs if h in ZT)
        dt_ = sum(int(((DT[h] >= w0) & (DT[h] <= w1)).sum()) for h in hs if h in DT)
        ids = np.unique(tr["id"]) if tr is not None and len(tr["t"]) else np.zeros(0, np.int64)
        holes_id = np.diff(ids) - 1 if len(ids) > 1 else np.zeros(0, np.int64)
        exc = [None, None]
        if tr is not None and len(tr["t"]) and s["L"]:
            exc = [round(float(tr["p"].min()) / R.PX / s["L"] - 1, 5), round(float(tr["p"].max()) / R.PX / s["L"] - 1, 5)]
        cp = [x for x in bk.snaps if x <= w0]
        exact = bool(cp) and not any(max(cp) < x <= w1 for x in bk.gaps) and not any(max(cp) < h1 and h0 <= w1 for h0, h1 in holes)
        cov.update(ob_missing=ob_miss, tr_missing=tr_miss, liq_absent_hours=[hname(h) for h in hs if h not in LQ], gaps_in_window=len(gw),
                   gaps_rel_ms=[int(x - w0) for x in gw][:50], checkpoints_in_window=len([x for x in bk.snaps if w0 <= x <= w1]),
                   unverified_spans_rel_w0=[[int(a - w0), int(b - w0)] for a, b in unv], unverified_s=round(sum(b - a for a, b in unv) / 1000, 1),
                   window_s=round((w1 - w0) / 1000, 1), replay_start_rel_w0=int(seg0 - w0), exact=exact, trades_zero_dropped=zt, trades_dup_ids_dropped=dt_,
                   trade_id_holes=int(holes_id.sum()), trade_id_max_hole=int(holes_id.max()) if len(holes_id) else 0, px_excursion=exc,
                   out_of_view_trades=None)
        if NOSNAP:
            cov.update(nosnap=True, snaps_ignored_rel_w0=[int(x - w0) for x in ign], gaps_segment_rel_w0=[int(x - w0) for x in bk.gaps])
        if FLAGS:
            fl = []
            for h in hs:
                r = FLAGS.get((s["sym"], hname(h)))
                if r is not None:
                    tt = r.get("trades") or {}
                    miss = sum(n for _, n, x0, x1 in (tt.get("chft_missing_spans") or []) if x1 >= w0 and x0 <= w1)
                    fl.append(dict(h=hname(h), ob=r.get("ob"), brk=r.get("brk"), tr_missing_ids=miss, dup_ids=tt.get("chft_dup_ids")))
            cov["tk952"] = fl
        mon = s["day"][:7]
        cov["tk952_month"] = "book chain broken (Jun–Jul 2025)" if mon <= "2025-07" else "trades lost 4,15 % of ids (03.2026)" if mon == "2026-03" else ""
        m["cov"] = cov
        m["tick"] = (tick / R.PX) if tick else (bk.g / R.PX) if bk.g else None
        m["g_gcd"] = (bk.g / R.PX) if bk.g else None
        m["D"] = s["D"]
        m["n_norm"] = len(s["samples"])
        if not m["files"]:
            m["status"] = "nobook"
        else:
            m["status"] = "ok" if not unv and not tr_miss and not gw and not ob_miss else "partial"
        if s["samples"]:
            S_ = np.stack(s["samples"])[:, :, : s["D"] + 1]
            cs = np.cumsum(np.pad(S_, ((0, 0), (0, 0), (2, 3))), axis=2)
            W5 = cs[:, :, 5:] - cs[:, :, :-5]
            os.makedirs(f"{OUT}/n", exist_ok=True)
            np.savez(f"{OUT}/n/{s['sym']}-{s['anchor']}.npz", norm1=np.median(S_, axis=0).astype(np.float32),
                     norm5=np.median(W5[:, :, : s["D"] + 1], axis=0).astype(np.float32), normsum=np.median(S_.sum(axis=2), axis=0))
        metas.append(m)
    return metas, files


def one_coin(arg):
    sym, ss = arg
    F = Files(sym)
    t0 = time.time()
    out = []
    nfiles = nbytes = 0
    for s in ss:
        for k in ("anchor", "w0", "w1"):
            s[k] = int(s[k])
    with ThreadPoolExecutor(6) as ex:
        for seg0, seg1, group in segments(ss, merge=not NOSNAP):
            try:
                metas, files = do_segment(F, seg0, seg1, group, ex)
                nfiles += len(files)
                nbytes += sum(f["bytes"] for f in files.values())
            except (RuntimeError, ValueError) as e:
                metas = [dict({k: s[k] for k in ("ev", "src", "w", "sym", "anchor", "out", "day", "w0", "w1")}, status="error", why=str(e)) for s in group]
            out += metas
    with open(f"{OUT}/bytes.log", "a") as f:
        f.write(f"{sym} raw {F.bytes} files {F.nfiles} out {nbytes} hours {nfiles} {time.time() - t0:.0f}s 404:{','.join(F.n404)}\n")
    return out


def main(setups, raw, outdir, jobs=6, keep=False, only=None, limit=None, flags=None, level=None, nosnap=False):
    global RAW, OUT, KEEP, LEVEL, NOSNAP
    RAW, OUT, KEEP, NOSNAP = raw, outdir, keep, nosnap
    if level:
        LEVEL = level
    if flags:
        for ln in open(flags):
            r = json.loads(ln)
            FLAGS[(r["sym"], f"{r['day']}-{r['h']:02d}")] = r
    os.makedirs(outdir, exist_ok=True)
    done = set()
    if os.path.exists(f"{outdir}/meta.jsonl"):
        done = {(m["sym"], int(m["anchor"])) for m in map(json.loads, open(f"{outdir}/meta.jsonl")) if m.get("status") != "error"}
    by = {}
    for s in csv.DictReader(open(setups)):
        if (s["sym"], int(s["anchor"])) in done or (only and s["sym"] not in only):
            continue
        by.setdefault(s["sym"], []).append(s)
    items = sorted(by.items(), key=lambda kv: -len(kv[1]))
    if limit:
        items = [(k, sorted(v, key=lambda r: int(r["anchor"]))[:limit]) for k, v in items]
    n = 0
    t0 = time.time()
    with Pool(jobs) as p, open(f"{outdir}/meta.jsonl", "a") as fo:
        for ms in p.imap_unordered(one_coin, items):
            for m in ms:
                fo.write(json.dumps(m, default=str) + "\n")
                n += 1
            fo.flush()
    print(f"{n} setups written in {time.time() - t0:.0f} s")


if __name__ == "__main__":
    args = sys.argv[1:]
    opt = lambda k: args[args.index(k) + 1] if k in args else None  # noqa: E731
    pos = [x for i, x in enumerate(args) if not x.startswith("--") and (i == 0 or args[i - 1] not in ("--only", "--limit", "--flags", "--level"))]
    main(pos[0], pos[1], pos[2], int(pos[3]) if len(pos) > 3 else 6, "--keep-raw" in args, set(opt("--only").split(",")) if opt("--only") else None,
         int(opt("--limit")) if opt("--limit") else None, opt("--flags"), int(opt("--level")) if opt("--level") else None, "--nosnap" in args)
