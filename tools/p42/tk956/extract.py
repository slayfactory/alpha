#!/usr/bin/env python3
"""TK-956 pass 1: CryptoHFTData coin-days -> the trimmed store (book within ±1,5 % of mid, integer ticks, columnar, zstd), raw deleted.

  python3 extract.py <jobs.csv sym,day> <rawdir> <outdir> [workers=6] [--keep-raw]

Per coin-day: the hours [day − 1 h, day + 24 h) (the first one warms the book up), orderbook + trades. Vectorised per hour (numpy):
  ticks     k = rint(px / tick), tick = the day's smallest price step; quantity q = rint(qty · 10^qd), qd = the day's quantity decimals.
  band      a reference R = the last clean trade price, re-anchored when the price leaves R ± M (5 bps); kept book rows are those within
            R ± B (1,8 %), so the book within ±1,5 % of mid is exact while |mid − R| ≤ 30 bps (checked per frame by the consumers).
            At a re-anchor the levels that enter the band are written as `enter` rows (their quantity at that moment, from the full
            replay state); a consumer drops the levels outside the new band at every anchor (table an_*).
  snapshot  a provider snapshot resets the book: rs_i = the kept-row index where the reset happens (before that row), rs_t its time.
  chain     update messages must chain (pu = previous u, the l2.py rule, snapshot exception kept) — a break is a gap: the book is
            unverified from the gap to the next snapshot, at most 30 min (the TK-930 warm rule; 2025 hours carry no snapshots at all —
            the book is «warm»: levels updated since the start); a missing orderbook hour clears the book (a reset) — unverified the
            same way; the coin-day starts one hour early so its own hours are warm (meta unv).
  trades    zero-price / zero-size rows dropped (TK-937), repeated ids dropped (TK-952), id holes written as spans (meta tr_holes).
Out: <outdir>/<sym>/<day>.t956 + one line per coin-day in <outdir>/meta.jsonl (resumable).
"""
import csv
import datetime as dt
import json
import math
import os
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
import chft  # noqa: E402
import l2  # noqa: E402
import pack  # noqa: E402

H = 3_600_000
WARM = 30 * 60_000
M = 0.0005
B = 0.018
RAW = OUT = None
KEEP = False


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def hname(h):
    x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
    return x.strftime("%Y-%m-%d"), x.hour


def fetch(sym, h, kind):
    d, hh = hname(h)
    p = f"{RAW}/{sym}/{d}-{hh:02d}-{kind}.pq"
    if os.path.exists(p):
        return p, 0
    os.makedirs(os.path.dirname(p), exist_ok=True)
    for _ in range(3):
        st, n = chft.fetch(sym, d, hh, kind, p)
        if st == "ok":
            return p, n
        if st == "404":
            return None, 0
        time.sleep(5)
    raise RuntimeError(f"{sym} {d} {hh} {kind}: {st}")


def nice_tick(px):
    u = np.unique(px)
    dd = np.diff(u)
    dd = dd[dd > 0]
    md = float(dd.min())
    e = math.floor(math.log10(md) + 1e-9)
    t = round(md / 10 ** e) * 10 ** e
    return float(f"{t:.12g}")


def decimals(q):
    q = q[q > 0]
    for d in range(10):
        x = q * 10 ** d
        if np.all(np.abs(x - np.rint(x)) < 1e-6 * np.maximum(1, x)):
            return d
    return 9


def load_trades(p):
    t = chft.read(p, ["trade_time", "price", "quantity", "is_buyer_maker", "trade_id"])
    col = lambda c: t.column(c).to_numpy(zero_copy_only=False)  # noqa: E731
    return dict(t=col("trade_time").astype(np.int64), px=col("price").astype(np.float64), qty=col("quantity").astype(np.float64),
                bm=col("is_buyer_maker").astype(bool), id=col("trade_id").astype(np.int64))


class State:
    """the full book after the last processed hour: sorted lid (side·2^40 + k) -> q (a «warm» book: levels updated since the last clear;
    a provider snapshot replaces it). clear_t = the moment the book was last cleared (the start, a missing hour) — unverified for WARM."""

    def __init__(self, t0):
        self.lid = np.zeros(0, np.int64)
        self.q = np.zeros(0, np.int64)
        self.clear_t = t0
        self.last_u = None
        self.after_snap = False
        self.R = None  # current reference tick
        self.lo = self.hi = None


SIDE = np.int64(1) << np.int64(40)


def one_hour(S, ob, tr, tick, qd, h, out, cov):
    """process one hour; append kept rows / anchors / resets to out; update S."""
    n = len(ob["t"])
    t = ob["t"].astype(np.int64)
    snap = ob["snap"]
    u = ob["u"]
    pu = ob["pu"]
    bid = ob["bid"]
    k = np.rint(ob["px"] / tick).astype(np.int64)
    bad = np.abs(ob["px"] / tick - k) > 1e-4
    cov["off_tick_rows"] += int(bad.sum())
    q = np.rint(ob["qty"] * 10 ** qd).astype(np.int64)
    lid = np.where(bid, SIDE, 0) + k
    idx = np.arange(n)
    # snapshot starts (l2.Book: a snapshot row when not in a snapshot or a different u starts a new snapshot)
    prev_snap = np.concatenate([[False], snap[:-1]])
    prev_u = np.concatenate([[np.nan], u[:-1]])
    sstart = snap & (~prev_snap | (u != prev_u))
    ss = idx[sstart]
    # chain: a new diff message = a diff row whose u differs from the previous row's u or follows a snapshot row
    newmsg = ~snap & (prev_snap | (u != prev_u))
    newmsg[0] = not snap[0]
    lastu = np.concatenate([[np.nan if S.last_u is None else S.last_u], u[:-1]])
    aft = np.concatenate([[S.after_snap], snap[:-1]])
    m = newmsg & ~np.isnan(lastu) & ~np.isnan(pu) & (pu != lastu) & ~(aft & (pu < lastu) & (lastu <= u))
    gaps = t[m]
    # unverified spans (the TK-930 rule): from a gap or a clear to the next snapshot start, at most WARM
    unv = []
    starts = [int(x) for x in gaps] + ([S.clear_t] if S.clear_t is not None else [])
    S.clear_t = None
    for g in sorted(starts):
        nx = t[ss][t[ss] >= g] if len(ss) else np.zeros(0, np.int64)
        unv.append([int(g), int(min(nx[0], g + WARM)) if len(nx) else int(g + WARM)])
    # reference R: last clean trade price, re-anchored on a move > M
    an = []  # (T, R)
    if S.R is None:
        if tr is not None and len(tr["t"]):
            S.R = int(np.rint(tr["px"][0] / tick))
        elif len(ss):
            j = ss[0]
            e = ss[1] if len(ss) > 1 else n
            bb = k[j:e][bid[j:e]]
            aa = k[j:e][~bid[j:e]]
            if len(bb) and len(aa):
                S.R = int((bb.max() + aa.min()) // 2)
        if S.R is None:
            return
    an.append((h, S.R))
    if tr is not None and len(tr["t"]):
        tk = np.rint(tr["px"] / tick).astype(np.int64)
        b100 = tr["t"] // 100
        last = np.flatnonzero(np.diff(np.concatenate([b100, [b100[-1] + 1]])) != 0)  # last trade of each 100-ms bin
        R = S.R
        for i in last:
            x = int(tk[i])
            if abs(x - R) > M * R:
                R = x
                an.append((int(b100[i] * 100 + 100), R))
        S.R = R
    aT = np.array([a[0] for a in an], np.int64)
    aR = np.array([a[1] for a in an], np.int64)
    alo = np.floor(aR * (1 - B)).astype(np.int64)
    ahi = np.ceil(aR * (1 + B)).astype(np.int64)
    # kept rows
    ja = np.searchsorted(aT, t, "right") - 1
    ja[ja < 0] = 0
    keep = (k >= alo[ja]) & (k <= ahi[ja])
    # state queries for entering levels: last row per lid before position iT, after the last snapshot start before iT
    order = np.lexsort((idx, lid))
    slid = lid[order]

    def state(qlid, iT):
        qlid = np.asarray(qlid, np.int64)
        if not len(qlid):
            return np.zeros(0, np.int64), np.zeros(0, bool)
        lo_ = np.searchsorted(slid, qlid, "left")
        hi_ = np.searchsorted(slid, qlid, "right")
        res = np.zeros(len(qlid), np.int64)
        okk = np.ones(len(qlid), bool)
        s_last = ss[ss < iT].max() if len(ss) and (ss < iT).any() else None
        for j in range(len(qlid)):
            rows = order[lo_[j]: hi_[j]]
            rows = rows[rows < iT]
            if s_last is not None:
                rows = rows[rows >= s_last]
                res[j] = q[rows[-1]] if len(rows) else 0
            elif len(rows):
                res[j] = q[rows[-1]]
            else:
                p = np.searchsorted(S.lid, qlid[j])
                res[j] = S.q[p] if p < len(S.lid) and S.lid[p] == qlid[j] else 0
        return res, okk

    ent = []  # (T, side, k, q)
    prev_lo, prev_hi = (S.lo, S.hi) if S.lo is not None else (alo[0], ahi[0])
    for j in range(len(aT)):
        lo_, hi_ = alo[j], ahi[j]
        if j > 0 or S.lo is not None:
            new = [x for x in range(lo_, hi_ + 1) if x < prev_lo or x > prev_hi]
        else:
            new = []  # the first anchor of the coin-day: the band is filled by the hour-start state below
        if j == 0 and S.lo is None:
            new = list(range(lo_, hi_ + 1))
        if new:
            iT = int(np.searchsorted(t, aT[j], "left"))
            ks = np.array(new, np.int64)
            for side in (1, 0):
                ql = side * SIDE + ks
                v, okk = state(ql, iT)
                sel = (v > 0) & okk
                for kk, vv in zip(ks[sel], v[sel]):
                    ent.append((int(aT[j]), side, int(kk), int(vv)))
        prev_lo, prev_hi = lo_, hi_
    S.lo, S.hi = int(alo[-1]), int(ahi[-1])
    # merge kept rows with enter rows (enter rows go before the book rows of the same ms)
    kt, kk_, kq, kb, kf = t[keep], k[keep], q[keep], bid[keep], np.where(snap[keep], 1, 0).astype(np.int8)
    kidx = idx[keep]
    if ent:
        E = np.array(ent, np.int64)
        et, eb, ek, eq = E[:, 0], E[:, 1].astype(bool), E[:, 2], E[:, 3]
        pos = np.searchsorted(kt, et, "left")
        kt = np.insert(kt, pos, et)
        kk_ = np.insert(kk_, pos, ek)
        kq = np.insert(kq, pos, eq)
        kb = np.insert(kb, pos, eb)
        kf = np.insert(kf, pos, np.full(len(et), 2, np.int8))
        kidx = np.insert(kidx, pos, np.full(len(et), -1))
    # resets: the kept-row index of the first kept row at or after each snapshot start
    base = out["nrows"]
    for s0 in ss:
        r = int(np.searchsorted(kidx[kidx >= 0], s0, "left"))  # index among real rows
        real = np.flatnonzero(kidx >= 0)
        ri = int(real[r]) if r < len(real) else len(kidx)
        out["rs_i"].append(base + ri)
        out["rs_t"].append(int(t[s0]))
    out["b"].append((kt, kk_, kq, kb, kf))
    out["nrows"] += len(kt)
    out["an"].append((aT, alo, ahi))
    cov["gaps"].extend(int(x) for x in gaps)
    cov["unv"].extend(unv)
    cov["raw_rows"] += n
    cov["kept_rows"] += int(keep.sum())
    cov["enter_rows"] += len(ent)
    # carry the full end state
    s_last = ss.max() if len(ss) else None
    if s_last is not None:
        sel = idx >= s_last
        L, Q = lid[sel], q[sel]
        base_lid = base_q = None
    else:
        L, Q = lid, q
        base_lid, base_q = S.lid, S.q
    if len(L):
        rL = L[::-1]
        uL, first = np.unique(rL, return_index=True)
        uQ = Q[::-1][first]
    else:
        uL, uQ = np.zeros(0, np.int64), np.zeros(0, np.int64)
    if base_lid is not None and len(base_lid):
        miss = ~np.isin(base_lid, uL)
        uL = np.concatenate([uL, base_lid[miss]])
        uQ = np.concatenate([uQ, base_q[miss]])
        o = np.argsort(uL)
        uL, uQ = uL[o], uQ[o]
    nz = uQ > 0
    S.lid, S.q = uL[nz], uQ[nz]
    S.last_u = float(u[-1]) if n else S.last_u
    S.after_snap = bool(snap[-1]) if n else S.after_snap


def one_day(job):
    """job = (sym, day): the coin-day [day − 1 h, day + 24 h); or (sym, day, h_from, h_to): a window of whole hours [h_from, h_to] (TK-956
    amendment 9b §7: per-candidate windows [signal − 90 min, signal]); the first 30 min are the warm-up, the frames start 60 min after
    h_from (meta w0 / pre / w1 for walls.process), the store file is <sym>/<day>.h<h_from>.t956."""
    sym, day = job[:2]
    t0 = time.time()
    d0 = ms(day)
    win = len(job) > 2
    hours = list(range(int(job[2]), int(job[3]) + H, H)) if win else list(range(d0 - H, d0 + 24 * H, H))
    need = [(h, kd) for h in hours for kd in ("orderbook", "trades")]
    meta = dict(sym=sym, day=day, M=M, B=B)
    if win:
        meta.update(w0=hours[0] + 2 * WARM, pre=WARM, w1=hours[-1] + H, h_from=hours[0])
    try:
        with ThreadPoolExecutor(6) as ex:
            got = dict(zip(need, ex.map(lambda x: fetch(sym, *x), need)))
    except Exception as e:  # noqa: BLE001
        meta.update(status="download", why=repr(e))
        return meta
    paths = {x: p for x, (p, _) in got.items()}
    meta["raw_bytes"] = int(sum(n for _, n in got.values()))
    meta["ob_missing"] = [hname(h)[1] for h in hours if paths[(h, "orderbook")] is None]
    meta["tr_missing"] = [hname(h)[1] for h in hours if paths[(h, "trades")] is None]
    try:
        # tick / qty decimals from the first available hour of the day itself
        probe = [p for (h, kd), p in sorted(paths.items()) if kd == "orderbook" and p and (h >= d0 or win)]
        if not probe:
            meta["status"] = "nobook"
            return meta
        ob0 = l2.load(probe[0])
        tick = nice_tick(ob0["px"])
        qd = decimals(ob0["qty"])
        meta.update(tick=tick, qd=qd)
        S = State(hours[0])
        out = dict(b=[], an=[], rs_i=[], rs_t=[], nrows=0)
        cov = dict(gaps=[], unv=[], raw_rows=0, kept_rows=0, enter_rows=0, off_tick_rows=0)
        TR = []
        holes = []
        nz = ndup = 0
        for h in hours:
            pt = paths[(h, "trades")]
            tr = None
            if pt:
                tr = load_trades(pt)
                good = (tr["px"] > 0) & (tr["qty"] > 0)
                nz += int((~good).sum())
                _, first = np.unique(tr["id"], return_index=True)
                kp = np.zeros(len(tr["id"]), bool)
                kp[first] = True
                ndup += int((~kp).sum())
                tr = {kk: v[good & kp] for kk, v in tr.items()}
                o = np.argsort(tr["id"], kind="stable")
                ids = tr["id"][o]
                hs = np.flatnonzero(np.diff(ids) > 1)
                for i in hs:
                    holes.append([int(tr["t"][o][i]), int(tr["t"][o][i + 1]), int(ids[i + 1] - ids[i] - 1)])
                TR.append(tr)
            po = paths[(h, "orderbook")]
            if po is None:
                S.lid, S.q = np.zeros(0, np.int64), np.zeros(0, np.int64)
                S.last_u = None
                S.clear_t = h + H
                cov["unv"].append([h, h + H])
                out["rs_i"].append(out["nrows"])  # the book is cleared after a missing hour
                out["rs_t"].append(h + H)
                continue
            ob = l2.load(po)
            ob.pop("_i", None)
            one_hour(S, ob, tr, tick, qd, h, out, cov)
            if not KEEP:
                os.remove(po)
        if not KEEP:
            for (h, kd), p in paths.items():
                if p and os.path.exists(p):
                    os.remove(p)
        if not out["b"]:
            meta["status"] = "empty"
            return meta
        bt = np.concatenate([x[0] for x in out["b"]])
        bk = np.concatenate([x[1] for x in out["b"]])
        k0 = int(np.median(bk)) if len(bk) else 0
        cols = dict(b_t=bt, b_k=bk - k0, b_q=np.concatenate([x[2] for x in out["b"]]), b_bid=np.concatenate([x[3] for x in out["b"]]),
                    b_f=np.concatenate([x[4] for x in out["b"]]), rs_i=np.array(out["rs_i"], np.int64), rs_t=np.array(out["rs_t"], np.int64),
                    an_t=np.concatenate([x[0] for x in out["an"]]), an_lo=np.concatenate([x[1] for x in out["an"]]) - k0,
                    an_hi=np.concatenate([x[2] for x in out["an"]]) - k0)
        if TR:
            T = {kk: np.concatenate([x[kk] for x in TR]) for kk in TR[0]}
            o = np.argsort(T["t"], kind="stable")
            T = {kk: v[o] for kk, v in T.items()}
            tk = np.rint(T["px"] / tick).astype(np.int64)
            meta["tr_off_tick"] = int((np.abs(T["px"] / tick - tk) > 1e-4).sum())
            cols.update(tr_t=T["t"], tr_k=tk - k0, tr_q=np.rint(T["qty"] * 10 ** qd).astype(np.int64), tr_bm=T["bm"], tr_id=T["id"])
        meta.update(k0=k0, cov=cov, tr_zero=nz, tr_dup=ndup, tr_holes=holes[:500], tr_holes_n=len(holes), tr_holes_ids=int(sum(x[2] for x in holes)))
        os.makedirs(f"{OUT}/{sym}", exist_ok=True)
        name = f"{day}.h{hours[0]}" if win else day
        meta["bytes"] = pack.write(f"{OUT}/{sym}/{name}.t956", cols, delta=("b_t", "rs_t", "an_t", "tr_t", "tr_id", "rs_i"), meta=meta)
        meta["status"] = "ok"
    except Exception as e:  # noqa: BLE001
        import traceback
        meta.update(status="error", why=repr(e), tb=traceback.format_exc()[-800:])
    finally:
        if not KEEP:
            for p in paths.values():
                if p and os.path.exists(p):
                    os.remove(p)
    meta["sec"] = round(time.time() - t0, 1)
    return meta


def main(jobs, raw, outdir, workers=6, keep=False):
    global RAW, OUT, KEEP
    RAW, OUT, KEEP = raw, outdir, keep
    os.makedirs(outdir, exist_ok=True)
    done = set()
    mp = f"{outdir}/meta.jsonl"
    key = lambda m: (m["sym"], m["day"]) + ((int(m["h_from"]),) if m.get("h_from") is not None else ())  # noqa: E731
    if os.path.exists(mp):
        done = {key(m) for m in map(json.loads, open(mp)) if m.get("status") in ("ok", "nobook", "empty")}
    rows = list(csv.DictReader(open(jobs)))
    if rows and "h_from" in rows[0]:  # windowed jobs (sym, day, h_from, h_to)
        J = [(r["sym"], r["day"], int(r["h_from"]), int(r["h_to"])) for r in rows]
        J = [j for j in J if j[:3] not in done]
    else:
        J = [(r["sym"], r["day"]) for r in rows if (r["sym"], r["day"]) not in done]
    t0 = time.time()
    n = 0
    with Pool(workers) as p, open(mp, "a") as fo:
        for m in p.imap_unordered(one_day, J):
            fo.write(json.dumps(m, default=str) + "\n")
            fo.flush()
            n += 1
            if n % 20 == 0:
                print(f"{n}/{len(J)} {time.time() - t0:.0f}s", flush=True)
    print(f"done {n} in {time.time() - t0:.0f}s", flush=True)


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    main(a[0], a[1], a[2], int(a[3]) if len(a) > 3 else 6, "--keep-raw" in sys.argv)
