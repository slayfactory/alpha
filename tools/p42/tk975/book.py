#!/usr/bin/env python3
"""TK-975 order-book walk: at what size per trade the E5 taker entry and the 150-bps stop of the fixed cell walk the Binance book
by > 2 bps (CryptoHFTData orderbook hour files, 2026 tick era).

  python3 book.py sample <v2b_ev_dir> <out.csv> [n_other=120]
  python3 book.py run <sample.csv> <rawdir> <out.jsonl> [jobs=2]
  python3 book.py report <out.jsonl> <out.md>

Trades: V2b event rows li == 1 (X720, 30-day extreme, slow ≤ 38 bps), rank ≤ 100, cell (take 200, stop 150, τ 1 800 s) = index 35
(603 rows). Sample = every stop (kind 2) + n_other of the rest by systematic sampling over (month, rank) order.
Book at a time T = the last diff row per price with t < T, replayed from max(T − 90 min, the last chain break before T) (CHFT 2026
hour files carry no snapshots: the book is «warm», as extract955 / replay955; a level untouched for 90 min is missing → depth is
under-counted, the walk over-counted = conservative). Entry = taker on side d at te (long: buy the asks); stop = taker on −d at
te + off. Walk(S $) = VWAP of the first S $ on that side vs the best price, bps. cap2 = $ resting within 2 bps of the best price.
Sanity per book: crossed / spread, the mid vs the last trade print before T (CHFT trades file of the hour).
"""
import csv
import datetime as dt
import glob
import json
import os
import sys
from multiprocessing import Pool

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chft  # noqa: E402  (tools/p42/tk930/chft.py, copied beside this file on srv)

H = 3_600_000
WARM = 90 * 60_000
CELL = 35  # (200, 150, 1 800) in v2b's grid: OS [30, 50, 75, 100, 150, 200] × SS [0, 150] × TAUS [300, 900, 1 800]
SIZES = [500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000]
RAW = None


def month(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m")


def hname(h):
    x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
    return x.date().isoformat(), x.hour


def cmd_sample(evdir, out, n_other=120):
    rows = []
    for f in sorted(glob.glob(f"{evdir}/*.npz")):
        a = np.load(f)
        if "li" not in a.files:
            continue
        for i in np.nonzero((a["li"] == 1) & (a["rank"] <= 100))[0]:
            rows.append(dict(sym=str(a["sym"]), d=int(a["d"][i]), t0=int(a["t0"][i]), te=int(a["te"][i]), off=int(a["off"][i][CELL]),
                             kind=int(a["kind"][i][CELL]), g=round(float(a["g"][i][CELL]), 3), rank=int(a["rank"][i]), m60=round(float(a["m60"][i]), 2)))
    stops = [r for r in rows if r["kind"] == 2]
    rest = sorted((r for r in rows if r["kind"] != 2), key=lambda r: (month(r["te"]), r["rank"], r["sym"], r["te"]))
    k = len(rest) / n_other
    pick = stops + [rest[int(i * k + k / 2)] for i in range(n_other)]
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(pick[0]))
        w.writeheader()
        w.writerows(sorted(pick, key=lambda r: (r["sym"], r["te"])))
    print(len(rows), "rows;", len(stops), "stops;", len(pick), "picked")


def fetch(sym, h, kind):
    d, hh = hname(h)
    p = f"{RAW}/{sym}-{d}-{hh:02d}-{kind}.pq"
    if os.path.exists(p):
        return p
    if os.path.exists(p + ".404"):
        return None
    st, _ = chft.fetch(sym, d, hh, kind, p)
    if st == "ok":
        return p
    if st == "404":
        open(p + ".404", "w").close()
        return None
    raise RuntimeError(f"{sym} {d} {hh} {kind}: {st}")


def load_book(path):
    t = chft.read(path, ["event_time", "final_update_id", "prev_final_update_id", "side", "price", "quantity"])
    return dict(t=t.column("event_time").to_numpy(), u=pc.cast(t.column("final_update_id"), pa.float64()).to_numpy(zero_copy_only=False),
                pu=pc.cast(t.column("prev_final_update_id"), pa.float64()).to_numpy(zero_copy_only=False),
                bid=pc.equal(t.column("side"), "bid").to_numpy(zero_copy_only=False),
                p=pc.cast(t.column("price"), pa.float64()).to_numpy(zero_copy_only=False),
                q=pc.cast(t.column("quantity"), pa.float64()).to_numpy(zero_copy_only=False))


def gaps_of(d):
    """times of chain breaks: a message's pu != the previous message's u (messages = runs of equal u)."""
    u, pu, t = d["u"], d["pu"], d["t"]
    if len(u) < 2:
        return np.zeros(0, np.int64)
    st = np.flatnonzero(np.r_[True, u[1:] != u[:-1]])
    prev_u = u[st[1:] - 1]
    bad = (pu[st[1:]] == pu[st[1:]]) & (pu[st[1:]] != prev_u)
    return t[st[1:]][bad]


def side_at(d, m, T, t_from):
    sel = m & (d["t"] >= t_from) & (d["t"] < T)
    p, q = d["p"][sel][::-1], d["q"][sel][::-1]
    up, first = np.unique(p, return_index=True)  # first in reversed order = the last update per price
    uq = q[first]
    keep = uq > 0
    return up[keep], uq[keep]


def walk(px, qx, best, sizes, sign):
    """px ascending from the best price on the taker side; sign +1 buy (asks), −1 sell (bids). -> {size: bps or None}, cap2 $."""
    usd = px * qx
    cum = np.cumsum(usd)
    out = {}
    for s in sizes:
        k = int(np.searchsorted(cum, s, "left"))
        if k >= len(px):
            out[s] = None
            continue
        got = cum[k - 1] if k else 0.0
        qty = (qx[:k].sum() if k else 0.0) + (s - got) / px[k]
        vwap = s / qty
        out[s] = round(sign * (vwap - best) / best * 1e4, 3)
    lim = best * (1 + sign * 2e-4)
    cap2 = float(usd[(px <= lim) if sign > 0 else (px >= lim)].sum())
    return out, round(cap2, 1)


def book_at(sym, T, sign):
    hs = list(range((T - WARM) // H * H, T // H * H + H, H))
    parts, miss = [], []
    for h in hs:
        p = fetch(sym, h, "orderbook")
        if p is None:
            miss.append(h)
            continue
        parts.append(load_book(p))
    if not parts or (T // H * H) in miss:
        return dict(err="no book hour")
    d = {k: np.concatenate([x[k] for x in parts]) for k in parts[0]}
    g = gaps_of(d)
    g = g[(g >= T - WARM) & (g < T)]
    t_from = max([T - WARM] + [max(h for h in miss if h < T) + H] if miss else [T - WARM])
    if len(g):
        t_from = max(t_from, int(g.max()))
    bp, bq = side_at(d, d["bid"], T, t_from)
    ap, aq = side_at(d, ~d["bid"], T, t_from)
    if not len(bp) or not len(ap):
        return dict(err="empty side")
    bb, ba = bp[-1], ap[0]
    res = dict(warm_ms=int(T - t_from), gaps=int(len(g)), crossed=bool(bb >= ba), spread_bps=round((ba - bb) / ((ba + bb) / 2) * 1e4, 3))
    if bb >= ba:  # phantom levels: drop bids >= best ask's neighbourhood is ambiguous — flag only
        return {**res, "err": "crossed"}
    tr = fetch(sym, T // H * H, "trades")
    if tr is not None:
        x = chft.read(tr, ["trade_time", "price"])
        tt = x.column("trade_time").to_numpy()
        pp = pc.cast(x.column("price"), pa.float64()).to_numpy(zero_copy_only=False)
        k = int(np.searchsorted(tt, T, "left")) - 1
        if k >= 0:
            res["last_vs_mid_bps"] = round((pp[k] - (ba + bb) / 2) / ((ba + bb) / 2) * 1e4, 3)
            res["last_age_ms"] = int(T - tt[k])
    if sign > 0:
        w, cap2 = walk(ap, aq, ba, SIZES, 1)
    else:
        w, cap2 = walk(bp[::-1], bq[::-1], bb, SIZES, -1)
    return {**res, "walk": {str(k): v for k, v in w.items()}, "cap2": cap2}


def one(r):
    out = dict(r)
    try:
        out["entry"] = book_at(r["sym"], r["te"], r["d"])
        if r["kind"] == 2:
            out["stop"] = book_at(r["sym"], r["te"] + r["off"], -r["d"])
    except Exception as e:  # noqa: BLE001
        out["err"] = repr(e)
    return out


def init(raw):
    global RAW
    RAW = raw


def cmd_run(sample, raw, out, jobs=2):
    os.makedirs(raw, exist_ok=True)
    with open(sample) as f:
        rows = [{k: (int(v) if k in ("d", "t0", "te", "off", "kind", "rank") else (float(v) if k in ("g", "m60") else v)) for k, v in r.items()}
                for r in csv.DictReader(f)]
    done = set()
    if os.path.exists(out):
        with open(out) as f:
            done = {(j["sym"], j["te"]) for j in map(json.loads, f)}
    todo = [r for r in rows if (r["sym"], r["te"]) not in done]
    # group by coin so a worker reuses the coin's hour files, then drops them
    by = {}
    for r in todo:
        by.setdefault(r["sym"], []).append(r)
    with Pool(jobs, initializer=init, initargs=(raw,)) as pool, open(out, "a") as f:
        for res in pool.imap_unordered(coin, list(by.values())):
            for x in res:
                f.write(json.dumps(x) + "\n")
            f.flush()
            print(res[0]["sym"], len(res), flush=True)


def coin(rs):
    out = [one(r) for r in rs]
    for p in glob.glob(f"{RAW}/{rs[0]['sym']}-*"):
        os.remove(p)
    return out


def q(v, x):
    return float(np.quantile(v, x)) if len(v) else float("nan")


def cmd_report(src, out):
    R = [json.loads(x) for x in open(src)]
    txt = []
    for leg in ("entry", "stop"):
        B = [r[leg] for r in R if leg in r]
        ok = [b for b in B if "walk" in b and abs(b.get("last_vs_mid_bps", 0)) <= 25]
        bad = len(B) - len(ok)
        txt.append(f"### {leg}: n {len(ok)} books (excluded {bad}: no book / crossed / mid > 25 bps off the last print)\n")
        txt.append(f"spread median {q([b['spread_bps'] for b in ok], .5):.2f} bps · cap within 2 bps median {q([b['cap2'] for b in ok], .5):,.0f} $ · "
                   f"p10 {q([b['cap2'] for b in ok], .1):,.0f} $ · warm-up median {q([b['warm_ms'] / 60000 for b in ok], .5):.0f} min\n")
        txt.append("| size $ | mean walk bps | median | p75 | p90 | max | share > 2 bps |\n|---|---|---|---|---|---|---|")
        for s in SIZES:
            v = np.array([b["walk"][str(s)] if b["walk"][str(s)] is not None else 1e9 for b in ok])
            txt.append(f"| {s:,} | {np.minimum(v, 300).mean():.2f} | {q(v, .5):.2f} | {q(v, .75):.2f} | {q(v, .9):.2f} | {v.max():.1f} | {100 * (v > 2).mean():.0f} % |")
        txt.append("")
        # by rank band
        txt.append("| ranks | n | cap 2 bps median $ | walk 2 k$ median / p90 | walk 5 k$ median / p90 | walk 20 k$ median / p90 |\n|---|---|---|---|---|---|")
        for lo, hi in ((1, 10), (11, 30), (31, 60), (61, 100)):
            sel = [b for r, b in zip([r for r in R if leg in r], B) if b in ok and lo <= r["rank"] <= hi]
            if not sel:
                continue
            w5 = [1e9 if b["walk"]["5000"] is None else b["walk"]["5000"] for b in sel]
            w20 = [1e9 if b["walk"]["20000"] is None else b["walk"]["20000"] for b in sel]
            w2 = [1e9 if b["walk"]["2000"] is None else b["walk"]["2000"] for b in sel]
            txt.append(f"| {lo}–{hi} | {len(sel)} | {q([b['cap2'] for b in sel], .5):,.0f} | {q(w2, .5):.2f} / {q(w2, .9):.2f} | {q(w5, .5):.2f} / {q(w5, .9):.2f} | {q(w20, .5):.2f} / {q(w20, .9):.2f} |")
        txt.append("")
    open(out, "w").write("\n".join(txt) + "\n")
    print("\n".join(txt))


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "sample":
        cmd_sample(sys.argv[2], sys.argv[3], *(int(x) for x in sys.argv[4:5]))
    elif c == "run":
        cmd_run(sys.argv[2], sys.argv[3], sys.argv[4], *(int(x) for x in sys.argv[5:6]))
    else:
        cmd_report(sys.argv[2], sys.argv[3])
