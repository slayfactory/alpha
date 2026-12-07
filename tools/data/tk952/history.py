#!/usr/bin/env python3
"""TK-952 part 2: CryptoHFTData quality over the whole period (28.06.2025 → now), sampled coin-hours.

Per coin-hour: orderbook file status (ok / 404 / err), snapshot present, diff messages, chain breaks (pu != previous u; each = ≥ 1 lost
message), longest silence between messages; trades file status, rows, zero-price / zero-size rows (by order type), ids vs Binance Vision
`trades` of the same coin-day (missing / extra / duplicated / price / qty mismatch); liquidations file status.
usage: history.py <jobs.json> <raw dir> <out jsonl> [procs]   (job = {sym, day, hours: [...], why: {hour: reason}})
"""
import json
import os
import shutil
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "p42", "tk930"))
import book as bk  # noqa: E402
import chft  # noqa: E402
import overlap as ov  # noqa: E402

G = {}


def book_hour(s, d, h, raw):
    p = f"{raw}/{s}-{h:02d}-ob.pq"
    st, n = chft.fetch(s, d, h, "orderbook", p)
    r = {"ob": st, "ob_bytes": n}
    if st != "ok":
        return r
    try:
        dd = bk.load(chft.read(p, bk.COLS))
    finally:
        os.remove(p)
    B = bk.Book()
    M = B.run_hour(dd)
    m = len(M["u"])
    r.update(rows=int(len(dd["u"])), snap_rows=int(dd["snap"].sum()), snaps=int(M["nsnap"]), msgs=m, brk=int(M["brk"].sum()) if m else 0,
             stale_pre_snap=B.stale, zero_px_rows=int(((dd["px"] <= 0) & ~dd["snap"]).sum()))
    if m:
        E = M["E"]
        h0 = ov.day_ms(d) + h * 3600_000  # longest stretch of the file's hour without a diff message (clipped to the hour)
        r["silence_max_s"] = round(float(np.max(np.diff(np.r_[h0, np.clip(E, h0, h0 + 3600_000), h0 + 3600_000]))) / 1000, 1)
        r["unver_msgs"] = int((~M["ver"]).sum())
        r["crossed_msgs"] = int((M["ver"] & (M["bb"] >= M["ba"])).sum())
        r["recv_minus_E_ms"] = ov.pct(M["rt"] / 1e6 - E, (50, 99))
    return r


def one(job):
    s, d = job["sym"], job["day"]
    raw = os.path.join(G["raw"], f"{s}-{d}")
    os.makedirs(raw, exist_ok=True)
    out = []
    try:
        V = ov.vision_trades(s, d, raw)
        d0 = ov.day_ms(d)
        for h in job["hours"]:
            r = {"sym": s, "day": d, "h": h, "why": job["why"].get(str(h), job["why"].get(h, "")), "vision": V is not None}
            try:
                r.update(book_hour(s, d, h, raw))
                C, miss = ov.chft_trades(s, d, [h], raw)
                r["tr"] = miss[0][1] if miss else "ok"
                if C is not None:
                    O = dict(t_T=np.zeros(0, np.int64), t_f=np.zeros(0, np.int64), t_l=np.zeros(0, np.int64), t_a=np.zeros(0, np.int64),
                             t_p=np.zeros(0), t_q=np.zeros(0), t_rx=np.zeros(0, np.int64), t_E=np.zeros(0, np.int64))
                    t = ov.trades_cmp(C, O, {}, V, d0 + h * 3600_000, d0 + (h + 1) * 3600_000, [])
                    for k in ("ours_agg_rows", "ours_dup_ids", "ours_agg_id_gaps", "ours_backfill_ids", "ours_extra_ids", "ours_missing_spans",
                              "ours_missing_n_spans", "ours_blind_seconds", "ours_px_mismatch_ids", "ours_agg_checked", "ours_qty_mismatch_aggs",
                              "ours_T_eq_vision", "ours_T_checked", "ours_rx_minus_E_ms", "ours_E_minus_T_ms", "chft_recv_minus_ours_rx_ms",
                              "chft_recv_minus_ours_rx_n"):
                        t.pop(k, None)
                    t["chft_missing_spans"] = t.get("chft_missing_spans", [])[:20]
                    r["trades"] = t
                lp = f"{raw}/{s}-{h:02d}-liq.pq"
                r["liq"], _ = chft.fetch(s, d, h, "liquidations", lp)
                if os.path.exists(lp):
                    os.remove(lp)
            except Exception as e:  # noqa: BLE001
                r["error"] = repr(e)
            out.append(r)
    finally:
        shutil.rmtree(raw, ignore_errors=True)
    return out


def main(jobs_path, raw, outp, procs=6):
    jobs = json.load(open(jobs_path))
    G["raw"] = raw
    done = set()
    if os.path.exists(outp):
        for ln in open(outp):
            r = json.loads(ln)
            done.add((r["sym"], r["day"]))
    todo = [j for j in jobs if (j["sym"], j["day"]) not in done]
    print("todo", len(todo), "of", len(jobs), flush=True)
    with Pool(int(procs), maxtasksperchild=4) as pool, open(outp, "a") as fo:
        for rows in pool.imap_unordered(one, todo):
            for r in rows:
                fo.write(json.dumps(r) + "\n")
            fo.flush()


if __name__ == "__main__":
    main(*sys.argv[1:])
