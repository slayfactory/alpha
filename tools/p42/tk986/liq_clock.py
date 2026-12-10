#!/usr/bin/env python3
"""TK-985 audit, liquidation part: clocks of the forceOrder prints (vendor CHD = CHFT, one file) against the vendor's own trades / aggTrades and OUR tick store.

  python3 liq_clock.py <dl dir> <out json> <store root 2025> <store root 2026> <case> [<case> ...]
  case = <day>:<h1,h2,..>:<SYM>      (hours = vendor files by receive hour; the first / last hour is the neighbour of the interest hour so that late prints find their trades)

Per case (all numbers are for the prints of the listed hours):
  matching  a print (side, filled_quantity z, average_price ap, trade_time T) is matched to a run of CONSECUTIVE same-taker-side trades within T +- 2 s whose quantities sum to z
            (|diff| <= 1e-9 * max(1, z)) and whose VWAP is within 1e-4 of ap; if several runs qualify, the one whose last trade time is nearest to T.
            taker side of a SELL print = is_buyer_maker true. Targets: vendor raw `trades`, vendor `aggTrades`, our store (aggTrades of data.binance.vision, format v2).
  offsets   T - t(last fill), E - T, receive - E (ms)
  gaps      same-symbol consecutive prints by event time: share < 1000 ms, share in [1000, 1100) ms
  markers   raw trades with order_type INSURANCE_FUND / NA (price 0, quantity 0): count per second vs prints per second
  ids       missing trade ids (raw) and aggTrade ids per file
"""
import datetime as dt
import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))
import vlib  # noqa: E402
from ev_tape import _decode_a, _decode_q, HEAD_LEN, DAY_MS  # noqa: E402

W = 2000


def read_store(path, daynum):
    """Our tick store day (format v2) -> t ms, price e8, qty (base), bm (1 = buyer is maker = taker SELL); None if missing / flagged."""
    import pyarrow as pa
    try:
        with open(path, "rb") as f:
            head = f.read(HEAD_LEN)
            if len(head) < HEAD_LEN or head[:4] != b"TK42":
                return None
            ver, _size, _ms, _mn, n = struct.unpack_from("<IQqII", head, 4)
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if ver != 2 or flags or qty_dec > 18:
                return None
            body, qbody = f.read(comp_a), f.read(comp_q)
        t, p, bm, ok = _decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, daynum * DAY_MS)
        q, ok2 = _decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
        if not (ok and ok2):
            return None
        return t, p, q.astype(np.float64) / (10.0 ** qty_dec), bm
    except (OSError, pa.ArrowInvalid):
        return None


def store_span(root25, root26, sym, t0, t1):
    """Concatenate store days covering [t0, t1) ms -> (t, p, q, bm) or None."""
    parts = []
    for d in range(t0 // DAY_MS, (t1 - 1) // DAY_MS + 1):
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=int(d))).isoformat()
        for root in (root25, root26):
            p = f"{root}/{sym}/{sym}-{date}.tk"
            if os.path.exists(p):
                x = read_store(p, d)
                if x is not None:
                    parts.append(x)
                    break
    if not parts:
        return None
    return tuple(np.concatenate([x[i] for x in parts]) for i in range(4))


def match(tT, tP, tQ, tBM, side_sell, T, z, ap, tick=0.0):
    """Return (index of the last trade of the run, run length, n candidates) or (-1, 0, 0). tT sorted ascending."""
    lo, hi = np.searchsorted(tT, T - W, "left"), np.searchsorted(tT, T + W, "right")
    want = 1 if side_sell else 0
    best, bl, nc = -1, 0, 0
    tol = 1e-9 * max(1.0, z)
    for j in range(lo, hi):
        if tBM[j] != want:
            continue
        s, v, k = 0.0, 0.0, j
        while k < hi and tBM[k] == want:
            s += tQ[k]
            v += tQ[k] * tP[k]
            if s > z + tol:
                break
            if abs(s - z) <= tol:
                if abs(v / s - ap) <= max(1e-4 * ap, 1.01 * tick):
                    nc += 1
                    if best < 0 or abs(tT[k] - T) < abs(tT[best] - T):
                        best, bl = k, k - j + 1
                break
            k += 1
    return best, bl, nc


def case(dl, day, hours, sym, root25, root26):
    hs = [(day, int(h)) for h in hours.split(",")]
    L = vlib.load(dl, hs, sym, "liquidations")
    R = vlib.load(dl, hs, sym, "trades")
    A = vlib.load(dl, hs, sym, "aggTrades")
    out = dict(case=f"{day}:{hours}:{sym}")
    if L is None:
        out["error"] = "no liquidation file"
        return out
    order = np.argsort(L["event_time"], kind="stable")
    for k in L:
        L[k] = L[k][order]
    n = len(L["event_time"])
    sell = L["side"] == "SELL"
    z, ap, T, E = L["filled_quantity"], L["average_price"], L["trade_time"], L["event_time"]
    rc = vlib.recv_ms(L)
    out.update(n_prints=n, n_sell=int(sell.sum()), recv_minus_event=vlib.pct(rc - E), event_minus_trade=vlib.pct(E - T),
               order_type=sorted(set(L["order_type"].tolist())), tif=sorted(set(L["time_in_force"].tolist())), status=sorted(set(L["order_status"].tolist())))
    g = np.diff(np.sort(E))
    out["gaps"] = dict(n=int(len(g)), lt1000=int((g < 1000).sum()), in1000_1100=int(((g >= 1000) & (g < 1100)).sum()), min=int(g.min()) if len(g) else None)
    out["distinct_event_seconds"] = int(len(np.unique(E // 1000)))
    out["prints_per_second_max"] = int(np.bincount((E // 1000 - (E // 1000).min()).astype(int)).max())

    pr = L["price"]
    eqp = np.abs(ap - pr) <= 1e-12 * np.maximum(1.0, np.abs(pr))
    out["ap_eq_limit_price"] = dict(n=int(eqp.sum()), share=round(float(eqp.mean()), 4))

    def tick_of(tP):
        u = np.unique(tP[: min(len(tP), 400000)])
        d = np.diff(u)
        return float(d[d > 0].min()) if (d > 0).any() else 0.0

    def run_target(name, tT, tP, tQ, tBM, tE=None, tR=None):
        off, offE, offR, ok, amb, nrun = [], [], [], 0, 0, []
        tick = tick_of(tP)
        hit = np.zeros(n, bool)
        for i in range(n):
            j, ln, nc = match(tT, tP, tQ, tBM, bool(sell[i]), int(T[i]), float(z[i]), float(ap[i]), tick)
            if j >= 0:
                hit[i] = True
                ok += 1
                amb += nc > 1
                off.append(int(T[i] - tT[j]))
                nrun.append(ln)
                if tE is not None:
                    offE.append(int(E[i] - tE[j]))
                if tR is not None:
                    offR.append(int(rc[i] - tR[j]))
        res = dict(tick=tick, matched=ok, share=round(ok / n, 4), matched_ap_eq_limit=int((hit & eqp).sum()), matched_ap_ne_limit=int((hit & ~eqp).sum()),
                   share_ap_ne_limit=round(float((hit & ~eqp).sum() / max(1, (~eqp).sum())), 4), share_ap_eq_limit=round(float((hit & eqp).sum() / max(1, eqp.sum())), 4), ambiguous=int(amb), T_minus_fill=vlib.pct(off), run_len_p50_p95_max=(vlib.pct(nrun, (50, 95, 100)) if nrun else {}))
        if offE:
            res["E_print_minus_E_trade"] = vlib.pct(offE)
        if offR:
            res["recv_print_minus_recv_trade"] = vlib.pct(offR)
        out[name] = res

    if R is not None:
        o = np.argsort(R["trade_id"], kind="stable")
        for k in R:
            R[k] = R[k][o]
        tbm = R["is_buyer_maker"].astype(np.int8)
        run_target("vs_raw_trades", R["trade_time"], R["price"], R["quantity"], tbm, R["event_time"], vlib.recv_ms(R))
        ids = R["trade_id"]
        out["raw_ids"] = dict(rows=int(len(ids)), span=int(ids[-1] - ids[0] + 1), missing=int(ids[-1] - ids[0] + 1 - len(np.unique(ids))), dups=int(len(ids) - len(np.unique(ids))),
                              tt_backsteps=int((np.diff(R["trade_time"]) < 0).sum()))
        ty = R["order_type"]
        sec = R["trade_time"] // 1000
        mk = {}
        for name in ("INSURANCE_FUND", "NA"):
            m = ty == name
            mk[name] = dict(rows=int(m.sum()), sell=int((m & R["is_buyer_maker"]).sum()), price_zero=int((m & (R["price"] == 0)).sum()), qty_zero=int((m & (R["quantity"] == 0)).sum()))
        out["markers"] = mk
        m = ty == "INSURANCE_FUND"
        if m.any():
            mt = np.sort(R["trade_time"][m])
            for wnd in (5, 50, 500):
                near = (np.searchsorted(mt, T + wnd, "right") - np.searchsorted(mt, T - wnd, "left")) > 0
                out["markers"][f"print_has_IF_marker_within_{wnd}ms"] = dict(all=round(float(near.mean()), 4), ap_eq_limit=round(float(near[eqp].mean()), 4) if eqp.any() else None,
                                                                             ap_ne_limit=round(float(near[~eqp].mean()), 4) if (~eqp).any() else None)
            ms_, cnt = np.unique(sec[m], return_counts=True)
            ps, pc = np.unique(E // 1000, return_counts=True)
            both = np.intersect1d(ms_, ps)
            out["markers"]["marker_seconds"] = int(len(ms_))
            out["markers"]["print_seconds"] = int(len(ps))
            out["markers"]["seconds_with_both"] = int(len(both))
            out["markers"]["marker_per_marker_second_p50_p95_max"] = vlib.pct(cnt, (50, 95, 100))
            out["markers"]["markers_total"] = int(cnt.sum())
            out["markers"]["prints_total"] = int(n)
    if A is not None:
        o = np.argsort(A["trade_id"], kind="stable")
        for k in A:
            A[k] = A[k][o]
        tbm = A["is_buyer_maker"].astype(np.int8)
        run_target("vs_vendor_aggTrades", A["trade_time"], A["price"], A["quantity"], tbm, A["event_time"], vlib.recv_ms(A))
        ids = A["trade_id"]
        cover = int((A["last_trade_id"] - A["first_trade_id"] + 1).sum())
        out["agg_ids"] = dict(rows=int(len(ids)), span=int(ids[-1] - ids[0] + 1), missing=int(ids[-1] - ids[0] + 1 - len(np.unique(ids))), raw_ids_covered=cover,
                              recv_minus_event=vlib.pct(vlib.recv_ms(A) - A["event_time"]), event_minus_trade=vlib.pct(A["event_time"] - A["trade_time"]))
    st = store_span(root25, root26, sym, int(T.min()) - W - 1000, int(T.max()) + W + 1000)
    if st is not None:
        tT, tP, tQ, tBM = st
        run_target("vs_our_store", tT, tP.astype(np.float64) / 1e8, tQ, tBM.astype(np.int8))
        out["store_rows_in_span"] = int(len(tT))
        # visibility at the print's own millisecond: aggregated rows (the store) hide order boundaries, so «a same-side row at ms T whose price band holds ap» is the weaker test
        P_ = tP.astype(np.float64) / 1e8
        tick = tick_of(P_)
        want = np.where(sell, 1, 0)
        v0, v5, vb = np.zeros(n, bool), np.zeros(n, bool), np.zeros(n, bool)
        for i in range(n):
            for wnd, arr in ((0, v0), (5, v5)):
                a, b = np.searchsorted(tT, T[i] - wnd, "left"), np.searchsorted(tT, T[i] + wnd, "right")
                mm = tBM[a:b] == want[i]
                if mm.any():
                    arr[i] = True
                    if wnd == 0:
                        pp = P_[a:b][mm]
                        vb[i] = pp.min() - 1.01 * tick <= ap[i] <= pp.max() + 1.01 * tick
        sh = lambda m: round(float(m.mean()), 4) if len(m) else None  # noqa: E731
        out["store_visibility"] = dict(same_side_row_at_ms_T=sh(v0), same_side_row_within_5ms=sh(v5), band_holds_ap_at_ms_T=sh(vb),
                                       ap_ne_limit=dict(row_at_T=sh(v0[~eqp]), band=sh(vb[~eqp]), n=int((~eqp).sum())), ap_eq_limit=dict(row_at_T=sh(v0[eqp]), band=sh(vb[eqp]), n=int(eqp.sum())))
        # bound on the unseen forced volume: tape taker-side notional in the (second, side) cells that carry a print vs the printed notional
        cs = np.concatenate([[0.0], np.cumsum(P_ * tQ * np.where(tBM == 1, 1.0, 0.0))])      # taker SELL notional
        cb = np.concatenate([[0.0], np.cumsum(P_ * tQ * np.where(tBM == 0, 1.0, 0.0))])      # taker BUY notional
        cells, printed = {}, {}
        for i in range(n):
            key = (int(T[i] // 1000), bool(sell[i]))
            printed[key] = printed.get(key, 0.0) + float(z[i] * ap[i])
        tape_tot = 0.0
        for (sec_, sd), pn in printed.items():
            a, b = np.searchsorted(tT, sec_ * 1000, "left"), np.searchsorted(tT, sec_ * 1000 + 1000, "left")
            tape_tot += (cs if sd else cb)[b] - (cs if sd else cb)[a]
        pn_tot = sum(printed.values())
        out["unseen_bound"] = dict(cells=len(printed), printed_notional=round(pn_tot), tape_side_notional_same_cells=round(tape_tot), ratio_tape_over_printed=round(tape_tot / pn_tot, 2) if pn_tot else None,
                                   note="upper bound of the unseen forced share in the cells = 1 - printed/tape; prints are the LAST order per second only")
        # does the vendor aggTrades stream equal our store (same ids -> same price / qty / time)?
        if A is not None:
            lo, hi = int(A["trade_time"].min()), int(A["trade_time"].max())
            i0, i1 = np.searchsorted(tT, lo, "left"), np.searchsorted(tT, hi, "right")
            sT, sP, sQ = tT[i0:i1], tP[i0:i1].astype(np.float64) / 1e8, tQ[i0:i1]
            ma = (A["trade_time"] >= lo) & (A["trade_time"] <= hi)
            out["store_vs_vendor_agg"] = dict(store_rows=int(i1 - i0), vendor_rows=int(ma.sum()), store_qty=round(float(sQ.sum()), 6), vendor_qty=round(float(A["quantity"][ma].sum()), 6))
    else:
        out["vs_our_store"] = "no store day"
    return out


def main():
    dl, outp, r25, r26 = sys.argv[1:5]
    res = []
    for c in sys.argv[5:]:
        day, hours, sym = c.split(":")
        r = case(dl, day, hours, sym, r25, r26)
        res.append(r)
        print(json.dumps(r, default=str), flush=True)
    json.dump(res, open(outp, "w"), default=str, indent=1)


if __name__ == "__main__":
    main()
