#!/usr/bin/env python3
"""TK-935: order-flow pressure measures per event (outcome-blind), from the TK-930 kept windows (init book at t − 60 s + every diff row
within ±3 % of L + every trade in ±60 s).

  python3 pressure.py <rundir> <out.csv> [jobs=3]

Accounting (row by row, trades and diff rows merged in time; a diff row carries the absolute size of a level):
  delta = new size − old size at the level.  Trades that printed at that price since the level's last update = «traded».
  delta < 0: fill = min(−delta, traded), cancel = the rest;  delta > 0: add; if the level traded within the last 1 s and the price
  is still there -> refill (iceberg / hidden size reappearing) = min(add, recent fills).
  blink («моргание») = an add >= 1 normal level followed at the same price within 3 s, with no fill in between, by a cancel >= 0,5 of it
  (one cycle; a level can blink many times). Ladder (layering) = >= 3 levels within 10 ticks on one side, each added >= 2 normal
  levels within the same 5 s (counted in the bucket of its first add).
  Snapshot rows (checkpoints) rebuild the book and are not counted as flow.
Zones (at the row's time): bids «near» = best bid … −20 bps, «L» = L ± 2 ticks, «under» = L − 3 ticks … L − 60 bps;
asks «near» = best ask … +20 bps, «above» = +20 … +50 bps.
Unit: $ ÷ the coin's normal $ per level near the best price (mean of norm1 over the first 20 tick distances of that side) = «nl».
Buckets: 10 s, [t − 60 s … t + 60 s) (b-6 … b5; b-1 = [t − 10 s, t)) + aA = [A − 10 s, A), pA = [A, A + 10 s) (A = the first trade at
<= L + 2 ticks). Per bucket: adds / cancels / fills / refills / blinks (count, nl) per zone, ladders, update rows per second (rate),
taker sells / buys nl, the biggest 1-s sell burst nl, absorbed share (taker sells in seconds whose best bid did not move down ÷ all
taker sells), best bid / ask queue nl (mean of 1-s samples) and imbalance (bid − ask) ÷ (bid + ask).
"""
import csv
import json
import os
import sys
from collections import defaultdict
from multiprocessing import Pool

import numpy as np

WIN = 60_000
EPS = 1e-9
RUN = None
BUCKETS = [(f"b{i}", i * 10_000, (i + 1) * 10_000) for i in range(-6, 6)]
ZONES = ["bnear", "bL", "bunder", "anear", "aabove"]
KINDS = ["add", "cancel", "fill", "refill", "blink_n", "blink"]


def nl_of(z, side):
    if "norm1" not in z:
        return None
    v = float(np.mean(z["norm1"][side, :20]))
    return v if v > 0 else None


def zone_of(bid, px, bb, ba, L, tick):
    if bid:
        if abs(px - L) <= 2 * tick + EPS:
            return "bL"
        if bb is not None and px <= bb and px >= bb * (1 - 0.002):
            return "bnear"
        if L * (1 - 0.006) - EPS <= px <= L - 3 * tick + EPS:
            return "bunder"
        return None
    if ba is None or px < ba:
        return "anear" if ba is not None and px >= ba * (1 - 1e-12) else None
    if px <= ba * 1.002:
        return "anear"
    if px <= ba * 1.005:
        return "aabove"
    return None


class Acc:
    """sums per bucket; a row at T falls in one 10-s bucket (index from t) and maybe in aA / pA."""

    def __init__(self, t, A):
        self.t, self.A = t, A
        self.names = [b[0] for b in BUCKETS]
        self.v = {n: defaultdict(float) for n in self.names + ["aA", "pA"]}

    def add(self, T, key, val, wins=None):
        i = (T - self.t + 60_000) // 10_000
        if 0 <= i < 12:
            self.v[self.names[i]][key] += val
        A = self.A
        if A is not None:
            if A - 10_000 <= T < A:
                self.v["aA"][key] += val
            elif A <= T < A + 10_000:
                self.v["pA"][key] += val


def pressure(meta, z):
    t, L, tick = meta["t"], float(meta["L"]), meta["tick"]
    nlb, nla = nl_of(z, 0), nl_of(z, 1)
    out = dict(sym=meta["sym"], t=t, t_in=meta["t_in"], ev=meta["ev"], src=meta["src"], out=meta["out"], pnl=meta["pnl"], day=meta["day"],
               nl_bid=nlb, nl_ask=nla)
    if not nlb or not nla:
        out["error"] = "no normal"
        return out
    trt, trp, trq, trbm = z["tr_t"], z["tr_px"], z["tr_qty"], z["tr_bm"].astype(bool)
    hit = np.where(trp <= L + 2 * tick + EPS)[0]
    A = int(trt[hit[0]]) if len(hit) else None
    out["A_s"] = None if A is None else (A - t) / 1000
    wins = [(n, t + a, t + b) for n, a, b in BUCKETS]
    if A is not None:
        wins += [("aA", A - 10_000, A), ("pA", A, A + 10_000)]
    acc = Acc(t, A)
    B = dict(zip(z["init_b_px"].tolist(), z["init_b_q"].tolist()))
    S = dict(zip(z["init_a_px"].tolist(), z["init_a_q"].tolist()))
    bb = max(B) if B else None
    ba = min(S) if S else None
    ut, us, uu, ub, up, uq = (z[k].tolist() for k in ("u_t", "u_snap", "u_u", "u_bid", "u_px", "u_qty"))
    n_u, n_t = len(ut), len(trt)
    trt_l, trp_l, trq_l, trbm_l = trt.tolist(), trp.tolist(), trq.tolist(), trbm.tolist()
    traded = defaultdict(float)  # (bid?, px) -> qty traded since the level's last update
    fills_t = defaultdict(list)  # (bid?, px) -> [(ms, qty filled)] recent
    pend = {}  # (bid?, px) -> (ms, add qty $) the last add not yet filled (for blinks)
    adds_t = []  # (ms, bid?, px, $) adds >= 2 nl (ladders)
    snap_u = None
    i = j = 0
    sec_bb = {}
    sec_ba = {}
    sec_q = {}
    next_sample = t - WIN
    while i < n_u or j < n_t:
        if j < n_t and (i >= n_u or trt_l[j] <= ut[i]):
            T, px, q, bm = trt_l[j], trp_l[j], trq_l[j], trbm_l[j]
            # bm = buyer is maker -> the seller is the taker, hits the bid
            traded[(bm, px)] += q
            usd = px * q
            if bm:
                acc.add(T, "taker_sell", usd / nlb, wins)
            else:
                acc.add(T, "taker_buy", usd / nla, wins)
            s = int((T - t) // 1000)
            sec_q.setdefault(s, [0.0, 0.0])[0 if bm else 1] += usd
            j += 1
            continue
        T, sn, u, bid, px, q = ut[i], us[i], uu[i], ub[i], up[i], uq[i]
        i += 1
        while next_sample <= T and next_sample <= t + WIN:
            s = int((next_sample - t) // 1000)
            sec_bb[s] = (bb, B.get(bb, 0.0) * bb if bb else 0.0)
            sec_ba[s] = (ba, S.get(ba, 0.0) * ba if ba else 0.0)
            next_sample += 1000
        side = B if bid else S
        if sn:
            if snap_u != u:
                B.clear()
                S.clear()
                side = B if bid else S
                snap_u = u
                traded.clear()
                pend.clear()
            if q > 0:
                side[px] = q
            bb = max(B) if B else None
            ba = min(S) if S else None
            continue
        snap_u = None
        old = side.get(px, 0.0)
        if q == 0.0:
            side.pop(px, None)
        else:
            side[px] = q
        if bid:
            if q > 0 and (bb is None or px > bb):
                bb = px
            elif q == 0.0 and px == bb:
                bb = max(B) if B else None
        else:
            if q > 0 and (ba is None or px < ba):
                ba = px
            elif q == 0.0 and px == ba:
                ba = min(S) if S else None
        acc.add(T, "rows", 1.0, wins)
        zn = zone_of(bid, px, bb, ba, L, tick)
        nl = nlb if bid else nla
        d = q - old
        key = (bool(bid), px)
        tq = traded.pop(key, 0.0)
        if d < 0:
            fill = min(-d, tq)
            canc = -d - fill
            if fill > 0:
                fills_t[key].append((T, fill))
                pend.pop(key, None)
            if zn:
                acc.add(T, f"fill_{zn}", fill * px / nl, wins)
                acc.add(T, f"cancel_{zn}", canc * px / nl, wins)
            if canc > 0 and key in pend:
                t0, a_usd = pend[key]
                if T - t0 <= 3_000 and canc * px >= 0.5 * a_usd:
                    if zn:
                        acc.add(T, f"blink_n_{zn}", 1.0, wins)
                        acc.add(T, f"blink_{zn}", a_usd / nl, wins)
                    pend.pop(key, None)
        elif d > 0:
            a_usd = d * px
            if zn:
                acc.add(T, f"add_{zn}", a_usd / nl, wins)
            rec = [x for x in fills_t.get(key, []) if T - x[0] <= 1_000]
            fills_t[key] = rec
            if rec:
                rf = min(d, sum(x[1] for x in rec))
                if zn:
                    acc.add(T, f"refill_{zn}", rf * px / nl, wins)
            if a_usd >= nl:
                pend[key] = (T, a_usd)
            if a_usd >= 2 * nl:
                adds_t.append((T, bool(bid), px, a_usd))
    while next_sample <= t + WIN:
        s = int((next_sample - t) // 1000)
        sec_bb[s] = (bb, B.get(bb, 0.0) * bb if bb else 0.0)
        sec_ba[s] = (ba, S.get(ba, 0.0) * ba if ba else 0.0)
        next_sample += 1000
    # ladders: >= 3 adds >= 2 nl on one side within 10 ticks and 5 s; pulled if >= 2 of their levels lose >= 50 % within 10 s w/o fills
    lad = defaultdict(float)
    adds_t.sort()
    used = set()
    for k0, (T0, bd, p0, _) in enumerate(adds_t):
        if k0 in used:
            continue
        grp = []
        for k in range(k0, len(adds_t)):
            if adds_t[k][0] - T0 > 5_000:
                break
            if adds_t[k][1] == bd and abs(adds_t[k][2] - p0) <= 10 * tick + EPS:
                grp.append(k)
        pxs = {adds_t[k][2] for k in grp}
        if len(pxs) >= 3:
            used |= set(grp)
            sd = "b" if bd else "a"
            for n, a, b in wins:
                if a <= T0 < b:
                    lad[(n, f"ladder_{sd}")] += 1
    for (n, kk), v in lad.items():
        acc.v[n][kk] += v
    # per bucket
    for n, a, b in wins:
        v = acc.v[n]
        for kk in list(v):
            out[f"{n}_{kk}"] = round(v[kk], 3)
        out[f"{n}_rate"] = round(v.get("rows", 0.0) / ((b - a) / 1000), 2)
        s0, s1 = int((a - t) // 1000), int((b - t) // 1000)
        secs = [s for s in range(s0, s1)]
        bq = [sec_bb[s][1] / nlb for s in secs if s in sec_bb]
        aq = [sec_ba[s][1] / nla for s in secs if s in sec_ba]
        out[f"{n}_bbq"] = round(float(np.mean(bq)), 3) if bq else None
        out[f"{n}_baq"] = round(float(np.mean(aq)), 3) if aq else None
        im = [(x * nlb - y * nla) / (x * nlb + y * nla) for x, y in zip(bq, aq) if x * nlb + y * nla > 0]
        out[f"{n}_imb"] = round(float(np.mean(im)), 3) if im else None
        sells = [sec_q.get(s, [0, 0])[0] for s in secs]
        out[f"{n}_burst"] = round(max(sells) / nlb, 3) if sells else 0.0
        absorbed = sum(sec_q.get(s, [0, 0])[0] for s in secs if s in sec_bb and (s + 1) in sec_bb and sec_bb[s][0] and sec_bb[s + 1][0]
                       and sec_bb[s + 1][0] >= sec_bb[s][0])
        tot = sum(sells)
        out[f"{n}_absorb"] = round(absorbed / tot, 3) if tot > 0 else None
    return out


def one_safe(meta):
    try:
        z = dict(np.load(f"{RUN}/w/{meta['sym']}-{meta['t']}.npz"))
        m = (z["tr_px"] > 0) & (z["tr_qty"] > 0)  # the provider's zero-price / zero-size trade rows (see micro.clean)
        for k in ("tr_t", "tr_px", "tr_qty", "tr_bm"):
            z[k] = z[k][m]
        return pressure(meta, z)
    except Exception as ex:  # noqa: BLE001 — counted, never silent
        return dict(sym=meta["sym"], t=meta["t"], out=meta["out"], error=f"{type(ex).__name__}: {ex}")


def main():
    global RUN
    RUN, out = sys.argv[1], sys.argv[2]
    jobs = int(sys.argv[3]) if len(sys.argv) > 3 else 3
    ms = [json.loads(x) for x in open(f"{RUN}/meta.jsonl")]
    ok = [m for m in ms if m["status"] == "ok" and os.path.exists(f"{RUN}/w/{m['sym']}-{m['t']}.npz")]
    if os.environ.get("ONLY"):
        ok = ok[: int(os.environ["ONLY"])]
    with Pool(jobs) as p:
        rows = p.map(one_safe, ok, chunksize=1)
    keys = []
    for r in rows:
        keys += [x for x in r if x not in keys]
    with open(out, "w", newline="") as fo:
        w = csv.DictWriter(fo, keys)
        w.writeheader()
        w.writerows(rows)
    print(f"{len(rows)} rows, errors {sum(1 for r in rows if 'error' in r)}")


if __name__ == "__main__":
    main()
