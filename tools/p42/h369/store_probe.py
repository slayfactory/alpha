#!/usr/bin/env python3
"""H-369 design critic: does a TK-956 trimmed store (.t956) carry what the park's order-flow features need?  Per coin-day: the columns,
the book-batch cadence, the row flags, and one pass of the TK-935 accounting (tools/p42/tk935/pressure.py rules: add / cancel / fill /
refill / blink per level, trades matched by price) over the whole band — counts and seconds.  No outcome is read.

  python3 store_probe.py <store root> <out.jsonl> SYM:DAY [SYM:DAY …]
"""
import json
import sys
import time

import numpy as np

sys.path.insert(0, "/data/tk977/code/tk956")
import pack  # noqa: E402

BLINK_MS, REFILL_MS, MIN_USD = 3000, 1000, 2500.0


def probe(root, sym, day):
    t0 = time.time()
    meta, c = pack.read(f"{root}/{sym}/{day}.t956")
    t_read = time.time() - t0
    tick, k0, qd = meta["tick"], meta["k0"], meta["qd"]
    bt, bk, bq, bb, bf = (c[x] for x in ("b_t", "b_k", "b_q", "b_bid", "b_f"))
    ut = np.unique(bt)
    gaps = np.diff(ut)
    res = dict(sym=sym, day=day, bytes=meta.get("bytes"), cols=sorted(c), meta_keys=sorted(meta), tick_bps=None, book_rows=int(len(bt)),
               flags={int(v): int(n) for v, n in zip(*np.unique(bf, return_counts=True))}, resets=int(len(c["rs_i"])),
               anchors=int(len(c["an_t"])), trades=int(len(c.get("tr_t", []))), batches=int(len(ut)),
               batch_gap_ms=[float(np.percentile(gaps, p)) for p in (10, 50, 90, 99)], rows_per_batch=float(len(bt) / max(len(ut), 1)),
               unv_spans=len(meta.get("cov", {}).get("unv", [])), gaps=len(meta.get("cov", {}).get("gaps", [])), read_s=round(t_read, 2))
    usd1 = tick * 10.0 ** -qd  # $ of one (tick · qty unit): usd = (k + k0) · q · usd1
    res["tick_bps"] = round(1e4 / (float(np.median(bk)) + k0), 3)
    tr_t, tr_k, tr_q, tr_bm = (c[x].tolist() for x in ("tr_t", "tr_k", "tr_q", "tr_bm"))
    rs = set(c["rs_i"].tolist())
    at, alo, ahi = c["an_t"].tolist(), c["an_lo"].tolist(), c["an_hi"].tolist()
    B = ({}, {})          # side -> tick -> q   (0 = ask, 1 = bid)
    TR = ({}, {})         # traded qty at the level since its last update
    LF = ({}, {})         # recent fills at the level: list of (t, q)
    PA = ({}, {})         # pending add: (t, q)
    n = dict(add=0, cancel=0, fill=0, refill=0, blink=0, first_seen=0)
    u = dict(add=0.0, cancel=0.0, fill=0.0, refill=0.0, blink=0.0, first_seen=0.0)
    seen = (set(), set())
    i_tr, j, ntr, na = 0, 0, len(tr_t), len(at)
    t1 = time.time()
    warm_end = int(bt[0]) + 3_600_000
    for i, (t, k, q, bid, f) in enumerate(zip(bt.tolist(), bk.tolist(), bq.tolist(), bb.tolist(), bf.tolist())):
        while j < na and at[j] <= t:
            lo, hi = alo[j], ahi[j]
            for d in B + TR + LF + PA:
                for kk in [kk for kk in d if kk < lo or kk > hi]:
                    del d[kk]
            j += 1
        while i_tr < ntr and tr_t[i_tr] <= t:
            s = 1 if tr_bm[i_tr] else 0  # buyer is the maker -> the print hit a bid
            kk = tr_k[i_tr]
            TR[s][kk] = TR[s].get(kk, 0) + tr_q[i_tr]
            i_tr += 1
        if i in rs:
            for d in B + TR + LF + PA:
                d.clear()
            seen[0].clear()
            seen[1].clear()
        s = 1 if bid else 0
        old = B[s].get(k, 0)
        if q == 0:
            B[s].pop(k, None)
        else:
            B[s][k] = q
        if f == 2 or t < warm_end:  # an enter row sets the level, it is not flow; the first hour warms the book up
            seen[s].add(k)
            TR[s].pop(k, None)
            continue
        px = (k + k0) * usd1
        d = q - old
        tr = TR[s].pop(k, 0)
        if d < 0:
            fill = min(-d, tr)
            canc = -d - fill
            if fill:
                n["fill"] += 1
                u["fill"] += fill * px
                LF[s].setdefault(k, []).append((t, fill))
                PA[s].pop(k, None)
            if canc * px >= MIN_USD:
                n["cancel"] += 1
                u["cancel"] += canc * px
                pa = PA[s].pop(k, None)
                if pa and t - pa[0] <= BLINK_MS and canc >= 0.5 * pa[1] and not fill:
                    n["blink"] += 1
                    u["blink"] += pa[1] * px
        elif d > 0:
            if k not in seen[s]:
                n["first_seen"] += 1
                u["first_seen"] += d * px
            if d * px >= MIN_USD:
                n["add"] += 1
                u["add"] += d * px
                PA[s][k] = (t, d)
            rec = [x for x in LF[s].get(k, ()) if t - x[0] <= REFILL_MS]
            if rec:
                r = min(d, sum(x[1] for x in rec))
                n["refill"] += 1
                u["refill"] += r * px
            LF[s].pop(k, None)
        seen[s].add(k)
    res.update(n=n, usd={kk: round(v) for kk, v in u.items()}, account_s=round(time.time() - t1, 1))
    return res


if __name__ == "__main__":
    with open(sys.argv[2], "a") as fo:
        for a in sys.argv[3:]:
            sym, day = a.split(":")
            try:
                r = probe(sys.argv[1], sym, day)
            except Exception as e:  # noqa: BLE001
                r = dict(sym=sym, day=day, err=repr(e))
            fo.write(json.dumps(r) + "\n")
            fo.flush()
            print(json.dumps(r)[:1500])
