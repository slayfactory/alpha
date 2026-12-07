#!/usr/bin/env python3
"""TK-952 part 1: CryptoHFTData (CHFT) vs our Binance collector vs Binance Vision trades, one coin-day per job.

(a) book: CHFT L2 diff replay -> best bid / ask after every message (u); our bookTicker state at update id u = the last row with
    u_ours <= u (bookTicker pushes every change of the best price or size). Equal / differing share, differences in ticks, attribution.
(b) trades by trade id against Binance Vision `trades` (referee; when Vision is absent the referee is the contiguous id range of the union).
(c) timestamps: CHFT receive − event time, ours receive − event time, CHFT receive − our receive for the same trade id / update id.
(d) gaps: spans of missing trade ids per side (with Vision time), blind seconds; book: CHFT 404 hours, chain breaks; ours: missed updates.
Raw CHFT / Vision files are deleted after each coin-day.
usage: overlap.py <jobs.json> <ours dir root> <raw dir> <out jsonl> <ticks.json> <series-minutes.jsonl> [procs]
"""

import json
import os
import shutil
import subprocess
import sys
import zipfile
from multiprocessing import Pool

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.csv as pcsv

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "p42", "tk930"))
import book as bk  # noqa: E402
import chft  # noqa: E402

VISION = "https://data.binance.vision/data/futures/um/daily/trades/{s}/{s}-trades-{d}.zip"
G = {}


def pct(x, q=(1, 50, 99)):
    x = np.asarray(x, dtype=np.float64)
    return [round(float(v), 3) for v in np.percentile(x, q)] if len(x) else None


def day_ms(d):
    import datetime
    return int(datetime.datetime.fromisoformat(d).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)


# ---------- loaders ----------

def chft_trades(s, d, hours, raw):
    parts, miss = [], []
    for h in hours:
        p = f"{raw}/{s}-{d}-{h:02d}-trades.pq"
        st, _ = chft.fetch(s, d, h, "trades", p)
        if st != "ok":
            miss.append((h, st))
            continue
        t = chft.read(p)
        parts.append(t.select(["received_time", "event_time", "trade_id", "price", "quantity", "trade_time", "order_type"]))
        os.remove(p)
    if not parts:
        return None, miss
    t = pa.concat_tables(parts)
    return dict(
        rt=t.column("received_time").to_numpy().astype(np.int64), E=t.column("event_time").to_numpy().astype(np.int64),
        id=t.column("trade_id").to_numpy().astype(np.int64),
        p=pc.cast(t.column("price"), pa.float64()).to_numpy(zero_copy_only=False),
        q=pc.cast(t.column("quantity"), pa.float64()).to_numpy(zero_copy_only=False),
        T=t.column("trade_time").to_numpy().astype(np.int64), ot=_codes(t.column("order_type")),
    ), miss


TYPES = ["MARKET", "NA", "INSURANCE_FUND", "RPI", "ADL", "LIQUIDATION", "OTHER"]


def _codes(col):
    """order_type strings -> small-int numpy array (index into TYPES; unknown -> OTHER) without one Python object per row."""
    col = pc.fill_null(col, "OTHER")
    out = np.full(len(col), TYPES.index("OTHER"), np.int8)
    for i, k in enumerate(TYPES[:-1]):
        out[pc.equal(col, k).to_numpy(zero_copy_only=False)] = i
    return out


def vision_trades(s, d, raw):
    p = f"{raw}/{s}-{d}-vision.zip"
    r = subprocess.run(["curl", "-s", "-o", p, "-w", "%{http_code}", VISION.format(s=s, d=d)], capture_output=True, text=True, timeout=1800)
    if r.stdout.strip() != "200":
        if os.path.exists(p):
            os.remove(p)
        return None
    with zipfile.ZipFile(p) as z:
        name = z.namelist()[0]
        with z.open(name) as fh:
            hdr = fh.read(64).startswith(b"id")
        ro = pcsv.ReadOptions(column_names=None if hdr else ["id", "price", "qty", "quote_qty", "time", "is_buyer_maker"], block_size=1 << 24)
        co = pcsv.ConvertOptions(include_columns=["id", "price", "qty", "time"],
                                 column_types={"id": pa.int64(), "price": pa.float64(), "qty": pa.float64(), "time": pa.int64()})
        with z.open(name) as fh:  # streamed from the zip: the unzipped text is never held whole
            t = pcsv.read_csv(fh, read_options=ro, convert_options=co)
    os.remove(p)
    out = {k: t.column(c).to_numpy() for k, c in (("id", "id"), ("p", "price"), ("q", "qty"), ("T", "time"))}
    del t
    if len(out["id"]) > 1 and not (np.diff(out["id"]) >= 0).all():
        o = np.argsort(out["id"], kind="stable")
        out = {k: v[o] for k, v in out.items()}
    return out


# ---------- trades ----------

def spans(ids, vt):
    """contiguous runs of sorted missing ids -> list of (first id, n, t0, t1) with Vision / ref times vt (aligned to ids)."""
    if len(ids) == 0:
        return []
    cut = np.flatnonzero(np.diff(ids) != 1) + 1
    st = np.r_[0, cut]
    en = np.r_[cut, len(ids)]
    return [(int(ids[a]), int(b - a), int(vt[a]), int(vt[b - 1])) for a, b in zip(st, en)]


def trades_cmp(C, O, R, V, t0, t1, outage, wins=None):
    """C CHFT dict, O ours npz (t_*), R ours backfill (r_*), V Vision dict or None; window [t0, t1) by trade time."""
    res = {}
    wins = wins or [(t0, t1)]  # trade-time windows (the fetched CHFT hours); everything outside is not compared

    def inw(x):
        m = np.zeros(len(x), bool)
        for a_, b_ in wins:
            m |= (x >= a_) & (x < b_)
        return m

    cm = inw(C["T"])
    zero = (C["p"] <= 0) | (C["q"] <= 0)
    res["chft_rows"] = int(cm.sum())
    zt = {}
    for k in set(C["ot"][cm & zero].tolist()):
        zt[TYPES[k]] = int((cm & zero & (C["ot"] == k)).sum())
    res["chft_zero_rows"] = int((cm & zero).sum())
    res["chft_zero_by_type"] = zt
    res["chft_types"] = {TYPES[k]: int((cm & (C["ot"] == k)).sum()) for k in set(C["ot"][cm].tolist())}
    res["chft_dup_ids_all_rows"] = int((np.unique(C["id"][cm], return_counts=True)[1] > 1).sum())
    cid_all = C["id"][cm & ~zero]  # a zero-price / zero-size row is not a usable print: coverage = good rows only
    cid, ccount = np.unique(cid_all, return_counts=True)
    res["chft_dup_ids"] = int((ccount > 1).sum())
    # ours: aggTrade rows with T in window -> id coverage
    om = inw(O["t_T"])
    f, l = O["t_f"][om], O["t_l"][om]
    n = (l - f + 1).clip(min=0)
    oid_all = np.repeat(f, n) + (np.arange(n.sum()) - np.repeat(np.cumsum(n) - n, n))
    oid, ocount = np.unique(oid_all, return_counts=True)
    res["ours_agg_rows"] = int(om.sum())
    res["ours_dup_ids"] = int((ocount > 1).sum())
    a = O["t_a"][om]
    res["ours_agg_id_gaps"] = int((np.diff(np.sort(a)) > 1).sum()) if len(a) > 1 else 0
    if len(R.get("r_f", [])):
        rm = inw(R["r_T"])
        rn = (R["r_l"][rm] - R["r_f"][rm] + 1).clip(min=0)
        rid = np.repeat(R["r_f"][rm], rn) + (np.arange(rn.sum()) - np.repeat(np.cumsum(rn) - rn, rn))
    else:
        rid = np.zeros(0, np.int64)
    res["ours_backfill_ids"] = int(len(np.unique(rid)))
    if V is not None:
        vm = inw(V["T"])
        ref, rT, rp, rq = V["id"][vm], V["T"][vm], V["p"][vm], V["q"][vm]
        res["referee"] = "vision"
    else:
        u = np.union1d(cid, oid)
        if len(u) == 0:
            return res
        ref = np.arange(u.min(), u.max() + 1)
        rT = np.interp(ref, cid, C["T"][cm & ~zero][np.unique(cid_all, return_index=True)[1]]) if len(cid) else np.zeros(len(ref))
        m = inw(rT)  # sampled hours: ids between fetched hours (interpolated time outside the windows) are not compared
        ref, rT = ref[m], rT[m]
        rp = rq = None
        res["referee"] = "union id range"
    res["ref_ids"] = int(len(ref))
    inC = np.isin(ref, cid)
    inO = np.isin(ref, oid)
    inOB = inO | np.isin(ref, rid)
    # our outage windows (from the collector's own minute series) — split ours-missing into «outage» and «other»
    out_m = np.zeros(len(ref), bool)
    for a_, b_ in outage:
        out_m |= (rT >= a_) & (rT < b_)
    res["cells"] = {
        "both": int((inC & inO).sum()), "chft_only": int((inC & ~inO).sum()), "ours_only": int((~inC & inO).sum()),
        "neither": int((~inC & ~inO).sum()),
        "ours_missing_with_backfill": int((~inOB).sum()), "ours_missing_in_outage": int((~inO & out_m).sum()),
        "chft_missing_in_our_outage": int((~inC & out_m).sum()),
        # ids CHFT has only as a zero-price / zero-size row (the print is there, its price is not)
        "chft_zero_only": int((~inC & np.isin(ref, C["id"][cm & zero])).sum()),
    }
    res["chft_extra_ids"] = int((~np.isin(cid, ref)).sum())
    res["ours_extra_ids"] = int((~np.isin(oid, ref)).sum())
    res["chft_missing_spans"] = spans(ref[~inC], rT[~inC])[:200]
    res["ours_missing_spans"] = spans(ref[~inO], rT[~inO])[:200]
    res["chft_missing_n_spans"] = len(spans(ref[~inC], rT[~inC]))
    res["ours_missing_n_spans"] = len(spans(ref[~inO], rT[~inO]))
    sec = rT // 1000
    us = np.unique(sec)
    res["ref_seconds"] = int(len(us))
    res["chft_blind_seconds"] = int(len(np.setdiff1d(us, np.unique(sec[inC]))))
    res["ours_blind_seconds"] = int(len(np.setdiff1d(us, np.unique(sec[inO]))))
    # zero rows vs referee
    if V is not None and res["chft_zero_rows"]:
        zid = C["id"][cm & zero]
        k = np.searchsorted(ref, zid)
        ok = (k < len(ref)) & (ref[np.minimum(k, len(ref) - 1)] == zid)
        res["chft_zero_in_vision"] = int(ok.sum())
        res["chft_zero_vision_price_pos"] = int((rp[k[ok]] > 0).sum())
    if V is not None:
        # CHFT price / qty / time on matched ids (first copy, non-zero rows)
        good = cm & ~zero
        gid, gi = np.unique(C["id"][good], return_index=True)
        k = np.searchsorted(ref, gid)
        ok = (k < len(ref)) & (ref[np.minimum(k, len(ref) - 1)] == gid)
        gi, k = gi[ok], k[ok]
        res["chft_matched"] = int(len(k))
        res["chft_px_mismatch"] = int((C["p"][good][gi] != rp[k]).sum())
        res["chft_qty_mismatch"] = int((C["q"][good][gi] != rq[k]).sum())
        res["chft_T_eq_vision"] = int((C["T"][good][gi] == rT[k]).sum())
        res["chft_T_minus_vision_ms"] = pct(C["T"][good][gi] - rT[k], (0.1, 50, 99.9))
        # ours: agg price vs every Vision id in it; agg qty vs Σ Vision qty
        ap = np.repeat(O["t_p"][om], n)
        k2 = np.searchsorted(ref, oid_all)
        ok2 = (k2 < len(ref)) & (ref[np.minimum(k2, len(ref) - 1)] == oid_all)
        res["ours_px_mismatch_ids"] = int((ap[ok2] != rp[k2[ok2]]).sum())
        aggix = np.repeat(np.arange(int(om.sum())), n)
        qs = np.bincount(aggix[ok2], weights=rq[k2[ok2]], minlength=int(om.sum()))
        full = np.bincount(aggix, weights=ok2.astype(float), minlength=int(om.sum())) == n
        res["ours_agg_checked"] = int(full.sum())
        res["ours_qty_mismatch_aggs"] = int((np.abs(qs[full] - O["t_q"][om][full]) > 1e-9 * np.maximum(1, O["t_q"][om][full])).sum())
        # ours T: agg T vs Vision time of its first id
        k3 = np.searchsorted(ref, f)
        ok3 = (k3 < len(ref)) & (ref[np.minimum(k3, len(ref) - 1)] == f)
        res["ours_T_eq_vision"] = int((O["t_T"][om][ok3] == rT[k3[ok3]]).sum())
        res["ours_T_checked"] = int(ok3.sum())
    # timestamps
    res["chft_recv_minus_E_ms"] = pct(C["rt"][cm & ~zero] / 1e6 - C["E"][cm & ~zero], (1, 50, 99, 99.9))
    res["ours_rx_minus_E_ms"] = pct(O["t_rx"][om] / 1e6 - O["t_E"][om], (1, 50, 99, 99.9))
    res["chft_E_minus_T_ms"] = pct(C["E"][cm & ~zero] - C["T"][cm & ~zero], (1, 50, 99))
    res["ours_E_minus_T_ms"] = pct(O["t_E"][om] - O["t_T"][om], (1, 50, 99))
    gid, gi = np.unique(C["id"][cm & ~zero], return_index=True)
    k = np.searchsorted(gid, f)
    ok = (k < len(gid)) & (gid[np.minimum(k, len(gid) - 1)] == f)
    d = C["rt"][cm & ~zero][gi[k[ok]]] / 1e6 - O["t_rx"][om][ok] / 1e6
    res["chft_recv_minus_ours_rx_ms"] = pct(d, (1, 10, 50, 90, 99))
    res["chft_recv_minus_ours_rx_n"] = int(ok.sum())
    return res


# ---------- book ----------

def book_cmp(s, d, hours, raw, O, tick, outage):
    B = bk.Book()
    ou = O["b_u"]
    o = np.argsort(ou, kind="stable")
    ou, orx, oE = ou[o], O["b_rx"][o], O["b_E"][o]
    obb, obq, oba, oaq = O["b_bid"][o], O["b_bq"][o], O["b_ask"][o], O["b_aq"][o]
    res = {"hours": [], "missing_hours": []}
    prev_h = None
    tot = {k: 0 for k in ("msgs", "cmp", "eq_px", "eq_all", "diff", "diff_chft_unver", "diff_chft_crossed", "diff_ours_missed",
                          "diff_unknown", "in_our_outage", "no_ours", "brk", "unver_msgs", "best_changes", "ours_missed_changes",
                          "ours_dup_u", "stale_pre_snap")}
    tot["ours_dup_u"] = int((np.diff(ou) == 0).sum())
    dt_b, dt_a, lat_c, lat_o, lat_co, diff_ms = [], [], [], [], [], []
    for h in hours:
        p = f"{raw}/{s}-{d}-{h:02d}-ob.pq"
        st, _ = chft.fetch(s, d, h, "orderbook", p)
        if st != "ok":
            res["missing_hours"].append((h, st))
            B = bk.Book()
            prev_h = None
            continue
        if prev_h is not None and h != prev_h + 1:
            B = bk.Book()
        prev_h = h
        dd = bk.load(chft.read(p, bk.COLS))
        os.remove(p)
        st0 = B.stale
        M = B.run_hour(dd)
        del dd
        m = len(M["u"])
        tot["msgs"] += m
        tot["stale_pre_snap"] += B.stale - st0
        tot["brk"] += int(M["brk"].sum())
        tot["unver_msgs"] += int((~M["ver"]).sum())
        hrow = {"h": h, "msgs": m, "brk": int(M["brk"].sum()), "snaps": int(M["nsnap"]), "unver": int((~M["ver"]).sum())}
        if m == 0:
            res["hours"].append(hrow)
            continue
        # best change per message (vs previous message) and whether ours has a row with u in [U, u]
        chg = np.r_[True, (M["bb"][1:] != M["bb"][:-1]) | (M["ba"][1:] != M["ba"][:-1]) | (M["bq"][1:] != M["bq"][:-1]) | (M["aq"][1:] != M["aq"][:-1])]
        lo = np.searchsorted(ou, M["U"], "left")
        hi = np.searchsorted(ou, M["u"], "right")
        has = hi > lo
        j = hi - 1
        okj = j >= 0
        in_cov = okj & (len(ou) > 0) & (M["u"] <= (ou[-1] if len(ou) else -1))  # inside our id coverage
        # our outage minutes (collector series) by CHFT event time
        out_m = np.zeros(m, bool)
        for a_, b_ in outage:
            out_m |= (M["E"] >= a_) & (M["E"] < b_)
        missed = chg & M["ver"] & ~has & in_cov
        tot["best_changes"] += int((chg & M["ver"] & in_cov).sum())
        tot["ours_missed_changes"] += int(missed.sum())
        cmpm = in_cov & ~out_m
        tot["in_our_outage"] += int((in_cov & out_m).sum())
        tot["no_ours"] += int((~in_cov).sum())
        jj = np.where(okj, j, 0)
        eqp = (M["bb"] == obb[jj]) & (M["ba"] == oba[jj])
        eqa = eqp & (M["bq"] == obq[jj]) & (M["aq"] == oaq[jj])
        df = cmpm & ~eqa
        # attribution of a differing message: CHFT unverified > CHFT crossed > ours missed an update since our row j > unknown
        cm_ = np.cumsum(missed)
        last_ou = ou[jj]
        k_ = np.searchsorted(M["u"], last_ou, "right")  # first message after our row's id
        missed_since = cm_ - np.where(k_ > 0, cm_[np.maximum(k_ - 1, 0)], 0) > 0
        unv = df & ~M["ver"]
        crs = df & M["ver"] & (M["bb"] >= M["ba"])
        oms = df & M["ver"] & ~crs & missed_since
        unk = df & M["ver"] & ~crs & ~missed_since
        for kk, v in (("cmp", cmpm), ("eq_px", cmpm & eqp), ("eq_all", cmpm & eqa), ("diff", df), ("diff_chft_unver", unv),
                      ("diff_chft_crossed", crs), ("diff_ours_missed", oms), ("diff_unknown", unk)):
            tot[kk] += int(v.sum())
        hrow.update({"cmp": int(cmpm.sum()), "eq_all": int((cmpm & eqa).sum()), "diff": int(df.sum()), "unk": int(unk.sum()),
                     "missed": int(missed.sum())})
        res["hours"].append(hrow)
        if tick:
            w = df & (M["bb"] == M["bb"]) & (obb[jj] == obb[jj])
            dt_b.append(np.round((M["bb"][w] - obb[jj][w]) / tick))
            dt_a.append(np.round((M["ba"][w] - oba[jj][w]) / tick))
        # how long a difference lasts (ms of event time until the next message) for the unknown class
        nxt = np.r_[M["E"][1:], M["E"][-1]]
        diff_ms.append((nxt - M["E"])[unk])
        lat_c.append(M["rt"] / 1e6 - M["E"])
        same = (M["u"] == ou[jj]) & okj
        lat_co.append(M["rt"][same] / 1e6 - orx[jj][same] / 1e6)
    lat_o = orx / 1e6 - oE
    res["tot"] = tot
    cat = lambda x: np.concatenate(x) if x else np.zeros(0)  # noqa: E731
    db, da = cat(dt_b), cat(dt_a)
    nz = np.abs(db) + np.abs(da) > 0
    res["diff_px_msgs"] = int(nz.sum())
    res["diff_ticks_bid"] = pct(np.abs(db[nz]), (50, 90, 99, 100)) if nz.any() else None
    res["diff_ticks_ask"] = pct(np.abs(da[nz]), (50, 90, 99, 100)) if nz.any() else None
    res["diff_ticks_max_side"] = pct(np.maximum(np.abs(db[nz]), np.abs(da[nz])), (50, 90, 99, 100)) if nz.any() else None
    res["unknown_diff_ms"] = pct(cat(diff_ms), (50, 90, 99, 100)) if len(cat(diff_ms)) else None
    res["chft_depth_recv_minus_E_ms"] = pct(cat(lat_c), (1, 50, 99, 99.9))
    res["ours_bt_rx_minus_E_ms"] = pct(lat_o, (1, 50, 99, 99.9))
    res["chft_minus_ours_same_u_ms"] = pct(cat(lat_co), (1, 10, 50, 90, 99))
    res["same_u_n"] = int(len(cat(lat_co)))
    return res


def one(job):
    s, d, bh, th = job["sym"], job["day"], job["book_hours"], job["trade_hours"]
    raw = os.path.join(G["raw"], f"{s}-{d}")
    os.makedirs(raw, exist_ok=True)
    out = {"sym": s, "day": d}
    try:
        p = os.path.join(G["ours"], d, f"{s}.npz")
        O = dict(np.load(p)) if os.path.exists(p) else None
        out["ours_present"] = O is not None
        if O is None:
            return out
        import datetime
        pd_ = (datetime.date.fromisoformat(d) - datetime.timedelta(days=1)).isoformat()
        pp = os.path.join(G["ours"], pd_, f"{s}.npz")
        if os.path.exists(pp):  # the bookTicker state in force at midnight sits in the previous day's file
            P = np.load(pp)
            for k in [k for k in O if k.startswith("b_")]:
                O[k] = np.concatenate([P[k], O[k]])
        outage = G["outage"]
        d0 = day_ms(d)
        C, miss = chft_trades(s, d, th, raw)
        out["chft_trade_missing_hours"] = miss
        V = vision_trades(s, d, raw)
        out["vision"] = V is not None
        if C is not None:
            hs = [h for h in th if h not in {m[0] for m in miss}]
            t0, t1 = d0 + min(hs) * 3600_000, d0 + (max(hs) + 1) * 3600_000
            out["trades"] = trades_cmp(C, O, O, V, t0, t1, outage, [(d0 + h * 3600_000, d0 + (h + 1) * 3600_000) for h in hs])
        del C, V
        out["book"] = book_cmp(s, d, bh, raw, O, G["ticks"].get(s), outage)
    except Exception as e:  # noqa: BLE001
        out["error"] = repr(e)
    finally:
        shutil.rmtree(raw, ignore_errors=True)
    return out


def outage_windows(series_path, t0, t1):
    """our collector's own outage minutes -> [(ms0, ms1)] merged: minutes with lost / paused data in series-minutes.jsonl AND minutes
    with no series row at all (the process was not running) up to the last minute the series has. Late-detected losses (`late`,
    `*_late`) are not excluded: the 06.12 runs did not exclude them; such mismatches are attributed to our side by the comparison."""
    bad, seen = set(), set()
    for ln in open(series_path):
        try:
            r = json.loads(ln)
        except ValueError:
            continue
        if "t" not in r or not (t0 <= r["t"] * 1000 < t1):
            continue
        if "lost_ms" in r:
            seen.add(r["t"])
        if any(r.get(k, 0) for k in ("lost_ms", "gaps", "pause_ms", "lost_ids")):
            bad.add(r["t"])
    if seen:
        lo = t0 // 1000 - (t0 // 1000) % 60
        bad |= {m for m in range(lo, max(seen), 60) if m not in seen}
    w = []
    for m in sorted(bad):
        a = m * 1000
        if w and w[-1][1] >= a:
            w[-1][1] = a + 60_000
        else:
            w.append([a, a + 60_000])
    return [tuple(x) for x in w]


def main(jobs_path, ours, raw, outp, ticks, series, procs=6):
    jobs = json.load(open(jobs_path))
    G.update(ours=ours, raw=raw, ticks=json.load(open(ticks)))
    days = sorted({j["day"] for j in jobs})
    G["outage"] = outage_windows(series, day_ms(days[0]), day_ms(days[-1]) + 86400_000)
    done = set()
    if os.path.exists(outp):
        for ln in open(outp):
            r = json.loads(ln)
            done.add((r["sym"], r["day"]))
    todo = [j for j in jobs if (j["sym"], j["day"]) not in done]
    heavy = [j for j in todo if len(j["book_hours"]) < 12]  # BTC / ETH / ZEC (sampled hours): one at a time (memory)
    light = [j for j in todo if len(j["book_hours"]) >= 12]
    with open(outp, "a") as fo:
        for part, n in ((heavy, 1), (light, int(procs))):
            with Pool(n, maxtasksperchild=1) as pool:
                for r in pool.imap_unordered(one, part):
                    fo.write(json.dumps(r) + "\n")
                    fo.flush()
                    print(r["sym"], r["day"], r.get("error", "ok"), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
