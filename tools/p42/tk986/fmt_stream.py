#!/usr/bin/env python3
"""TK-986 format part (2.2): ordering of ONE symbol-hour of vendor raw trades + book messages + liquidation prints on the exchange-ms clock.

  python3 fmt_stream.py <dl dir> <compact liq dir> <out json> <day:HH:SYM> [...]      (srv venv /data/tk931/venv; one process per case, BTC hour ~ 2.8 M book rows)

Sources of one case (all vendor files of the RECEIVE hour):
  R  raw `trades`           trade_id, trade_time T (ms, engine), event_time E_t (ms, stream emit), price, quantity, is_buyer_maker, order_type
  B  `orderbook` messages   one per final_update_id u: event_time E_b, transaction_time TX (ms, last engine transaction of the batch)
  L  compact liquidation prints `<liq dir>/<day>_<HH>.parquet` (+ next hour): trade_time T (last fill), event_time E, side
Counts (no price outcome is read; only clocks, ids and ties):
  trades      rows sharing their ms with another row, ms with both taker sides, file order vs trade_id order, T decreasing along trade_id, id holes, E_t - T
  book        TX / E_b order along u, messages sharing a ms
  cross ties  share of trade ms that hold a book TX / E_b of the same ms (against the random-ms base rate); share of book messages whose TX / E_b ms holds a trade
  prints      same-side / opposite-side raw rows at ms T, book TX / E_b at ms T, trades inside (T, E], rows at ms E, E - T
  trade->book isolated MARKET trade (one trade at the price within +-150 ms) -> first level decrease of equal quantity at (side, price) with TX in [T - 100, T + 1500] ms,
              also the UNIQUE match (exactly one equal-quantity decrease in the window), placebo = equal-quantity decrease in [T - 400, T - 100) (cannot be caused by the trade):
              TX - T and E_b - T bins, share TX < T / TX == T, E_b - E_t, and the same-ms tie count; the lower edge is -100 ms (book_audit.delay used -5 ms).
"""
import json
import os
import sys

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import book_audit as ba  # noqa: E402
import vlib  # noqa: E402

BINS = [(-100000, -100), (-100, -5), (-5, 0), (0, 1), (1, 6), (6, 26), (26, 51), (51, 101), (101, 251), (251, 100000)]


def pct(a, qs=(0, 1, 5, 25, 50, 75, 95, 99, 100)):
    a = np.asarray(a, float)
    return {str(q): round(float(np.percentile(a, q)), 1) for q in qs} if len(a) else {}


def hist(d):
    """bins of d (ms): [lo, hi) -> share and count."""
    d = np.asarray(d)
    out = {}
    for lo, hi in BINS:
        n = int(((d >= lo) & (d < hi)).sum())
        out[f"[{lo},{hi})"] = [n, round(n / max(len(d), 1), 4)]
    return out


def trade_block(R):
    tid, tt, et, bm, ot = R["trade_id"], R["trade_time"], R["event_time"], R["is_buyer_maker"], R["order_type"]
    n = len(tid)
    o = np.argsort(tid, kind="stable")
    t_id = tt[o]
    out = dict(rows=int(n), order_types={str(k): int((ot == k).sum()) for k in np.unique(ot)})
    out["file_order_is_id_order"] = bool(np.all(np.diff(tid) > 0))
    out["id_holes_in_hour"] = int((np.diff(tid[o]) != 1).sum())
    out["T_decreases_along_trade_id"] = int((np.diff(t_id) < 0).sum())
    out["T_decrease_max_ms"] = int(-np.diff(t_id).min()) if n > 1 and (np.diff(t_id) < 0).any() else 0
    ut, cnt = np.unique(tt, return_counts=True)
    out["distinct_ms"] = int(len(ut))
    out["rows_sharing_ms_with_another_row"] = round(float((cnt[np.searchsorted(ut, tt)] > 1).mean()), 4)
    out["rows_per_ms_group_p50_p95_p99_max"] = [float(x) for x in np.percentile(cnt, [50, 95, 99, 100])]
    # both taker sides inside one ms
    key = tt * 2 + bm.astype(np.int64)
    uk = np.unique(key)
    ms_sides = np.bincount(np.searchsorted(ut, uk // 2), minlength=len(ut))
    out["ms_groups_with_both_sides_share"] = round(float((ms_sides == 2).mean()), 4)
    out["E_t_minus_T_ms"] = pct(et - tt)
    out["E_t_lt_T_rows"] = int((et < tt).sum())
    return out


def book_messages(B):
    d = ~B["snap"]
    idx = np.nonzero(d)[0]
    u = B["u"][idx]
    first = np.concatenate([[True], u[1:] != u[:-1]])
    i0 = idx[first]
    return B["E"][i0], B["TX"][i0], B["u"][i0]


def book_block(mE, mTX, mu, h_ms):
    out = dict(messages=int(len(mu)))
    out["E_decreases_along_u"] = int((np.diff(mE) < 0).sum())
    out["TX_decreases_along_u"] = int((np.diff(mTX) < 0).sum())
    out["TX_decrease_max_ms"] = int(-np.diff(mTX).min()) if (np.diff(mTX) < 0).any() else 0
    out["messages_sharing_TX_ms_with_another"] = round(float((np.unique(mTX, return_counts=True)[1] > 1).sum() * 2 / max(len(mTX), 1)), 4)
    out["messages_sharing_E_ms_with_another"] = round(float((np.unique(mE, return_counts=True)[1] > 1).sum() * 2 / max(len(mE), 1)), 4)
    out["distinct_TX_ms"] = int(len(np.unique(mTX)))
    out["distinct_E_ms"] = int(len(np.unique(mE)))
    out["E_minus_TX_ms"] = pct(mE - mTX)
    out["random_ms_holds_book_TX_base"] = round(out["distinct_TX_ms"] / h_ms, 4)
    out["random_ms_holds_book_E_base"] = round(out["distinct_E_ms"] / h_ms, 4)
    return out


def cross_ties(R, mE, mTX):
    tt = R["trade_time"]
    ut = np.unique(tt)
    uTX, uE = np.unique(mTX), np.unique(mE)
    out = {}
    out["trade_ms_groups"] = int(len(ut))
    out["trade_ms_holding_book_TX"] = round(float(np.isin(ut, uTX).mean()), 4)
    out["trade_ms_holding_book_E"] = round(float(np.isin(ut, uE).mean()), 4)
    out["trade_rows_in_ms_holding_book_TX"] = round(float(np.isin(tt, uTX).mean()), 4)
    out["trade_rows_in_ms_holding_book_E"] = round(float(np.isin(tt, uE).mean()), 4)
    out["book_msgs_TX_ms_holding_trade"] = round(float(np.isin(mTX, ut).mean()), 4)
    out["book_msgs_E_ms_holding_trade"] = round(float(np.isin(mE, ut).mean()), 4)
    return out


def print_block(R, mE, mTX, L, tmin, tmax):
    tt, bm = R["trade_time"], R["is_buyer_maker"]
    o = np.argsort(tt, kind="stable")
    tts, bms = tt[o], bm[o]
    uTX, uE = np.unique(mTX), np.unique(mE)
    T, E, sell = L["trade_time"], L["event_time"], L["side"] == "SELL"
    keep = (T >= tmin + 1000) & (T <= tmax - 3000)
    T, E, sell = T[keep], E[keep], sell[keep]
    n = len(T)
    out = dict(prints_in_window=int(n), prints_in_files=int(len(L["trade_time"])))
    if n == 0:
        return out
    out["E_minus_T_ms"] = pct(E - T)
    out["share_E_minus_T_lt_900"] = round(float(((E - T) < 900).mean()), 4)
    lo, hi = np.searchsorted(tts, T, "left"), np.searchsorted(tts, T, "right")
    same = np.array([int((bms[a:b] == s).sum()) for a, b, s in zip(lo, hi, sell)])
    opp = (hi - lo) - same
    out["rows_at_T_ms_all_p50_p95_max"] = [float(x) for x in np.percentile(hi - lo, [50, 95, 100])]
    out["print_has_same_side_row_at_T"] = round(float((same > 0).mean()), 4)
    out["print_T_ms_also_holds_opposite_side_row"] = round(float((opp > 0).mean()), 4)
    out["print_T_ms_holds_book_TX"] = round(float(np.isin(T, uTX).mean()), 4)
    out["print_T_ms_holds_book_E"] = round(float(np.isin(T, uE).mean()), 4)
    # ordering by E instead of T: raw trades that sit strictly between T and E (any side / same side)
    a, b = np.searchsorted(tts, T, "right"), np.searchsorted(tts, E, "right")
    out["trades_between_T_and_E_any_side_p5_p50_p95_max"] = [float(x) for x in np.percentile(b - a, [5, 50, 95, 100])]
    sm = np.array([int((bms[x:y] == s).sum()) for x, y, s in zip(a, b, sell)])
    out["trades_between_T_and_E_same_side_p5_p50_p95_max"] = [float(x) for x in np.percentile(sm, [5, 50, 95, 100])]
    lo2, hi2 = np.searchsorted(tts, E, "left"), np.searchsorted(tts, E, "right")
    out["print_E_ms_holds_any_raw_row"] = round(float((hi2 > lo2).mean()), 4)
    out["print_E_ms_holds_book_TX"] = round(float(np.isin(E, uTX).mean()), 4)
    out["print_E_ms_holds_book_E"] = round(float(np.isin(E, uE).mean()), 4)
    return out


def trade_book(B, R, n_iso, lo=-100, hi=1500, plo=-400, phi=-100):
    key = (B["bid"].astype(np.int64)) * (1 << 50) + np.round(B["px"] * 1e8).astype(np.int64)
    o = np.lexsort((np.arange(B["n"]), key))
    ks, q = key[o], B["qty"][o]
    prev = np.concatenate([[np.nan], q[:-1]])
    first = np.concatenate([[True], ks[1:] != ks[:-1]])
    prev[first] = np.nan
    dec = (prev - q) > 0
    di = o[dec]
    dkey, dq, dTX, dE = key[di], (prev - q)[dec], B["TX"][di], B["E"][di]
    oo = np.lexsort((dTX, dkey))
    dkey, dq, dTX, dE = dkey[oo], dq[oo], dTX[oo], dE[oo]
    tt, tp, tq, tb, te = R["trade_time"], np.round(R["price"] * 1e8).astype(np.int64), R["quantity"], R["is_buyer_maker"], R["event_time"]
    ok = (R["order_type"] == "MARKET") & (tq > 0)
    idx = np.nonzero(ok)[0]
    o2 = np.lexsort((tt[idx], tp[idx]))
    sp, st = tp[idx][o2], tt[idx][o2]
    iso = np.zeros(len(idx), bool)
    _, pid = np.unique(sp, return_inverse=True)
    comp = pid.astype(np.int64) * (1 << 36) + (st - st.min())
    iso[o2] = (np.searchsorted(comp, comp + 150, "right") - np.searchsorted(comp, comp - 150, "left")) == 1
    cand = idx[iso]
    rng = np.random.default_rng(986)
    if len(cand) > n_iso:
        cand = np.sort(rng.choice(cand, n_iso, replace=False))
    f_tx, f_e, f_ee, u_tx, u_e, u_ee, plc = [], [], [], [], [], [], 0
    for i in cand:
        k = ((1 << 50) if tb[i] else 0) + int(tp[i])
        j0, j1 = np.searchsorted(dkey, k, "left"), np.searchsorted(dkey, k, "right")
        if j0 == j1:
            continue
        s = dTX[j0:j1]
        a_ = j0 + np.searchsorted(s, tt[i] + plo, "left")
        b_ = j0 + np.searchsorted(s, tt[i] + hi, "right")
        eq = [j for j in range(a_, b_) if abs(dq[j] - tq[i]) <= 1e-9 * max(1.0, tq[i])]
        if not eq:
            continue
        pos = [j for j in eq if dTX[j] - tt[i] >= lo]
        if any(plo <= dTX[j] - tt[i] < phi for j in eq):
            plc += 1
        if pos:
            j = pos[0]
            f_tx.append(int(dTX[j] - tt[i])); f_e.append(int(dE[j] - tt[i])); f_ee.append(int(dE[j] - te[i]))
            if len(pos) == 1:
                u_tx.append(int(dTX[j] - tt[i])); u_e.append(int(dE[j] - tt[i])); u_ee.append(int(dE[j] - te[i]))
    n_c = int(len(cand))

    def block(tx, e, ee):
        tx, e, ee = np.asarray(tx), np.asarray(e), np.asarray(ee)
        m = max(len(tx), 1)
        return dict(matched=int(len(tx)), TX_minus_T=pct(tx), E_b_minus_T=pct(e), E_b_minus_E_t=pct(ee), TX_minus_T_hist=hist(tx),
                    share_TX_lt_T=round(float((tx < 0).sum() / m), 4), share_TX_eq_T=round(float((tx == 0).sum() / m), 4), share_TX_lt_T_minus_5=round(float((tx < -5).sum() / m), 4),
                    share_E_b_lt_T=round(float((e < 0).sum() / m), 4), share_E_b_eq_T=round(float((e == 0).sum() / m), 4), share_E_b_le_T=round(float((e <= 0).sum() / m), 4),
                    share_E_b_lt_E_t=round(float((ee < 0).sum() / m), 4), share_E_b_eq_E_t=round(float((ee == 0).sum() / m), 4))
    return dict(isolated_trades=int(iso.sum()), sampled=n_c, first_match=block(f_tx, f_e, f_ee), unique_match=block(u_tx, u_e, u_ee),
                placebo_trades=plc, placebo_share_of_sampled=round(plc / max(n_c, 1), 4))


def run_case(dl, liqdir, day, hh, sym, n_iso):
    import datetime as dt
    h0 = int(dt.datetime.strptime(f"{day} {hh}", "%Y-%m-%d %H").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    R = vlib.load(dl, [(day, int(hh))], sym, "trades")
    B = ba.load_book(dl, day, [hh], sym)
    out = dict(case=f"{day}:{hh}:{sym}", hour_start_ms=h0)
    mE, mTX, mu = book_messages(B)
    tmin, tmax = int(R["trade_time"].min()), int(R["trade_time"].max())
    out["trades"] = trade_block(R)
    out["book"] = book_block(mE, mTX, mu, 3_600_000)
    out["cross_ties"] = cross_ties(R, mE, mTX)
    L = None
    ps = []
    for h in (int(hh), int(hh) + 1):
        p = f"{liqdir}/{day}_{h:02d}.parquet"
        if os.path.exists(p):
            t = pq.read_table(p)
            t = t.filter(pc.equal(t["sym"], sym))
            ps.append(t)
    if ps:
        t = pa.concat_tables(ps)
        L = dict(trade_time=t["trade_time"].to_numpy().astype(np.int64), event_time=t["event_time"].to_numpy().astype(np.int64), side=np.array(t["side"].to_pylist(), dtype=object))
    out["prints"] = print_block(R, mE, mTX, L, tmin, tmax) if L is not None else None
    out["trade_to_book"] = trade_book(B, R, n_iso)
    return out


def main():
    dl, liqdir, outp = sys.argv[1:4]
    n_iso = int(os.environ.get("N_ISO", "20000"))
    res = []
    if os.path.exists(outp):
        res = json.load(open(outp))
    for c in sys.argv[4:]:
        day, hh, sym = c.split(":")
        r = run_case(dl, liqdir, day, hh, sym, n_iso)
        res = [x for x in res if x["case"] != r["case"]] + [r]
        json.dump(res, open(outp, "w"), indent=1, default=str)
        print(json.dumps(r, default=str)[:1500], flush=True)


if __name__ == "__main__":
    main()
