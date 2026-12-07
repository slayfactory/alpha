#!/usr/bin/env python3
"""TK-930: per event — download the needed CryptoHFTData hours, replay the L2 book, keep a compact window, delete the raw hours.

  python3 extract.py <events.csv> <rawdir> <outdir> [jobs=6] [--keep-raw]

Events: TK-927 events (`/data/tk927/out/events.csv`) with day >= 2025-06-28 (CryptoHFTData history start).
Per event (coin-ordered, one process per coin):
  t        trade = the signal ms; touch = the ms of the lowest trade inside the pivot minute (CHFT trades without the provider's
           zero-price / zero-size rows — TK-937; ties -> the first).
  replay   orderbook hours covering [t − 90 min, t + 60 s]; a checkpoint snapshot resets the book (exact), otherwise the book is
           «warm» (validate.py: 15 min of diffs reproduce the provider's checkpoints within 1 % exactly, 29 / 29 coin-hours × 5 W).
           verified-from = (replay start, the end of a missing hour, or the last chain gap) + 30 min; a checkpoint after the last
           gap / hole verifies at once («exact» = the window's book descends from a checkpoint without a gap).
  status   ok · gap (verified-from > t − 60 s: a chain gap / missing hour inside the last 30 min before the window or in the window)
           · nohour (an orderbook hour of the window is 404) · notrades (no trades file / no trade in the pivot minute).
  normal   every 2 s in [max(verified-from, t − 60 min), t − 60 s]: bid / ask $ per tick-distance from the best price (0 … D, D = ticks
           to 1 % of the mid + 2); kept: medians per distance of the 1-level $ and of the 5-level window [d − 2, d + 2] (clipped at 0),
           median Σ$ within 1 % per side, sample count.
  window   the book at t − 60 s (levels within ±3 % of L) + every update row in [t − 60 s, t + 60 s] within ±3 % of L + every trade
           in [t − 60 s, t + 60 s] -> <outdir>/w/<sym>-<t>.npz; meta -> <outdir>/meta.jsonl.
Raw hour files are deleted after the coin is done (bytes downloaded logged in meta + <outdir>/bytes.log), unless --keep-raw.
"""
import csv
import datetime as dt
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chft  # noqa: E402
import l2  # noqa: E402
from report import good_trades  # noqa: E402

H = 3_600_000
PRE_REPLAY = 90 * 60_000
WARM = 30 * 60_000
NORM = 60 * 60_000
WIN = 60_000
STEP_NORM = 2_000
BAND = 0.03
RAW = OUT = None
KEEP = False


def hstart(t):
    return t // H * H


def hname(t):
    x = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)
    return x.date().isoformat(), x.hour


class Files:
    """per-coin download cache; byte counter; deletion at the end."""

    def __init__(self, sym):
        self.sym, self.bytes, self.n404, self.paths, self.loaded = sym, 0, [], set(), {}

    def get(self, h, kind):
        d, hh = hname(h)
        p = f"{RAW}/{self.sym}/{d}-{hh:02d}-{kind}.pq"
        if os.path.exists(p):
            self.paths.add(p)
            return p
        if os.path.exists(p + ".404"):
            return None
        os.makedirs(os.path.dirname(p), exist_ok=True)
        st, n = chft.fetch(self.sym, d, hh, kind, p)
        if st == "ok":
            self.bytes += n
            self.paths.add(p)
            return p
        if st == "404":
            open(p + ".404", "w").close()
            self.n404.append(f"{d}-{hh:02d}-{kind}")
            return None
        raise RuntimeError(f"{self.sym} {d} {hh} {kind}: {st}")

    def book(self, h):
        if ("ob", h) not in self.loaded:
            p = self.get(h, "orderbook")
            self.loaded[("ob", h)] = None if p is None else l2.load(p)
            self._trim()
        x = self.loaded[("ob", h)]
        return None if x is None else {k: v for k, v in x.items() if k != "_i"}

    def trades(self, h):
        if ("tr", h) not in self.loaded:
            p = self.get(h, "trades")
            if p is None:
                self.loaded[("tr", h)] = None
            else:
                t = chft.read(p, ["trade_time", "price", "quantity", "is_buyer_maker"])
                x = dict(t=t.column("trade_time").to_numpy(), px=t.column("price").to_numpy(zero_copy_only=False).astype("float64"),
                         qty=t.column("quantity").to_numpy(zero_copy_only=False).astype("float64"),
                         bm=t.column("is_buyer_maker").to_numpy(zero_copy_only=False))
                m = good_trades(x["px"], x["qty"])  # the provider's zero-price / zero-size rows are not prints (TK-937)
                self.loaded[("tr", h)] = {k: v[m] for k, v in x.items()}
            self._trim()
        return self.loaded[("tr", h)]

    def _trim(self):
        while len(self.loaded) > 8:
            self.loaded.pop(next(iter(self.loaded)))

    def cleanup(self):
        if KEEP:
            return
        for p in self.paths:
            if os.path.exists(p):
                os.remove(p)


def trades_span(F, a, b):
    parts = []
    for h in range(hstart(a), b, H):
        x = F.trades(h)
        if x is None:
            return None
        m = (x["t"] >= a) & (x["t"] < b)
        parts.append({k: v[m] for k, v in x.items()})
    return {k: np.concatenate([p[k] for p in parts]) for k in parts[0]}


def tick_of(book):
    ps = sorted(book.b)[-300:] + sorted(book.a)[:300]
    p = np.unique(np.round(np.array(ps), 10))
    df = np.round(np.diff(p), 12)
    return float(df[df > 0].min()) if len(df) else None


def prune(book, L):
    """drop levels > 5 % from the mid, every 30 s of the normal period only (a dropped level matters only if the price moves 4 %+ within
    30 s before the window; the window's own rows are never pruned)."""
    bb, ba = book.best()
    if bb is None or ba is None:
        return
    mid = (bb + ba) / 2
    lo, hi = min(mid * 0.95, L * 0.96), max(mid * 1.05, L * 1.04)  # the window keeps ±3 % of L: never pruned
    for p in [p for p in book.b if p < lo]:
        del book.b[p]
    for p in [p for p in book.a if p > hi]:
        del book.a[p]


def profile(book, tick, D):
    """bid / ask $ per tick distance 0..D from the best price (levels within 1 % of the mid only), Σ within 1 % per side."""
    if not book.b or not book.a:
        return None
    bp = np.fromiter(book.b.keys(), float, len(book.b))
    bq = np.fromiter(book.b.values(), float, len(book.b))
    ap = np.fromiter(book.a.keys(), float, len(book.a))
    aq = np.fromiter(book.a.values(), float, len(book.a))
    bb, ba = bp.max(), ap.min()
    if bb >= ba:
        return None
    mid = (bb + ba) / 2
    out = np.zeros((2, D + 2), dtype=np.float64)  # the last column collects anything beyond D (dropped by the caller)
    m = bp >= mid * 0.99
    out[0] = np.bincount(np.minimum(np.rint((bb - bp[m]) / tick).astype(np.int64), D + 1), weights=bp[m] * bq[m], minlength=D + 2)
    m = ap <= mid * 1.01
    out[1] = np.bincount(np.minimum(np.rint((ap[m] - ba) / tick).astype(np.int64), D + 1), weights=ap[m] * aq[m], minlength=D + 2)
    return out


def one_event(F, e):
    L = float(e["L"])
    t = int(e["t_ms"])
    meta = dict(e)
    meta["t_in"] = t
    if e["ev"] == "touch":
        tr = trades_span(F, t, t + 60_000)
        if tr is None or not len(tr["t"]):
            meta["status"] = "notrades"
            return meta, None
        t = int(tr["t"][int(np.argmin(tr["px"]))])  # argmin = the first lowest
    meta["t"] = t
    a, b = t - PRE_REPLAY, t + WIN + 1
    bk = l2.Book()
    hole_end = a  # end of the last missing hour (the replay restarts there)
    tick = D = init = None
    samples, upd, hours = [], [], []

    def verified_from():
        v = hole_end + WARM
        if bk.gaps:
            g = max(bk.gaps)
            v = max(v, min(g + WARM, min([x for x in bk.snaps if x > g], default=g + WARM)))
        if bk.snaps and max(bk.snaps) >= hole_end and not (bk.gaps and max(bk.gaps) > max(bk.snaps)):
            v = min(v, max(bk.snaps))  # a checkpoint after the last gap / hole: exact from there
        return v

    for h in range(hstart(a), b, H):
        d = F.book(h)
        if d is None:
            bk = l2.Book()
            hole_end = h + H
            continue
        hours.append(f"{hname(h)[0]}-{hname(h)[1]:02d}")
        if h == hstart(a):
            mm = d["t"] >= a
            d = {k: v[mm] for k, v in d.items()}
        for x in range(max(t - NORM, h), min(t - WIN, h + H), STEP_NORM):
            bk.run(d, until=x)
            if x >= verified_from():
                if tick is None:
                    tick = tick_of(bk)
                    bb, ba = bk.best()
                    D = int(np.ceil(0.01 * (bb + ba) / 2 / tick)) + 2 if tick and bb and ba else None
                if D:
                    pr = profile(bk, tick, D)
                    if pr is not None:
                        samples.append(pr)
                    if len(samples) % 15 == 1:
                        prune(bk, L)
        if h <= t - WIN < h + H:
            bk.run(d, until=t - WIN)
            init = {"b": {p: q for p, q in bk.b.items() if abs(p / L - 1) <= BAND}, "a": {p: q for p, q in bk.a.items() if abs(p / L - 1) <= BAND}}
            vf_init = verified_from()
            if tick is None:
                tick = tick_of(bk)
        i0 = d.get("_i", 0)
        sel = (d["t"][i0:] >= t - WIN) & (d["t"][i0:] < b) & (np.abs(d["px"][i0:] / L - 1) <= BAND)
        if sel.any():
            upd.append({k: d[k][i0:][sel] for k in ("t", "snap", "u", "bid", "px", "qty")})
        bk.run(d, until=b)
    meta["hours"] = hours
    if init is None:
        meta["status"] = "nohour"
        return meta, None
    win_gaps = [x for x in bk.gaps if t - WIN < x <= t + WIN]
    if init is None or hole_end > t - WIN:
        meta["status"] = "nohour"
    elif vf_init > t - WIN or win_gaps:
        meta["status"] = "gap"
        meta["why"] = f"verified from {int(vf_init - t)} ms rel t; window gaps {[int(x - t) for x in win_gaps][:5]}"
    else:
        meta["status"] = "ok"
    g_all = bk.gaps
    meta["gaps_total"] = len(g_all)
    meta["checkpoints"] = len(bk.snaps)
    sb = [x for x in bk.snaps if hole_end <= x <= t - WIN]
    meta["exact"] = bool(sb) and not any(max(sb) < x <= t + WIN for x in g_all)  # a checkpoint before the window, no gap after it
    meta["tick"] = tick
    meta["D"] = D
    meta["n_norm"] = len(samples)
    tr = trades_span(F, t - WIN, t + WIN + 1)
    if tr is None:
        meta["status"] = "notrades" if meta["status"] == "ok" else meta["status"]
        tr = dict(t=np.zeros(0, np.int64), px=np.zeros(0), qty=np.zeros(0), bm=np.zeros(0, bool))
    rec = {}
    if samples:
        S = np.stack(samples)[:, :, : D + 1]  # n × 2 × (D+1)
        cs = np.cumsum(np.pad(S, ((0, 0), (0, 0), (2, 3))), axis=2)
        W5 = cs[:, :, 5:] - cs[:, :, :-5]  # window [d−2, d+2]
        rec["norm1"] = np.median(S, axis=0).astype(np.float32)
        rec["norm5"] = np.median(W5[:, :, : D + 1], axis=0).astype(np.float32)
        rec["normsum"] = np.median(S.sum(axis=2), axis=0)
    U = {k: np.concatenate([x[k] for x in upd]) if upd else np.zeros(0) for k in ("t", "snap", "u", "bid", "px", "qty")}
    for k in ("b", "a"):
        rec[f"init_{k}_px"] = np.array(sorted(init[k]), dtype=np.float64)
        rec[f"init_{k}_q"] = np.array([init[k][p] for p in sorted(init[k])], dtype=np.float64)
    for k, v in U.items():
        rec[f"u_{k}"] = v
    for k, v in tr.items():
        rec[f"tr_{k}"] = v
    meta["snaps_in_window"] = [int(x - t) for x in bk.snaps if x > t - WIN]
    return meta, rec


def one_coin(arg):
    sym, evs = arg
    F = Files(sym)
    out = []
    need = set()
    for e in evs:  # prefetch every needed hour of the coin in parallel (downloads are latency-bound)
        t = int(e["t_ms"])
        need |= {(h, "orderbook") for h in range(hstart(t - PRE_REPLAY), t + 2 * WIN + 1, H)}
        need |= {(h, "trades") for h in range(hstart(t - WIN), t + 2 * WIN + 1, H)}
    from concurrent.futures import ThreadPoolExecutor

    def pre(x):
        try:
            F.get(*x)
        except RuntimeError:
            pass  # retried (and recorded) by the event itself

    with ThreadPoolExecutor(6) as ex:
        list(ex.map(pre, sorted(need)))
    try:
        for e in evs:
            try:
                meta, rec = one_event(F, e)
            except RuntimeError as ex:
                meta, rec = dict(e, status="download", why=str(ex)), None
            if rec is not None:
                np.savez_compressed(f"{OUT}/w/{sym}-{meta['t']}.npz", **rec)
            out.append(meta)
    finally:
        F.cleanup()
    with open(f"{OUT}/bytes.log", "a") as f:
        f.write(f"{sym} {F.bytes} {len(F.paths)} 404:{','.join(F.n404)}\n")
    for m in out:
        m["coin_bytes"] = F.bytes
    return out


def main(evs_path, raw, outdir, jobs=6, keep=False):
    global RAW, OUT, KEEP
    RAW, OUT, KEEP = raw, outdir, keep
    os.makedirs(f"{outdir}/w", exist_ok=True)
    done = set()
    if os.path.exists(f"{outdir}/meta.jsonl"):
        done = {(m["sym"], m["t_in"]) for m in map(json.loads, open(f"{outdir}/meta.jsonl")) if "t_in" in m}
    by = {}
    for e in csv.DictReader(open(evs_path)):
        if e["day"] < "2025-06-28" or (e["sym"], int(e["t_ms"])) in done:
            continue
        by.setdefault(e["sym"], []).append(e)
    for v in by.values():
        v.sort(key=lambda r: int(r["t_ms"]))
    n = 0
    with Pool(jobs) as p, open(f"{outdir}/meta.jsonl", "a") as fo:
        for ms in p.imap_unordered(one_coin, sorted(by.items(), key=lambda kv: -len(kv[1]))):
            for m in ms:
                fo.write(json.dumps(m, default=str) + "\n")
                n += 1
            fo.flush()
    print(f"{n} events written")


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    main(a[0], a[1], a[2], int(a[3]) if len(a) > 3 else 6, "--keep-raw" in sys.argv)
