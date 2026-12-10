#!/usr/bin/env python3
"""TK-984 part B: the CryptoHFTData Binance L2 book + tape around every fill of the P-42 base trades (since 28.06.2025).

  nice -n 19 python3 ext984.py <trades.jsonl> <rawdir> <outdir> [jobs=2] [--only SYM,SYM] [--limit N]

Per trade (one per (sym, sig); K5N + e ⊂ K0N + e): the book is replayed (tk955 IntBook: full book, snapshots, chain rule, restart at a
break) from entry − 90 min (TK-955 warm-up); captured at every capture time T = the state after every message with event time < T
(strictly before: no look-ahead) — T = every fill of a non-limit order (e1 / e2 / stop / rt: the engine fill ms = trigger + 4 ms), every
limit place ms + 4 ms (take queue at arrival), and every lot's last take fill ms (residual close); both sides within ±25 % of the mid.
Tape = the clean CHFT trades (zero rows and repeated ids dropped, TK-937 / TK-952) in [entry − 1 s, exit + 1 s]. The book stream is the
100-ms diff stream (probe 10.12: message spacing p5 101 ms, median 103 ms), so cap_tb = the event time of the last applied message is
stored: cap984 brings the book from cap_tb to T with the prints in (cap_tb, T) (causal: all before T).
Raw hours are downloaded per segment (overlapping trades of a coin merged) and deleted right after it — never whole days kept.
Coverage (meta): ok = book hours present over [entry − 90 min, exit], no missing hour / chain break in [entry − 30 min, exit]
(TK-930 30-min rule), tape hours present, the book not crossed at any capture.
Out: <outdir>/b/<sym>-<sig>.npz (cap_t, cap_tb, cap_off_b, cap_off_a, bp, bq, ap, aq: ints 1e-8 / 1e-3; tt, tp, tq, tbm), <outdir>/meta.jsonl.
"""
import json
import os
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for d in ("tk955", "tk930"):
    sys.path.insert(0, os.path.join(HERE, "..", d))
sys.path.insert(0, HERE)
import extract955 as X  # noqa: E402
import replay955 as R  # noqa: E402

H = 3_600_000
PRE = 90 * 60_000
WARM = 30 * 60_000
LAT = 4
CAP_PM = 250  # ±25 % of the mid captured
OUT = None


class Book(R.IntBook):
    """the full integer book without the view emission (only the full dicts are read)."""

    t_last = 0

    def message(self, t, *a):
        super().message(t, *a)
        self.t_last = t

    def view(self, t, cb, ca, full=False):
        return

    def reset_view(self, t):
        return

    def capture(self):
        if self.bb is None or self.ba is None:
            return None
        mid2 = self.bb + self.ba
        lo, hi = mid2 * (1000 - CAP_PM) // 2000, mid2 * (1000 + CAP_PM) // 2000
        bp = sorted((p for p in self.b if p >= lo), reverse=True)
        ap = sorted(p for p in self.a if p <= hi)
        return (np.array(bp, np.int64), np.array([self.b[p] for p in bp], np.int64),
                np.array(ap, np.int64), np.array([self.a[p] for p in ap], np.int64), self.bb >= self.ba, self.t_last)


def cap_times(tr):
    """capture times of a trade (sorted, unique)."""
    ts = set()
    last_take = {}
    for lot, oid, role, typ, ev, ms, px, su, note in tr["orders"]:
        if ev == "fill" and typ != "limit":
            ts.add(ms)
        if ev == "place" and typ == "limit":
            ts.add(ms + LAT)
        if ev == "fill" and typ == "limit":
            last_take[lot] = max(last_take.get(lot, 0), ms)
    ts |= set(last_take.values())
    ts.add(tr["ent"])
    return sorted(ts)


def segments(trs):
    segs = []
    for t in sorted(trs, key=lambda t: t["ent"]):
        a, e = t["ent"] - PRE, max(cap_times(t)[-1], t["ext"]) + 1000
        if segs and a <= segs[-1][1]:
            segs[-1][1] = max(segs[-1][1], e)
            segs[-1][2].append(t)
        else:
            segs.append([a, e, [t]])
    return segs


def do_segment(F, seg0, seg1, trs, ex):
    obh = list(range(X.hstart(seg0), seg1 + 1, H))
    trh = sorted({h for t in trs for h in range(X.hstart(t["ent"]), t["ext"] + 1001, H)})
    want = [(h, "orderbook") for h in obh] + [(h, "trades") for h in trh]
    while X.raw_gb() > X.RAW_CAP_GB:
        time.sleep(10)
    try:
        paths = dict(zip(want, ex.map(lambda x: F.get(*x), want)))
        return _segment(seg0, trs, obh, trh, paths)
    finally:
        for x in want:
            F.drop(*x)


def _segment(seg0, trs, obh, trh, paths):
    TR = {}
    for h in trh:
        p = paths[(h, "trades")]
        if p is not None:
            TR[h] = X.load_trades(p)[0]
    caps = sorted((T, i) for i, t in enumerate(trs) for T in cap_times(t))
    got = [dict() for _ in trs]
    bk = Book()
    holes = []
    k = 0

    def take(i, T):
        got[i][T] = bk.capture()

    for h in obh:
        d = None if paths[(h, "orderbook")] is None else R.load_book(paths[(h, "orderbook")])
        if d is None:
            holes.append((h, h + H))
            bk.clear(h)
            bk.last_u = None
            while k < len(caps) and caps[k][0] < h + H:
                take(caps[k][1], caps[k][0])
                k += 1
            continue
        if h == X.hstart(seg0):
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
            while k < len(caps) and caps[k][0] <= t:  # capture at T: every message with time < T applied, none with time >= T
                take(caps[k][1], caps[k][0])
                k += 1
            msg(t, S[i0], U[i0], PU[i0], B[i0:i1], P[i0:i1], Q[i0:i1])
    while k < len(caps):
        take(caps[k][1], caps[k][0])
        k += 1

    metas = []
    for i, t in enumerate(trs):
        a, b = t["ent"] - 1000, t["ext"] + 1000
        parts = [x for hh, x in sorted(TR.items()) if hh + H > a and hh <= b]
        tape = {kk: np.concatenate([x[kk] for x in parts]) for kk in parts[0]} if parts else None
        if tape is not None:
            m = (tape["t"] >= a) & (tape["t"] <= b)
            tape = {kk: v[m] for kk, v in tape.items()}
        ts = sorted(got[i])
        cs = [got[i][x] for x in ts]
        w0, w1 = t["ent"] - WARM, max(ts[-1], t["ext"])
        ob_miss = [X.hname(h0) for h0, h1 in holes if h1 > t["ent"] - PRE and h0 <= w1]
        gaps = [g for g in bk.gaps if w0 <= g <= w1]
        tr_miss = [X.hname(h) for h in range(X.hstart(t["ent"]), t["ext"] + 1001, H) if h not in TR]
        crossed = sum(1 for c in cs if c is None or c[4])
        empty = sum(1 for c in cs if c is None)
        status = "ok" if not ob_miss and not gaps and not tr_miss and not crossed else "partial"
        if cs and all(c is not None for c in cs):
            ob = np.cumsum([0] + [len(c[0]) for c in cs])
            oa = np.cumsum([0] + [len(c[2]) for c in cs])
            arr = dict(cap_t=np.array(ts, np.int64), cap_tb=np.array([c[5] for c in cs], np.int64), cap_off_b=ob, cap_off_a=oa, bp=np.concatenate([c[0] for c in cs]), bq=np.concatenate([c[1] for c in cs]),
                       ap=np.concatenate([c[2] for c in cs]), aq=np.concatenate([c[3] for c in cs]))
            if tape is not None:
                arr.update(tt=tape["t"], tp=tape["p"], tq=tape["q"], tbm=tape["bm"].astype(bool))
            os.makedirs(f"{OUT}/b", exist_ok=True)
            np.savez_compressed(f"{OUT}/b/{t['sym']}-{t['sig']}.npz", **arr)
        else:
            status = "nobook"
        metas.append(dict(sym=t["sym"], sig=t["sig"], ent=t["ent"], ext=t["ext"], day=t["day"], status=status, ob_missing=ob_miss, gaps=len(gaps),
                          tr_missing=tr_miss, crossed_caps=crossed, empty_caps=empty, ncap=len(ts), tape_n=0 if tape is None else int(len(tape["t"])),
                          replay_start=seg0, snaps_before=sum(1 for s in bk.snaps if s <= t["ent"])))
    return metas


def one_coin(arg):
    sym, trs = arg
    F = X.Files(sym)
    t0 = time.time()
    out = []
    with ThreadPoolExecutor(6) as ex:
        for seg0, seg1, group in segments(trs):
            try:
                out += do_segment(F, seg0, seg1, group, ex)
            except (RuntimeError, ValueError) as e:
                out += [dict(sym=t["sym"], sig=t["sig"], ent=t["ent"], day=t["day"], status="error", why=str(e)) for t in group]
    with open(f"{OUT}/bytes.log", "a") as f:
        f.write(f"{sym} raw {F.bytes} files {F.nfiles} trades {len(trs)} {time.time() - t0:.0f}s 404:{','.join(F.n404)}\n")
    return out


def main(src, raw, outdir, jobs=2, only=None, limit=None):
    global OUT
    OUT = outdir
    X.RAW, X.OUT, X.KEEP = raw, outdir, False
    X.RAW_CAP_GB = 8.0
    os.makedirs(outdir, exist_ok=True)
    done = set()
    if os.path.exists(f"{outdir}/meta.jsonl"):
        done = {(m["sym"], m["sig"]) for m in map(json.loads, open(f"{outdir}/meta.jsonl")) if m.get("status") != "error"}
    by, seen = {}, set()
    for ln in open(src):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        if t["day"] < "2025-06-28" or key in seen or key in done or (only and t["sym"] not in only):
            continue
        seen.add(key)
        by.setdefault(t["sym"], []).append(t)
    items = sorted(by.items(), key=lambda kv: -len(kv[1]))
    if limit:
        items = items[:limit]
    n, t0 = 0, time.time()
    with Pool(jobs) as p, open(f"{outdir}/meta.jsonl", "a") as fo:
        for ms in p.imap_unordered(one_coin, items):
            for m in ms:
                fo.write(json.dumps(m) + "\n")
                n += 1
            fo.flush()
    print(f"{n} trades written in {time.time() - t0:.0f} s")


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda k: a[a.index(k) + 1] if k in a else None  # noqa: E731
    pos = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in ("--only", "--limit"))]
    main(pos[0], pos[1], pos[2], int(pos[3]) if len(pos) > 3 else 2, set(opt("--only").split(",")) if opt("--only") else None,
         int(opt("--limit")) if opt("--limit") else None)
