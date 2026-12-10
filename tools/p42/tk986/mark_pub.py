#!/usr/bin/env python3
"""TK-986 mark / index / open-interest part, second probe: vendor 1 Hz mark / index vs the PUBLIC 1-m klines and vs our tape, the OI bar stamp vs the public `metrics`; resolution only, no outcome.

  python3 -I mark_pub.py <pub dir> <store root 2025> <store root 2026> <out json> <dlpath|day|hh1,hh2|SYM> [...]      (srv; <= 1 core)

Public files (data.binance.vision, fetched by mark_pub_fetch.sh): <pub>/<kind>/<SYM>-<day>.zip, kind = markPriceKlines | indexPriceKlines | premiumIndexKlines (1 m) | metrics (daily, 5 m).
Per case (vendor hours of one day):
  schema: column names of the vendor mark_price / open_interest tables; funding_rate distribution.
  minutes: for every minute with >= 58 vendor 1 Hz rows and a public kline: (kline high - 1 Hz max) and (1 Hz min - kline low) in bps (p50 / p95 / p99 / max, share > 0.5 bps), |kline close - last 1 Hz value|;
           same for the index.
  range ratio: for minutes with our-tape range >= 10 bps and >= 30 bps: (1 Hz mark range / tape range), (mark kline range / tape range), index likewise (p5 / p25 / p50 / p75 / p95; share < 0.5).
  xcorr: corr of 1-s log returns tape[t] vs mark[t + L] (L = -10 .. +30 s); L > 0 = the mark is later; peak lag.
  signed premium: (mark - index) / index in bps, p1 / p5 / p50 / p95 / p99, share of seconds with mark < index.
  oi: vendor bar stamp ts vs the public create_time: share of vendor bars whose sum_open_interest_value equals the public value at create_time == ts (stamp = snapshot time) or at ts + 300 s (stamp = bar start);
      public series: first 5-min row <= 95 % of the first row of the window; the public ratio columns.
"""
import csv
import datetime as dt
import io
import json
import os
import sys
import zipfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import vlib  # noqa: E402
from liq_clock import store_span  # noqa: E402


def read_zip_csv(path):
    if not os.path.exists(path):
        return None
    with zipfile.ZipFile(path) as z:
        name = z.namelist()[0]
        txt = z.read(name).decode("utf-8", "replace")
    return list(csv.reader(io.StringIO(txt)))


def klines(path):
    rows = read_zip_csv(path)
    if rows is None:
        return None
    out = {}
    for r in rows:
        try:
            t = int(r[0])
        except ValueError:
            continue
        out[t // 60000] = (float(r[1]), float(r[2]), float(r[3]), float(r[4]))
    return out


def minute_stats(t, p, m0, nmin):
    """per minute m0 .. m0 + nmin - 1: open, high, low, close, n  (NaN / 0 where empty); t sorted ascending (ms), p float."""
    mi = t // 60000 - m0
    ok = (mi >= 0) & (mi < nmin)
    t = t[ok]; p = p[ok]; mi = mi[ok]
    op = np.full(nmin, np.nan); hi = op.copy(); lo = op.copy(); cl = op.copy(); cnt = np.zeros(nmin, dtype=np.int64)
    if len(t) == 0:
        return op, hi, lo, cl, cnt
    u, first = np.unique(mi, return_index=True)
    last = np.r_[first[1:] - 1, len(p) - 1]
    op[u] = p[first]; hi[u] = np.maximum.reduceat(p, first); lo[u] = np.minimum.reduceat(p, first); cl[u] = p[last]
    cnt[u] = last - first + 1
    return op, hi, lo, cl, cnt


def pct(a, qs):
    a = np.asarray(a, float)
    a = a[np.isfinite(a)]
    if len(a) == 0:
        return {}
    return {int(q) if float(q).is_integer() else q: round(float(np.percentile(a, q)), 3) for q in qs}


def grid_last(t, p, s0, n):
    ends = s0 + (np.arange(n, dtype=np.int64) + 1) * 1000
    idx = np.searchsorted(t, ends, "left") - 1
    ok = idx >= 0
    return np.where(ok, p[np.maximum(idx, 0)], np.nan), np.where(ok, ends - t[np.maximum(idx, 0)], 10**12)


def xcorr(a, b, lags):
    ra = np.diff(np.log(a)); rb = np.diff(np.log(b))
    m = np.isfinite(ra) & np.isfinite(rb)
    res = {}
    for L in lags:
        if L >= 0:
            x, y, mm = ra[:len(ra) - L], rb[L:], m[:len(ra) - L] & m[L:]
        else:
            x, y, mm = ra[-L:], rb[:len(rb) + L], m[-L:] & m[:len(rb) + L]
        x, y = x[mm], y[mm]
        res[L] = float(np.corrcoef(x, y)[0, 1]) if len(x) > 100 and x.std() > 0 and y.std() > 0 else None
    return res


def peak(res):
    items = [(k, v) for k, v in res.items() if v is not None]
    if not items:
        return None
    k, v = max(items, key=lambda z: z[1])
    return dict(peak_lag_s=k, peak=round(v, 4), at0=round(res.get(0), 4) if res.get(0) is not None else None)


def ratio_block(rng_tape, rng_x, sel):
    r = rng_x[sel] / rng_tape[sel]
    return dict(n=int(sel.sum()), ratio=pct(r, (5, 25, 50, 75, 95)), share_below_half=round(float((r < 0.5).mean()), 4) if len(r) else None)


def case(pub, r25, r26, spec):
    dlp, day, hhs, sym = spec.split("|")
    hours = [(day, int(h)) for h in hhs.split(",")]
    d0 = int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    t0 = d0 + hours[0][1] * 3_600_000
    t1 = d0 + (hours[-1][1] + 1) * 3_600_000
    nmin = (t1 - t0) // 60000
    m0 = t0 // 60000
    res = dict(case=spec)
    m = vlib.load(dlp, hours, sym, "mark_price")
    res["schema_mark_price"] = sorted(m.keys()) if m else None
    tape = store_span(r25, r26, sym, t0 - 61_000, t1 + 1000)
    if m is None or tape is None:
        res["note"] = "no vendor mark or no tape"
        return res
    E = m["event_time"]; o = np.argsort(E, kind="stable"); E = E[o]; mk = m["mark_price"][o]; ix = m["index_price"][o]
    fr = m["funding_rate"][o]
    res["funding_rate"] = dict(distinct=int(len(np.unique(fr[np.isfinite(fr)]))), p0_50_100=pct(fr, (0, 50, 100)))
    tT = tape[0]; tP = tape[1].astype(np.float64) / 1e8
    # --- minutes
    mo, mh, ml, mc, mn = minute_stats(E, mk, m0, nmin)
    io_, ih, il, ic, inn = minute_stats(E, ix, m0, nmin)
    to, th, tl, tc, tn = minute_stats(tT, tP, m0, nmin)
    full = mn >= 58
    res["minutes"] = dict(total=int(nmin), vendor_full=int(full.sum()), vendor_rows_per_minute_p5_50_95=pct(mn, (5, 50, 95)), tape_minutes_with_trades=int((tn > 0).sum()))
    for nm, kind, (vo, vh, vl, vc) in (("mark", "markPriceKlines", (mo, mh, ml, mc)), ("index", "indexPriceKlines", (io_, ih, il, ic))):
        k = klines(f"{pub}/{kind}/{sym}-{day}.zip")
        if k is None:
            res[nm + "_kline"] = "file missing"
            continue
        kk = np.full((nmin, 4), np.nan)
        for j in range(nmin):
            v = k.get(m0 + j)
            if v:
                kk[j] = v
        part = (~full) & np.isfinite(kk[:, 1])          # minutes the vendor stream did not cover fully: does the public kline have them, and what does it hold
        gm = dict(minutes_not_full=int((~full).sum()), kline_present=int(part.sum()), zero_row_minutes=int((mn == 0).sum()), kline_present_in_zero_row=int((part & (mn == 0)).sum()))
        p1 = part & (mn >= 1)
        if p1.any():
            gm["partial_minutes"] = int(p1.sum())
            gm["partial_high_minus_1hz_max_bps"] = pct((kk[p1, 1] - vh[p1]) / vh[p1] * 1e4, (50, 95, 100))
            gm["partial_share_high_exceeds_0p5bps"] = round(float(((kk[p1, 1] - vh[p1]) / vh[p1] * 1e4 > 0.5).mean()), 4)
            gm["partial_share_low_exceeds_0p5bps"] = round(float(((vl[p1] - kk[p1, 2]) / vl[p1] * 1e4 > 0.5).mean()), 4)
        z = part & (mn == 0)
        if z.any():
            gm["zero_row_kline_range_bps"] = pct((kk[z, 1] - kk[z, 2]) / kk[z, 2] * 1e4, (50, 95, 100))
            gm["zero_row_tape_range_bps"] = pct(((th - tl) / tl * 1e4)[z], (50, 95, 100))
        res[nm + "_kline_gap_minutes"] = gm
        sel = full & np.isfinite(kk[:, 1])
        dh = (kk[sel, 1] - vh[sel]) / vh[sel] * 1e4
        dl = (vl[sel] - kk[sel, 2]) / vl[sel] * 1e4
        dc = (kk[sel, 3] - vc[sel]) / vc[sel] * 1e4
        do = (kk[sel, 0] - vo[sel]) / vo[sel] * 1e4
        res[nm + "_kline"] = dict(minutes=int(sel.sum()), high_minus_1hz_max_bps=pct(dh, (1, 50, 95, 99, 100)), share_high_exceeds_0p5bps=round(float((dh > 0.5).mean()), 4),
                                  share_high_below_minus_0p5=round(float((dh < -0.5).mean()), 4),
                                  p1hz_min_minus_low_bps=pct(dl, (1, 50, 95, 99, 100)), share_low_exceeds_0p5bps=round(float((dl > 0.5).mean()), 4),
                                  close_diff_bps_abs=pct(np.abs(dc), (50, 95, 99, 100)), open_diff_bps_abs=pct(np.abs(do), (50, 95, 99, 100)),
                                  kline_open_equals_prev_close_share=round(float((np.abs(kk[1:, 0] - kk[:-1, 3]) < 1e-12).mean()), 4) if np.isfinite(kk).all() else None)
        res[nm + "_kline_range"] = kk
    # --- range ratios against the tape
    rt = (th - tl) / tl * 1e4
    out = {}
    for lab, thr in (("tape_range_ge10", 10.0), ("tape_range_ge30", 30.0)):
        sel = np.isfinite(rt) & (rt >= thr) & full & (tn >= 1)
        blk = {}
        blk["mark_1hz"] = ratio_block(rt, (mh - ml) / ml * 1e4, sel)
        blk["index_1hz"] = ratio_block(rt, (ih - il) / il * 1e4, sel)
        for nm in ("mark", "index"):
            kk = res.get(nm + "_kline_range")
            if isinstance(kk, np.ndarray):
                blk[nm + "_kline"] = ratio_block(rt, (kk[:, 1] - kk[:, 2]) / kk[:, 2] * 1e4, sel & np.isfinite(kk[:, 1]))
        out[lab] = blk
    res["range_ratio"] = out
    res.pop("mark_kline_range", None); res.pop("index_kline_range", None)
    # --- xcorr at 1 s
    n = int((t1 - t0) // 1000)
    s0 = t0
    gm, am = grid_last(E, mk, s0, n); gi, ai = grid_last(E, ix, s0, n); gt, at = grid_last(tT, tP, s0, n)
    bad = (am > 10_000) | (at > 10_000)
    gm = np.where(bad, np.nan, gm); gt2 = np.where(bad, np.nan, gt); gi2 = np.where(bad | (ai > 10_000), np.nan, gi)
    lags = range(-10, 31)
    res["xcorr_mark_vs_tape"] = dict(valid_seconds=int((~bad).sum()), **(peak(xcorr(gt2, gm, lags)) or {}))
    res["xcorr_index_vs_tape"] = peak(xcorr(gt2, gi2, lags))
    res["xcorr_mark_vs_index"] = peak(xcorr(gi2, gm, lags))
    # --- signed premium
    sp = (mk - ix) / ix * 1e4
    res["mark_minus_index_signed_bps"] = pct(sp, (1, 5, 50, 95, 99))
    res["share_mark_below_index"] = round(float((sp < 0).mean()), 4)
    # --- open interest
    oi = vlib.load(dlp, hours, sym, "open_interest")
    res["schema_open_interest"] = sorted(oi.keys()) if oi else None
    mt = read_zip_csv(f"{pub}/metrics/{sym}-{day}.zip")
    if oi is not None and mt is not None:
        hdr = mt[0]
        pub_rows = {}
        for r in mt[1:]:
            try:
                ts = int(dt.datetime.strptime(r[0], "%Y-%m-%d %H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
            except ValueError:
                continue
            pub_rows[ts] = [float(x) if x not in ("", "nan") else np.nan for x in r[2:]]
        vi = {c: i for i, c in enumerate(hdr[2:])}
        ts = oi["timestamp"]; v = oi["sum_open_interest_value"]; q = oi["sum_open_interest"]
        eq_snap = eq_start = both = 0
        d_snap = []; d_start = []
        for a, b, c in zip(ts, v, q):
            ps = pub_rows.get(int(a)); pe = pub_rows.get(int(a) + 300_000)
            if ps is not None:
                d_snap.append(abs(ps[vi["sum_open_interest_value"]] - b) / b)
            if pe is not None:
                d_start.append(abs(pe[vi["sum_open_interest_value"]] - b) / b)
        res["oi_stamp"] = dict(public_columns=hdr, vendor_bars=int(len(ts)), public_rows=len(pub_rows),
                               rel_diff_vs_public_at_ts_snapshot=pct(d_snap, (0, 50, 95, 100)), n_snapshot=len(d_snap),
                               rel_diff_vs_public_at_ts_plus_300s=pct(d_start, (0, 50, 95, 100)), n_start=len(d_start),
                               share_equal_1e6_snapshot=round(float((np.array(d_snap) < 1e-6).mean()), 4) if d_snap else None,
                               share_equal_1e6_start=round(float((np.array(d_start) < 1e-6).mean()), 4) if d_start else None)
        keys = sorted(k for k in pub_rows if t0 <= k < t1)
        if keys:
            base = pub_rows[keys[0]][vi["sum_open_interest_value"]]
            first_drop = next((k for k in keys if pub_rows[k][vi["sum_open_interest_value"]] <= 0.95 * base), None)
            res["oi_public"] = dict(first_row=dt.datetime.fromtimestamp(keys[0] / 1000, dt.timezone.utc).strftime("%H:%M"), rows=len(keys),
                                    first_row_le95=dt.datetime.fromtimestamp(first_drop / 1000, dt.timezone.utc).strftime("%H:%M") if first_drop else None,
                                    ratio_columns_first_last={c: [pub_rows[keys[0]][i], pub_rows[keys[-1]][i]] for c, i in vi.items() if "ratio" in c})
    return res


def main():
    pub, r25, r26, out = sys.argv[1:5]
    cs = []
    for s in sys.argv[5:]:
        c = case(pub, r25, r26, s)
        cs.append(c)
        print(s, "done", flush=True)
        json.dump(cs, open(out, "w"), indent=1)


if __name__ == "__main__":
    main()
