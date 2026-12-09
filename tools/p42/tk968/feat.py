#!/usr/bin/env python3
"""TK-968 (prereg PS-1267): per-frame features of every TK-955 setup — the TK-954 park (129 + the 7 TK-935 unit variants) and the TK-950 28,
frames every 250 ms over the owner window [t − 3 min, t + 3 min] and, for trades still open, up to the exit (t = the signal; touches = the
extreme trade of the touch minute). A frame at τ uses book rows / trades with time < τ (liquidations received < τ). Replay from t − 4 min.

  python3 feat.py <tk955 win root> <natr.csv> <liq dir> <out dir> [jobs] [--limit N] [--only i,j,…]

Out: <out>/f/<i>.npz (tau, X park, XE extra, X9 TK-950, bad = frame inside an unverified span / a missing hour), <out>/info.jsonl (one line per
setup: meta fields, frame range, eat events, errors), <out>/features.tsv.
"""
import argparse
import csv
import json
import os
import sys
import time
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk954"))
sys.path.insert(0, os.path.join(HERE, "..", "tk955"))
import f950  # noqa: E402
import park  # noqa: E402

PRE, POST, LOOK = 180_000, 180_000, 60_000
HOUR = 3_600_000
KS = (100, 50, 25, 20, 10, 5, 4, 3, 2)  # candidate grid multiples (critic FIX 2: the TK-955 tick = gcd of all replayed prices can be too fine)
K_SHARE, K_MIN_ROWS = 0.999, 500
ROOT = None
NATR = {}


def old_range(w, t_lo, t_hi):
    """the TK-930 window dict (window.Window.old_format semantics) over [t_lo, t_hi]: the trimmed ±view at t_lo as init, then every change of
    the trimmed view with t_lo <= t_row <= t_hi as u_* rows, trades in [t_lo, t_hi], the normals."""
    import replay955
    b, a = {}, {}
    bt, bk, bp, bq = w.bt, w.bk, w.bp, w.bq
    n = len(bt)
    i = int(np.searchsorted(bt, t_lo, "left"))
    # the book at t_lo: replay rows < t_lo from the last reset before t_lo
    rs = np.flatnonzero(bk[:i] == 2)
    j0 = int(rs[-1]) if len(rs) else 0
    for k, p, q in zip(bk[j0:i].tolist(), bp[j0:i].tolist(), bq[j0:i].tolist()):
        w._apply(b, a, k, p, q)
    pb, pa = replay955.trim(b, a, w.view_pm)
    z = {}
    for s, side in (("b", pb), ("a", pa)):
        ps = sorted(side)
        z[f"init_{s}_px"] = np.array(ps, dtype=np.float64) / w.px
        z[f"init_{s}_q"] = np.array([side[p] for p in ps], dtype=np.float64) / w.qx
    T, BID, PX, Q = [], [], [], []
    tl, kl, pl, ql = bt.tolist(), bk.tolist(), bp.tolist(), bq.tolist()
    vpm = w.view_pm

    def bounds():
        if not b or not a:
            return None
        s_ = max(b) + min(a)
        return -((-(1000 - vpm) * s_) // 2000), ((1000 + vpm) * s_) // 2000
    bd = bounds()
    while i < n and tl[i] <= t_hi:
        t_ = tl[i]
        ch_b, ch_a, reset = set(), set(), False
        while i < n and tl[i] == t_:
            k = kl[i]
            if k == 2:
                reset = True
            elif k == 1:
                ch_b.add(pl[i])
            else:
                ch_a.add(pl[i])
            w._apply(b, a, k, pl[i], ql[i])
            i += 1
        nbd = bounds()
        if reset or nbd != bd or nbd is None or bd is None:
            # the view bounds moved (or a side emptied / a reset): the full diff, as Window.old_format
            cb, ca = replay955.trim(b, a, vpm)
            for bid, new, old in ((True, cb, pb), (False, ca, pa)):
                for p in sorted(old.keys() | new.keys()):
                    q = new.get(p, 0)
                    if q != old.get(p, 0):
                        T.append(t_), BID.append(bid), PX.append(p), Q.append(q)
            pb, pa = cb, ca
        else:
            # same bounds: only the touched prices can change in the view (same order as the full diff: bids, then asks, by price)
            lo_, hi_ = nbd
            for bid, chg, src, view in ((True, ch_b, b, pb), (False, ch_a, a, pa)):
                for p in sorted(chg):
                    inside = p >= lo_ if bid else p <= hi_
                    q = src.get(p, 0) if inside else 0
                    if q != view.get(p, 0):
                        T.append(t_), BID.append(bid), PX.append(p), Q.append(q)
                        if q:
                            view[p] = q
                        else:
                            view.pop(p, None)
        bd = nbd
    z.update(u_t=np.array(T, np.int64), u_snap=np.zeros(len(T), bool), u_u=np.zeros(len(T)), u_bid=np.array(BID, bool),
             u_px=np.array(PX, np.float64) / w.px, u_qty=np.array(Q, np.float64) / w.qx)
    tr = w.trades
    if tr is None:
        z.update(tr_t=np.zeros(0, np.int64), tr_px=np.zeros(0), tr_qty=np.zeros(0), tr_bm=np.zeros(0, bool))
    else:
        m = (tr["t"] >= t_lo) & (tr["t"] <= t_hi)
        z.update(tr_t=tr["t"][m], tr_px=tr["p"][m], tr_qty=tr["q"][m], tr_bm=tr["bm"][m])
    z.update(w.norm)
    return z


def eff_k(bp, g):
    """the effective book grid as a multiple k of the TK-955 tick g (int price units): the largest k in KS with >= 99,9 % of the book rows'
    prices on the k·g grid (>= 500 rows; else 1). BEATUSDT 24.12.2025: g = 1e-5 from 24 off-grid rows in 4 M, the book lives on 1e-4."""
    if len(bp) < K_MIN_ROWS or g <= 0:
        return 1, 1.0
    for k in KS:
        sh = float((bp % (k * g) == 0).mean())
        if sh >= K_SHARE:
            return k, sh
    return 1, 1.0


def rebin(z, k):
    """normals on the k-times coarser grid: norm1 summed over each group of k fine distances (exact while the book lives on the coarse grid:
    every fine distance off a multiple of k has median 0); norm5 = Σ norm1c over [d − 2, d + 2] clipped at 0 (approximation: the sum of
    medians, not the median of sums — measured on k = 1 setups, scan.tsv n5_ratio); normsum unchanged. -> (z', D')."""
    n1 = np.asarray(z["norm1"], np.float64)
    nc = -(-n1.shape[1] // k)
    n1c = np.pad(n1, ((0, 0), (0, nc * k - n1.shape[1]))).reshape(2, nc, k).sum(2)
    cs = np.cumsum(np.pad(n1c, ((0, 0), (2, 3))), axis=1)
    n5c = cs[:, 5:] - cs[:, :-5]
    z = dict(z, norm1=n1c.astype(np.float32), norm5=n5c[:, :nc].astype(np.float32))
    return z, nc - 1


def bad_mask(meta, taus):
    cov = meta.get("cov") or {}
    bad = np.zeros(len(taus), bool)
    w0 = int(meta["w0"])
    for a, b in cov.get("unverified_spans_rel_w0") or []:
        bad |= (taus >= w0 + a) & (taus < w0 + b)
    for h in (cov.get("ob_missing") or []) + (cov.get("tr_missing") or []):
        try:
            import datetime as dt
            h0 = int(dt.datetime.strptime(str(h)[:13], "%Y-%m-%d-%H").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        except ValueError:
            continue
        bad |= (taus >= h0) & (taus < h0 + HOUR + LOOK)
    return bad


def one(arg):
    i, meta, out = arg
    t_start = time.time()
    try:
        from window import Window
        t = int(meta["t"])
        ex = int(meta["exit"]) if meta.get("exit") else None
        f_lo = t - PRE
        f_hi = min(max(t + POST, ex or 0), int(meta["w1"]))
        # replay / trades from t − 4 min: Window cuts trades at its w0 -> pass the earlier start
        m2 = dict(meta, w0=min(int(meta["w0"]), f_lo - LOOK))
        w = Window(ROOT, m2)
        t_lo = max(f_lo - LOOK, int(w.bt[0]) + 1 if len(w.bt) else f_lo - LOOK)
        t_lo = t_lo + ((f_lo - t_lo) % 250)  # frames on the f_lo grid (never before the first stored row)
        ext = f_hi + 2_500  # eat label look-ahead (labels only)
        z = old_range(w, t_lo, ext)
        if "norm1" not in z or "normsum" not in z or "norm5" not in z:
            return dict(i=i, err="no normal")
        g = int(round(float(meta["tick"]) * w.px))
        sel = (w.bt >= t_lo) & (w.bt <= ext) & (w.bk != 2)
        k, k_sh = eff_k(w.bp[sel].astype(np.int64), g)
        if k > 1:
            z, Dk = rebin(z, k)
            meta = dict(meta, tick=g * k / w.px, D=Dk)
        key = (meta["ev"], meta["sym"], int(meta["anchor"]))
        _, res, err = park.compute(z, meta, key, t_lo, ext + 500, extra=True)
        if res is None:
            return dict(i=i, err=f"park {err}")
        tp, Xp, XE = res
        N = NATR.get(meta["sym"], NATR.get("*"))
        X9, t9, inf = f950.compute(z, meta, t_lo, ext, f_lo, N)
        if len(t9) != len(tp) or not np.array_equal(t9, tp):
            return dict(i=i, err=f"grid park {len(tp)} vs f950 {len(t9)}")
        keep = (tp >= f_lo) & (tp <= f_hi)
        bad = bad_mask(meta, tp[keep])
        np.savez(f"{out}/f/{i}.npz", tau=tp[keep], X=Xp[keep], XE=XE[keep], X9=X9[keep], bad=bad)
        rec = {k: meta.get(k) for k in ("ev", "src", "w", "sym", "anchor", "L", "out", "kind", "pnl", "exit", "day", "t", "status", "tick")}
        rec.update(tick=meta["tick"], k=k, k_share=k_sh)
        rec.update(i=i, f_lo=f_lo, f_hi=f_hi, t_lo=t_lo, n=int(keep.sum()), bad=int(bad.sum()), N=N, s=round(time.time() - t_start, 2), **inf)
        return rec
    except Exception as e:  # noqa: BLE001 — counted, never silent
        return dict(i=i, err=repr(e)[:300])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("root")
    ap.add_argument("natr")
    ap.add_argument("liq")
    ap.add_argument("out")
    ap.add_argument("jobs", type=int, nargs="?", default=4)
    ap.add_argument("--limit", type=int)
    ap.add_argument("--only")
    a = ap.parse_args()
    global ROOT
    ROOT = a.root
    by = {}
    for r in csv.DictReader(open(a.natr)):
        by.setdefault(r["sym"], []).append(float(r["N"]))
    for s, v in by.items():
        NATR[s] = float(np.median(v))
    NATR["*"] = float(np.median([x for v in by.values() for x in v]))
    M = [json.loads(l) for l in open(f"{a.root}/meta.jsonl")]
    idx = list(range(len(M)))
    if a.only:
        idx = [int(x) for x in a.only.split(",")]
    if a.limit:
        idx = idx[: a.limit]
    os.makedirs(f"{a.out}/f", exist_ok=True)
    done = set()
    if os.path.exists(f"{a.out}/info.jsonl"):
        done = {json.loads(l)["i"] for l in open(f"{a.out}/info.jsonl")}
    todo = [i for i in idx if i not in done]
    park.LIQ = park.load_liq(a.liq, {M[i]["sym"] for i in todo})
    print(f"setups {len(todo)} (done {len(done)}) · liq hours {len(park.LIQ_HOURS)}", flush=True)
    with open(f"{a.out}/features.tsv", "w") as fo:
        fo.write("block\tname\tfamily\tsource\tdefinition\n")
        for f in park.FEATS:
            fo.write("X\t" + "\t".join(f) + "\n")
        for f in park.EXTRA:
            fo.write("XE\t" + "\t".join(f) + "\n")
        for f in f950.FEATS:
            fo.write(f"X9\t{f}\ttk950\tTK-950\tframes3.FEATS\n")
    t0 = time.time()
    n = 0
    with Pool(a.jobs) as p, open(f"{a.out}/info.jsonl", "a") as fo:
        for rec in p.imap_unordered(one, [(i, M[i], a.out) for i in todo], chunksize=1):
            fo.write(json.dumps(rec, default=float) + "\n")
            fo.flush()
            n += 1
            if n % 100 == 0:
                print(f"{n}/{len(todo)} · {time.time() - t0:.0f} s", flush=True)
    print(f"done {n} in {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main()
