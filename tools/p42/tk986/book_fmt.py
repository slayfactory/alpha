#!/usr/bin/env python3
"""TK-986 book part: (fmt) schema + snapshot structure + id fields of vendor orderbook hour files; (delay) trade -> book delay per month.

  python3 book_fmt.py fmt   <dl dir> <out json> <day:HH:SYM> [...]
  python3 book_fmt.py delay <dl dir> <out json> <day:HH:SYM> [...]        (needs <dl>/<day>/<HH>/<SYM>_trades.parquet[.zst]; one hour per case)
srv venv /data/tk931/venv (pyarrow, zstandard). A measurement of the clock and the format only: no price outcome.
fmt: columns + types, event_type values, null counts, snapshot rows / messages / position in the hour / depth range in bps of the mid, TX of snapshot rows,
     U / pu / u relations of diff messages, first diff message after the snapshot, hour edges (file first / last E against the hour).
delay: book_audit.delay() (isolated trade -> first level decrease equal to the trade quantity at its price, TX - trade T) + the cadence of the same hour.
"""
import datetime as dt
import json
import os
import sys

import numpy as np
import pyarrow.compute as pc

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import book_audit as ba  # noqa: E402
import vlib  # noqa: E402


def hour_ms(day, hh):
    return int(dt.datetime.strptime(f"{day} {hh}", "%Y-%m-%d %H").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def fmt_case(dl, day, hh, sym):
    p = vlib.vpath(dl, day, int(hh), sym, "orderbook")
    t = vlib.read_table(p)
    out = dict(case=f"{day}:{hh}:{sym}", bytes=os.path.getsize(p), rows=t.num_rows)
    out["schema"] = [[f.name, str(f.type)] for f in t.schema]
    out["event_type_values"] = {str(k): int(v) for k, v in zip(*[x.to_pylist() for x in pc.value_counts(t["event_type"]).flatten()])}
    out["nulls"] = {n: int(t[n].null_count) for n in t.column_names}
    i64 = lambda c: pc.fill_null(t.column(c), -1).to_numpy(zero_copy_only=False).astype(np.int64)  # noqa: E731
    f64 = lambda c: pc.cast(t.column(c), "float64").to_numpy(zero_copy_only=False)  # noqa: E731
    E, TX, R = i64("event_time"), i64("transaction_time"), i64("received_time")
    U, u, pu = i64("first_update_id"), i64("final_update_id"), i64("prev_final_update_id")
    snap = pc.equal(t.column("event_type"), "snapshot").to_numpy(zero_copy_only=False)
    bid = pc.equal(t.column("side"), "bid").to_numpy(zero_copy_only=False)
    px, q = f64("price"), f64("quantity")
    h0 = hour_ms(day, hh)
    n = len(E)
    out["hour_start_ms"] = h0
    out["first_E_minus_hour_ms"], out["last_E_minus_hour_end_ms"] = int(E.min() - h0), int(E.max() - (h0 + 3_600_000))
    out["first_recv_minus_hour_ms"], out["last_recv_minus_hour_end_ms"] = int(R.min() // 1_000_000 - h0), int(R.max() // 1_000_000 - (h0 + 3_600_000))
    out["recv_ns_resolution_distinct_last3digits"] = int(len(np.unique(R[: min(n, 200000)] % 1000)))
    d = ~snap
    out["diff_rows"] = int(d.sum())
    out["diff_zero_qty_share"] = round(float((q[d] == 0).mean()), 4) if d.any() else None
    # diff messages: consistency of the id fields inside one message (rows with equal u)
    idx = np.nonzero(d)[0]
    if len(idx):
        uu, UU, pp, TT = u[idx], U[idx], pu[idx], TX[idx]
        first = np.concatenate([[True], uu[1:] != uu[:-1]])
        out["diff_messages"] = int(first.sum())
        same = ~first
        out["rows_in_message_with_other_U_pu_TX"] = int((same & ((UU != np.roll(UU, 1)) | (pp != np.roll(pp, 1)) | (TT != np.roll(TT, 1)))).sum())
        Uf, pf, uf, Tf = UU[first], pp[first], uu[first], TT[first]
        out["U_eq_pu_plus_1_share"] = round(float((Uf[1:] == pf[1:] + 1).mean()), 4)
        out["U_le_u_share"] = round(float((Uf <= uf).mean()), 4)
        out["msg_u_span_u_minus_U_p50_p99_max"] = [float(x) for x in np.percentile(uf - Uf, [50, 99, 100])]
        out["pu_eq_prev_u_share"] = round(float((pf[1:] == uf[:-1]).mean()), 6)
        out["TX_null_share_diff"] = round(float((Tf == -1).mean()), 6)
        out["TX_le_E_share_diff"] = round(float((TT[first] <= E[idx][first]).mean()), 6)
    s_idx = np.nonzero(snap)[0]
    out["snapshot_rows"] = int(len(s_idx))
    if len(s_idx):
        su, sE = u[s_idx], E[s_idx]
        out["snapshot_messages_distinct_u"] = int(len(np.unique(su)))
        out["snapshot_E_distinct"] = int(len(np.unique(sE)))
        out["snapshot_E_minus_hour_ms_first_last"] = [int(sE.min() - h0), int(sE.max() - h0)]
        out["snapshot_row_index_first_last_of_rows"] = [int(s_idx[0]), int(s_idx[-1]), n]
        out["snapshot_TX_null_share"] = round(float((TX[s_idx] == -1).mean()), 4)
        out["snapshot_U_pu_null_share"] = [round(float((U[s_idx] == -1).mean()), 4), round(float((pu[s_idx] == -1).mean()), 4)]
        b, a = s_idx[bid[s_idx]], s_idx[~bid[s_idx]]
        out["snapshot_bid_rows_ask_rows"] = [int(len(b)), int(len(a))]
        if len(b) and len(a):
            mid = (px[b].max() + px[a].min()) / 2
            out["snapshot_price_range_bps_of_mid_bid_lo_ask_hi"] = [round((px[b].min() / mid - 1) * 1e4, 1), round((px[a].max() / mid - 1) * 1e4, 1)]
            out["snapshot_spread_bps"] = round((px[a].min() - px[b].max()) / mid * 1e4, 3)
        j = int(np.searchsorted(idx, s_idx[-1], "right"))
        if j < len(idx):
            i = idx[j]
            out["first_diff_after_snapshot"] = dict(U=int(U[i]), pu=int(pu[i]), u=int(u[i]), snapshot_u=int(su.max()), pu_lt_snap_u_le_u=bool(pu[i] < su.max() <= u[i]), E_minus_snapshot_E_ms=int(E[i] - sE.max()))
    # levels in the file that were ever touched (a warm replay without the snapshot sees only these)
    key = bid.astype(np.int64) * (1 << 50) + np.round(px * 1e8).astype(np.int64)
    out["distinct_levels_in_diff_rows"] = int(len(np.unique(key[d])))
    return out


def main():
    mode, dl, outp = sys.argv[1:4]
    res = []
    for c in sys.argv[4:]:
        day, hh, sym = c.split(":")
        if mode == "fmt":
            r = fmt_case(dl, day, hh, sym)
        else:
            B = ba.load_book(dl, day, [hh], sym)
            cd = ba.cadence(B)
            R = vlib.load(dl, [(day, int(hh))], sym, "trades")
            r = dict(case=c, rows=cd["rows"], messages=cd["messages"], gap_E_ms=cd["msg_gap_E_ms"], msgs_per_s=cd["messages_per_second_p50_p95_max"], chain_breaks=cd["chain_breaks"])
            if R is None:
                r["delay"] = None
            else:
                o = np.argsort(R["trade_id"], kind="stable")
                for k in R:
                    R[k] = R[k][o]
                r["delay"] = ba.delay(B, R, 20000)
        res.append(r)
        print(json.dumps(r, default=str)[:600], flush=True)
        json.dump(res, open(outp, "w"), indent=1, default=str)


if __name__ == "__main__":
    main()
