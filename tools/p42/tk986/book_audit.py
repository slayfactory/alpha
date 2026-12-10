#!/usr/bin/env python3
"""TK-985 audit, L2 part: cadence, chain continuity, snapshots, book-update delay after a trade, book staleness at a sweep (vendor CHFT L2 hourly files, binance_futures orderbook).

  python3 book_audit.py <dl dir> <day> <hours csv> <SYM> <out json> [--stale N] [--iso N]
  hours = the hour files to read in order (the replay is warm from the first; statistics are for ALL listed hours unless the window is cut by --from/--to ms).

Message = all rows with the same final_update_id (u). Checks:
  cadence      distinct messages per hour; gap between consecutive messages by event_time E (ms) percentiles; share of gaps within 90-110 ms / 240-260 ms; E - transaction_time; receive - E
  chain        pu(message) == u(previous message) else a gap (rows of the chain break are counted); snapshot rows (event_type snapshot) per hour
  delay        isolated trade (raw vendor `trades`, exactly one trade at its price within +-150 ms) -> the first bid (taker SELL) / ask (taker BUY) level row at that price in [T, T + 1500 ms]
               whose quantity falls by exactly the trade quantity (level qty before = the last row of the same level in the file); delay = book transaction_time - trade T (ms), same with E
  stale        (replay with the l2.Book of tk932) for N sampled trades: share of sell trades for which the replayed book at T + d still holds a bid level ABOVE the traded price
               (buy: an ask below), d in {0, 25, 50, 100, 250, 500, 1000} ms; evaluation by event_time E of the book rows (the book state at E < T + d)
"""
import json
import os
import sys

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import vlib  # noqa: E402
import l2  # noqa: E402

DS = (0, 25, 50, 100, 250, 500, 1000)


def load_book(dl, day, hours, sym):
    ts = []
    for h in hours:
        p = vlib.vpath(dl, day, int(h), sym, "orderbook")
        if p is None:
            continue
        ts.append(vlib.read_table(p))
    t = pa.concat_tables(ts)
    f64 = lambda c: pc.cast(t.column(c), pa.float64()).to_numpy(zero_copy_only=False)  # noqa: E731
    i64 = lambda c: pc.fill_null(t.column(c), -1).to_numpy(zero_copy_only=False).astype(np.int64)  # noqa: E731
    return dict(E=i64("event_time"), TX=i64("transaction_time"), R=i64("received_time") // 1_000_000, snap=pc.equal(t.column("event_type"), "snapshot").to_numpy(zero_copy_only=False),
                U=i64("first_update_id"), u=i64("final_update_id"), pu=i64("prev_final_update_id"), bid=pc.equal(t.column("side"), "bid").to_numpy(zero_copy_only=False),
                px=f64("price"), qty=f64("quantity"), n=t.num_rows)


def cadence(B):
    out = dict(rows=B["n"], snapshot_rows=int(B["snap"].sum()))
    u = B["u"]
    ch = np.nonzero(np.concatenate([[True], u[1:] != u[:-1]]))[0]            # first row of each message
    mE, mTX, mR, mu, mpu = B["E"][ch], B["TX"][ch], B["R"][ch], u[ch], B["pu"][ch]
    msnap = B["snap"][ch]
    out["messages"] = int(len(ch))
    g = np.diff(mE)
    out["msg_gap_E_ms"] = vlib.pct(g, (1, 5, 25, 50, 75, 95, 99, 100))
    out["share_gap_90_110"] = round(float(((g >= 90) & (g <= 110)).mean()), 3)
    out["share_gap_240_260"] = round(float(((g >= 240) & (g <= 260)).mean()), 3)
    out["messages_per_second_p50_p95_max"] = vlib.pct(np.bincount(((mE - mE.min()) // 1000).astype(np.int64)), (50, 95, 100))
    out["E_minus_TX_ms"] = vlib.pct(mE - mTX)
    out["recv_minus_E_ms"] = vlib.pct(mR - mE)
    out["rows_per_message_p50_p95_max"] = vlib.pct(np.diff(np.concatenate([ch, [B["n"]]])), (50, 95, 100))
    nxt = ~msnap[1:]
    brk = nxt & (mpu[1:] != mu[:-1]) & (mpu[1:] > 0)
    out["chain_breaks"] = int(brk.sum())
    out["chain_break_examples_ms_from_start"] = [int(x) for x in (mE[1:][brk][:5] - mE[0])]
    out["u_monotone"] = bool(np.all(np.diff(mu[~msnap]) > 0))
    out["gap_E_gt_1s"] = int((g > 1000).sum())
    out["gap_E_gt_5s"] = int((g > 5000).sum())
    out["first_E"], out["last_E"] = int(mE.min()), int(mE.max())
    return out


def delay(B, R, n_iso):
    """isolated trades -> first matching level decrease."""
    key = (B["bid"].astype(np.int64)) * (1 << 50) + np.round(B["px"] * 1e8).astype(np.int64)      # (side, price) id; price e8 < 2^50
    o = np.lexsort((np.arange(B["n"]), key))
    ks, q = key[o], B["qty"][o]
    prev = np.concatenate([[np.nan], q[:-1]])
    first = np.concatenate([[True], ks[1:] != ks[:-1]])
    prev[first] = np.nan
    dec = (prev - q) > 0
    di = o[dec]                                                      # file row indices of decreases
    dkey, dq, dTX, dE, dR = key[di], (prev - q)[dec], B["TX"][di], B["E"][di], B["R"][di]
    oo = np.lexsort((dTX, dkey))
    dkey, dq, dTX, dE, dR = dkey[oo], dq[oo], dTX[oo], dE[oo], dR[oo]
    tt, tp, tq, tb, tr = R["trade_time"], np.round(R["price"] * 1e8).astype(np.int64), R["quantity"], R["is_buyer_maker"], vlib.recv_ms(R)
    ok = (R["order_type"] == "MARKET") & (tq > 0)
    # isolation: one trade at the price within +-150 ms
    idx = np.nonzero(ok)[0]
    o2 = np.lexsort((tt[idx], tp[idx]))
    sp, st = tp[idx][o2], tt[idx][o2]
    iso = np.zeros(len(idx), bool)
    _, pid = np.unique(sp, return_inverse=True)
    comp = pid.astype(np.int64) * (1 << 36) + (st - st.min())
    a = np.searchsorted(comp, comp - 150, "left")
    b = np.searchsorted(comp, comp + 150, "right")
    iso_sorted = (b - a) == 1
    iso[o2] = iso_sorted
    cand = idx[iso]
    rng = np.random.default_rng(985)
    if len(cand) > n_iso:
        cand = np.sort(rng.choice(cand, n_iso, replace=False))
    dtx, de, dr, matched = [], [], [], 0
    for i in cand:
        k = ((1 << 50) if tb[i] else 0) + int(tp[i])                 # taker SELL (is_buyer_maker) hits the BID level (side id 1)
        j0 = np.searchsorted(dkey, k, "left")
        j1 = np.searchsorted(dkey, k, "right")
        if j0 == j1:
            continue
        s = dTX[j0:j1]
        a_ = np.searchsorted(s, tt[i] - 5, "left")
        for j in range(j0 + a_, min(j1, j0 + a_ + 6)):
            if dTX[j] > tt[i] + 1500:
                break
            if abs(dq[j] - tq[i]) <= 1e-9 * max(1.0, tq[i]):
                matched += 1
                dtx.append(int(dTX[j] - tt[i]))
                de.append(int(dE[j] - tt[i]))
                dr.append(int(dR[j] - tr[i]))
                break
    return dict(isolated_trades=int(iso.sum()), sampled=int(len(cand)), matched=matched, book_TX_minus_trade_T_ms=vlib.pct(dtx), book_E_minus_trade_T_ms=vlib.pct(de),
                book_recv_minus_trade_recv_ms=vlib.pct(dr))


def stale(B, R, win, n_trades):
    """replay with l2.Book (rows in file order); sampled trades inside win = (t_lo, t_hi) ms."""
    d = dict(t=B["E"], snap=B["snap"], u=B["u"].astype(np.float64), pu=B["pu"].astype(np.float64), bid=B["bid"], px=B["px"], qty=B["qty"])
    book = l2.Book()
    tt, tp, tb = R["trade_time"], R["price"], R["is_buyer_maker"]
    m = (tt >= win[0]) & (tt < win[1]) & (R["order_type"] == "MARKET") & (R["quantity"] > 0)
    cand = np.nonzero(m)[0]
    rng = np.random.default_rng(986)
    if len(cand) > n_trades:
        cand = rng.choice(cand, n_trades, replace=False)
    ev = sorted((int(tt[i]) + dd + 1, int(i), dd) for i in cand for dd in DS)        # book rows with E <= T + d (until is exclusive, so +1)
    res = {dd: [0, 0] for dd in DS}
    for t_eval, i, dd in ev:
        book.run(d, until=t_eval)
        if not book.b or not book.a:
            continue
        if tb[i]:                                                       # taker sell at price p: a bid level above p should be gone
            stale_ = max(book.b) > tp[i] + 1e-12
        else:
            stale_ = min(book.a) < tp[i] - 1e-12
        res[dd][0] += int(stale_)
        res[dd][1] += 1
    return dict(sampled_trades=int(len(cand)), snapshots_applied=len(book.snaps), chain_gaps_in_replay=len(book.gaps),
                share_book_still_shows_traded_through_levels={str(dd): (round(a / b, 4) if b else None) for dd, (a, b) in res.items()}, n_eval={str(dd): b for dd, (a, b) in res.items()})


def main():
    dl, day, hours, sym, outp = sys.argv[1:6]
    a = sys.argv[6:]
    n_iso = int(a[a.index("--iso") + 1]) if "--iso" in a else 20000
    n_st = int(a[a.index("--stale") + 1]) if "--stale" in a else 1500
    win = (int(a[a.index("--from") + 1]), int(a[a.index("--to") + 1])) if "--from" in a else None
    hs = hours.split(",")
    B = load_book(dl, day, hs, sym)
    out = dict(case=f"{day}:{hours}:{sym}", cadence=cadence(B))
    R = vlib.load(dl, [(day, int(h)) for h in hs], sym, "trades")
    if R is not None:
        o = np.argsort(R["trade_id"], kind="stable")
        for k in R:
            R[k] = R[k][o]
        out["delay"] = delay(B, R, n_iso)
        if win is None:
            win = (int(B["E"].min()) + 600_000, int(B["E"].max()))
        out["stale_window_ms"] = win
        out["stale"] = stale(B, R, win, n_st)
    json.dump(out, open(outp, "w"), indent=1, default=str)
    print(json.dumps(out, default=str))


if __name__ == "__main__":
    main()
