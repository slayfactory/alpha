#!/usr/bin/env python3
"""TK-1044 lever B (H-394): tape sensors HANG / BURST at the signal time D, the price twin ret10, and the P42_XE row builder of the trigger cells BT (protocol PS section 6.3).
Label-blind: reads only `rows_in.csv` (id, sym, sig, ent; no outcome column) and the tick store; never joins a pnl / class.

  srv: /data/tk592/venv/bin/python -I probe_tape.py scores <rows_in.csv> <out dir>      -> scores_tape.csv + prints.npz (all prints of (D - 70 s, D + 61 s] per row, for BT)
       /data/tk592/venv/bin/python -I probe_tape.py bt     <rows_in.csv> <out dir> <cuts.json>      -> xe_bt.csv (the P42_XE rows of BT0 / BT1 / BT2 / BT-D1 / BTg1), bt_rows.csv (per row: fire time, fill gap)

Definitions (protocol 6.3; every count is of prints, taker side from the tick store: `b` = taker BUY, a taker-sell print is `~b`):
  BURST(t) = (taker-sell prints in (t - 10 s, t] / 10 + eps) / (taker-sell prints in (t - 70 s, t - 10 s] / 60 + eps)         eps = 0.01 prints / s
  HANG(D)  = (all prints in (D - 70 s, D - 10 s] / 60 + eps) / (all prints in (D - 370 s, D - 70 s] / 300 + eps)
  ret10    = last print <= D over the last print <= D - 10 s, minus 1 (the price twin B-T1 / B-T2 uses |ret10|)
BT: the first taker-sell print t in (D, D + 60 s] with BURST(t) >= the B2 cut (counts by print INDEX <= that print: causal at event level); BT2 adds HANG(D) <= the B4 cut.
Engine cells (one P42_XE file): 1 = BT0 (t_ms = stored entry - lat), 2 = BT1, 3 = BT2, 4 = BT-D1 (the BT1 delays permuted inside the entry month, seed 1044), 5 = BTg1 (BT1 rows, gated `xe` without `xea`), 6 = BT-D2 (BT2).
"""
import csv
import hashlib
import json
import os
import sys
import time

import numpy as np

EPS = 0.01
LAT = 4                      # ms, the engine's headline entry delay (`lat`)
W_BT = 60_000                # the BT wait cap
XE_W = 1000                  # xe::XE_W_MS
PRE_MS, POST_MS = 370_000, 61_000
SEED = 1044
CELL_BT0, CELL_BT1, CELL_BT2, CELL_BTD1, CELL_BTG1, CELL_BTD2 = 1, 2, 3, 4, 5, 6


def tape_scores(t, b, D):
    """Scores at D from the prints of ONE coin (t sorted ms, b taker-buy flags). Uses prints with t <= D only. NaN when the 370-s span has no print at all."""
    e = int(np.searchsorted(t, D, "right"))
    tt, sell = t[:e], ~b[:e]
    i10 = int(np.searchsorted(tt, D - 10_000, "right"))
    i70 = int(np.searchsorted(tt, D - 70_000, "right"))
    i370 = int(np.searchsorted(tt, D - PRE_MS, "right"))
    s10, s60 = int(sell[i10:].sum()), int(sell[i70:i10].sum())
    a60, a300 = i10 - i70, i70 - i370
    burst = (s10 / 10.0 + EPS) / (s60 / 60.0 + EPS)
    hang = (a60 / 60.0 + EPS) / (a300 / 300.0 + EPS)
    return dict(burst=burst, hang=hang, n_sell10=s10, n_sell60=s60, n_all60=a60, n_all300=a300)


def ret10(t, p, D):
    """last print <= D over the last print <= D - 10 s, minus 1 (fraction); NaN without both."""
    e = int(np.searchsorted(t, D, "right"))
    i10 = int(np.searchsorted(t[:e], D - 10_000, "right"))
    if e == 0 or i10 == 0:
        return float("nan")
    return float(p[e - 1]) / float(p[i10 - 1]) - 1.0


def bt_first(ts, D, cut, w=W_BT):
    """ts = sorted taker-sell print times (ms) covering at least (D - 70 s, D + w]. The first sell print t in (D, D + w] with BURST(t) >= cut, counting the prints with index <= that print only. Returns t or None."""
    lo, hi = int(np.searchsorted(ts, D, "right")), int(np.searchsorted(ts, D + w, "right"))
    if hi <= lo:
        return None
    tj = ts[lo:hi]
    a10 = np.searchsorted(ts, tj - 10_000, "right")
    a70 = np.searchsorted(ts, tj - 70_000, "right")
    n10 = np.arange(lo, hi) + 1 - a10
    n60 = a10 - a70
    br = (n10 / 10.0 + EPS) / (n60 / 60.0 + EPS)
    k = np.flatnonzero(br >= cut)
    return int(tj[k[0]]) if len(k) else None


def fill_pair(t, p, b, arrival):
    """The two fills of a SHORT market entry arriving at `arrival` (ms), real prices (e8 ints), as src/breakout/tick/xe.rs:
    stale = the TK-951 `fill`: the last seller-aggressor print <= arrival within 1 s; when the last buyer-aggressor print within 1 s is NEWER, the lower of the two (the worse sell);
    next  = `fill_next` (TK-953): the first seller-aggressor print at or after the arrival within 1 s, else the stale entry-side print (last seller print within 1 s before).
    Returns (stale, next) or (None, None) when no seller print lies within the window."""
    e = int(np.searchsorted(t, arrival, "right"))        # prints with t <= arrival
    pe = ae = po = ao = None
    for k in range(e - 1, -1, -1):
        age = int(arrival - t[k])
        if age > XE_W:
            break
        if pe is None and not b[k]:
            pe, ae = int(p[k]), age
        if po is None and b[k]:
            po, ao = int(p[k]), age
        if pe is not None and po is not None:
            break
    stale = pe
    if pe is not None and po is not None and ao < ae:
        stale = min(pe, po)
    i = int(np.searchsorted(t, arrival, "left"))         # first print at or after the arrival (partition_point(off < t))
    nxt = None
    while i < len(t) and int(t[i]) - arrival <= XE_W:
        if not b[i]:
            nxt = int(p[i])
            break
        i += 1
    if nxt is None:
        nxt = pe
    if stale is None or nxt is None:
        return None, None
    return stale, nxt


def month_of(ms):
    import datetime as dt
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m")


def read_inputs(path):
    R = list(csv.DictReader(open(path)))
    for r in R:
        r["sig"], r["ent"] = int(r["sig"]), int(r["ent"])
    return R


def cmd_scores(src, out):
    import ev_tape as T
    R = read_inputs(src)
    S = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    os.makedirs(out, exist_ok=True)
    res, store, t0 = [], {}, time.time()
    for k, r in enumerate(R):
        D, sym = r["sig"], r["sym"]
        per = month_of(D)[:4]
        t, p, v, b, okd = S[per].span(sym, D - PRE_MS + 1, D + 1)               # (D - 370 s, D]: the score span, prints <= D only
        ok = int(len(okd) > 0 and all(okd.values()) and len(t) > 0)
        o = dict(id=r["id"], sym=sym, sig=D, tape_ok=ok, n_span=int(len(t)))
        if ok:
            o.update(tape_scores(t, b, D))
            o["ret10"] = ret10(t, p, D)
            t2, p2, v2, b2, okd2 = S[per].span(sym, D + 1, D + POST_MS + 1)      # (D, D + 61 s]: the BT forward span
            o["fwd_ok"] = int(len(okd2) > 0 and all(okd2.values()))
            m = t > D - 70_000
            store[r["id"]] = (np.concatenate([t[m], t2]), np.concatenate([p[m], p2]), np.concatenate([b[m], b2]))
        else:
            o.update(burst=float("nan"), hang=float("nan"), ret10=float("nan"), fwd_ok=0)
        res.append(o)
        if k % 100 == 0:
            print(k, len(R), round(time.time() - t0), flush=True)
    keys = ["id", "sym", "sig", "tape_ok", "fwd_ok", "n_span", "burst", "hang", "ret10", "n_sell10", "n_sell60", "n_all60", "n_all300"]
    with open(f"{out}/scores_tape.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows([{k: o.get(k, "") for k in keys} for o in res])
    ids = sorted(store)
    off = np.cumsum([0] + [len(store[i][0]) for i in ids])
    np.savez(f"{out}/prints.npz", ids=np.array(ids), off=off, t=np.concatenate([store[i][0] for i in ids]),
             p=np.concatenate([store[i][1] for i in ids]), b=np.concatenate([store[i][2] for i in ids]))
    print("done", len(res), "tape_ok", sum(o["tape_ok"] for o in res), round(time.time() - t0), "s")


def load_prints(path):
    z = np.load(path)
    ids, off = list(z["ids"]), z["off"]
    return {i: (z["t"][off[k]:off[k + 1]], z["p"][off[k]:off[k + 1]], z["b"][off[k]:off[k + 1]]) for k, i in enumerate(ids)}


def cmd_bt(src, out, cuts_path):
    R = read_inputs(src)
    cuts = json.load(open(cuts_path))
    c_burst, c_hang = cuts["B2"]["cut"], cuts["B4"]["cut"]
    P = load_prints(f"{out}/prints.npz")
    sc = {r["id"]: r for r in csv.DictReader(open(f"{out}/scores_tape.csv"))}
    rows = []
    for r in R:
        i, D = r["id"], r["sig"]
        o = dict(id=i, sym=r["sym"], sig=D, mo=r["mo"], bt0_t=r["ent"] - LAT, fire=0, t1="", delay="", hang_ok=0, stale="", nxt="", gap_bps="")
        if i in P:
            t, p, b = P[i]
            ts = t[~b]
            t1 = bt_first(ts, D, c_burst) if sc[i]["fwd_ok"] == "1" else None
            h = float(sc[i]["hang"])
            if t1 is not None:
                o.update(fire=1, t1=t1, delay=t1 - D, hang_ok=int(h <= c_hang))
                stale, nxt = fill_pair(t, p, b, t1 + LAT)
                if stale is not None:
                    o.update(stale=stale, nxt=nxt, gap_bps=(stale - nxt) / nxt * 1e4)
        rows.append(o)
    # BT-D: the BT1 (BT2) delays permuted inside the entry month (seed 1044), no burst condition
    rng = np.random.default_rng(SEED)
    for tag, sel in (("d1", lambda o: o["fire"] == 1), ("d2", lambda o: o["fire"] == 1 and o["hang_ok"] == 1)):
        for m in sorted({o["mo"] for o in rows}):
            ix = [k for k, o in enumerate(rows) if o["mo"] == m and sel(o)]
            dl = [rows[k]["delay"] for k in ix]
            pm = rng.permutation(len(ix))
            for a, k in enumerate(ix):
                rows[k][f"td_{tag}"] = rows[k]["sig"] + dl[int(pm[a])]
    keys = ["cell", "sym", "sig_ms", "t_ms"]
    with open(f"{out}/xe_bt.csv", "w", newline="") as f:
        f.write(",".join(keys) + "\n")
        for o in rows:
            f.write(f"{CELL_BT0},{o['sym']},{o['sig']},{o['bt0_t']}\n")
        for o in rows:
            if o["fire"]:
                f.write(f"{CELL_BT1},{o['sym']},{o['sig']},{o['t1']}\n")
                f.write(f"{CELL_BTG1},{o['sym']},{o['sig']},{o['t1']}\n")
                f.write(f"{CELL_BTD1},{o['sym']},{o['sig']},{o['td_d1']}\n")
                if o["hang_ok"]:
                    f.write(f"{CELL_BT2},{o['sym']},{o['sig']},{o['t1']}\n")
                    f.write(f"{CELL_BTD2},{o['sym']},{o['sig']},{o['td_d2']}\n")
    fk = ["id", "sym", "sig", "mo", "bt0_t", "fire", "t1", "delay", "hang_ok", "stale", "nxt", "gap_bps"]
    with open(f"{out}/bt_rows.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fk)
        w.writeheader()
        w.writerows([{k: o.get(k, "") for k in fk} for o in rows])
    n = len(rows)
    for y in ("2025", "2026"):
        x = [o for o in rows if o["mo"][:4] == y]
        print(f"{y}: setups {len(x)} · BT1 fires {sum(o['fire'] for o in x)} · BT2 fires {sum(o['fire'] and o['hang_ok'] for o in x)}")
    print(f"all: {n} · BT1 {sum(o['fire'] for o in rows)} · BT2 {sum(o['fire'] and o['hang_ok'] for o in rows)} · no tape before D {sum(1 for o in rows if o['id'] not in P)} · forward span not readable {sum(1 for i in P if sc[i]['fwd_ok'] != '1')}")
    print("sha256 xe_bt.csv", hashlib.sha256(open(f"{out}/xe_bt.csv", "rb").read()).hexdigest())


if __name__ == "__main__":
    sys.path[:0] = ["/data/tk985/code-s1b-a3"]
    m = sys.argv[1]
    if m == "scores":
        cmd_scores(sys.argv[2], sys.argv[3])
    elif m == "bt":
        cmd_bt(sys.argv[2], sys.argv[3], sys.argv[4])
