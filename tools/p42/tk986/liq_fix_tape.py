#!/usr/bin/env python3
"""TK-986 critic round 1 items 6 + 7: where a print sits on OUR tape (data.binance.vision aggTrades, format v2) and how large it is against the same-side tape, by regime and size class.

  python3 liq_fix_tape.py <out json> raw <dl dir> <day> <hours csv> <SYM,SYM,...>                       cascade case (raw vendor liquidation files)
  python3 liq_fix_tape.py <out json> compact <liq all dir[,dir2]> <N hours> <seed> <per-hour coin cap>   random sample of compact hour files (days >= 2026-11-14 skipped)

Per print: delta = T - stamp of the latest same-side tape row at or before T (ms; none within 5 s = missing); tape1 = same-side tape notional in (T - 1000, T]; tape2 = in (T - 1000, T + 150];
r1 = print / tape1, r2 = print / tape2. Groups: regime (E - T < 900 or 900..1100 / > 1100 do not matter here: regime = file month before / after 2026-04-14), size class (<10k, 10k-100k, >=100k).
Output per group: n, share delta == 0 / <= 5 / <= 100 / <= 150 ms / none, share r1 > 1, share r2 > 1, r1 p50 / p90 / p99, Sum print / Sum tape1 (r > 1 prints are NOT capped).
"""
import glob
import json
import os
import random
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ev_tape  # noqa: E402
import liq_visible as lv  # noqa: E402
import vlib  # noqa: E402
import pyarrow.parquet as pq  # noqa: E402

ST = ev_tape.Store(ev_tape.ROOT25, ev_tape.ROOT26, keep=4)


def rows_of(sym, pr, tag):
    if not pr:
        return []
    lo = min(p[2] for p in pr) - 6000
    hi = max(p[2] for p in pr) + 1500
    T, P, V, B, okd = ST.span(sym, lo, hi)
    out = []
    for side, nt, t, e, rc in pr:
        if not okd.get(t // ev_tape.DAY_MS, False) or len(T) == 0:
            continue
        want = side == "BUY"
        i1 = np.searchsorted(T, t, "right")
        i0 = np.searchsorted(T, t - 1000, "right")
        i2 = np.searchsorted(T, t + 150, "right")
        m1 = B[i0:i1] == want
        m2 = B[i0:i2] == want
        t1 = float(V[i0:i1][m1].sum()); t2 = float(V[i0:i2][m2].sum())
        j = np.searchsorted(T, t, "right") - 1
        delta = None
        k = j
        while k >= 0 and t - T[k] <= 5000:
            if B[k] == want:
                delta = int(t - T[k]); break
            k -= 1
        out.append(dict(tag=tag, nt=nt, delta=delta, t1=t1, t2=t2))
    return out


def summarize(rs):
    if not rs:
        return dict(n=0)
    nt = np.array([x["nt"] for x in rs]); t1 = np.array([x["t1"] for x in rs]); t2 = np.array([x["t2"] for x in rs])
    de = np.array([(-1 if x["delta"] is None else x["delta"]) for x in rs])
    r1 = np.where(t1 > 0, nt / np.maximum(t1, 1e-12), np.nan); r2 = np.where(t2 > 0, nt / np.maximum(t2, 1e-12), np.nan)
    ok1 = np.isfinite(r1); ok2 = np.isfinite(r2)
    f = lambda a: round(float(a), 3)  # noqa: E731
    return dict(n=len(rs), d0=f((de == 0).mean()), d5=f(((de >= 0) & (de <= 5)).mean()), d100=f(((de >= 0) & (de <= 100)).mean()), d150=f(((de >= 0) & (de <= 150)).mean()), none=f((de < 0).mean()),
                r1_gt1=f((r1[ok1] > 1).mean()) if ok1.any() else None, r2_gt1=f((r2[ok2] > 1).mean()) if ok2.any() else None,
                r1_p50=f(np.percentile(r1[ok1], 50)) if ok1.any() else None, r1_p90=f(np.percentile(r1[ok1], 90)) if ok1.any() else None, r1_p99=f(np.percentile(r1[ok1], 99)) if ok1.any() else None,
                sum_ratio=f(nt.sum() / max(t1.sum(), 1e-9)))


def groups(rs, key):
    res = {}
    for name, sub in key(rs).items():
        res[name] = summarize(sub)
    return res


def main():
    out, mode = sys.argv[1], sys.argv[2]
    allr = []
    if mode == "raw":
        dl, day, hours, syms = sys.argv[3:7]
        for s in syms.split(","):
            allr += rows_of(s, lv.prints_raw(dl, day, hours, s), "casc")
    else:
        d, nh, seed, cap = sys.argv[3:7]
        files = sorted({os.path.basename(f): f for dd in d.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values(), key=os.path.basename)
        files = [f for f in files if os.path.basename(f)[:10] < "2026-11-14"]
        random.Random(int(seed)).shuffle(files)
        for f in files[:int(nh)]:
            h = os.path.basename(f)[:-8]
            tag = "old" if h < "2026-04-14" else "new"
            t = pq.read_table(f, columns=["sym", "side", "trade_time", "event_time", "recv_ms", "notional"]).to_pydict()
            by = {}
            for i, s in enumerate(t["sym"]):
                by.setdefault(s, []).append((t["side"][i], t["notional"][i], t["trade_time"][i], t["event_time"][i], t["recv_ms"][i]))
            for s in sorted(by, key=lambda s: -len(by[s]))[:int(cap)]:
                allr += rows_of(s, by[s], tag)
    size = lambda rs: {"<10k": [x for x in rs if x["nt"] < 1e4], "10k-100k": [x for x in rs if 1e4 <= x["nt"] < 1e5], ">=100k": [x for x in rs if x["nt"] >= 1e5], "all": rs}  # noqa: E731
    res = {}
    for tag in sorted({x["tag"] for x in allr}):
        sub = [x for x in allr if x["tag"] == tag]
        for k, v in groups(sub, size).items():
            res[f"{tag} {k}"] = v
    json.dump(res, open(out, "w"), indent=1)
    for k, v in res.items():
        print(k, v)


if __name__ == "__main__":
    main()
