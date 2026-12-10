#!/usr/bin/env python3
"""TK-986 truth-fresh: the cascade of 10.10.2025 on the PUBLIC data.binance.vision daily files (mark / index price klines 1 m, metrics = open interest 5 m, bookDepth).

  python3 -I truth_public.py <dir with mark-<SYM>.zip index-<SYM>.zip metrics-<SYM>.zip depth-<SYM>.zip> <out json> <SYM> [<SYM> ...]     (stdlib only; PC is fine, ~10 MB read)

Reference = the first second of our tape (aggTrades, price fall >= 100 bps / 60 s) from cascade_common.md: BTC 20:56:17, ETH 20:52:33, SOL 20:54:29, DOGE 20:54:22, ATOM 20:54:24.
A 1-m kline source cannot show a second: the rule is applied on bars, the answer is the first BAR that shows it and the time it is KNOWN (bar end = open + 60 s, causal):
  kline fall   first 1-m bar whose LOW is >= 100 bps below the previous bar's CLOSE  (a fall inside one bar or across the bar edge is seen by the bar that holds the low)
               and first bar whose CLOSE is >= 100 bps below the CLOSE 1 bar earlier / 5 bars earlier.
  OI           5-min bars (create_time = stamp of the snapshot): first stamp with sum_open_interest_value <= 95 % of the 20:00 stamp (the executor's vendor reading: BTC 21:15, ETH 21:05, DOGE 21:00);
               the first stamp with a bar-to-bar drop >= 5 % (resolution read).
  bookDepth    snapshots (cadence measured), the five BID buckets (-1 .. -5 %): first snapshot with the bucket notional <= 50 % of the median of 20:30-20:50 snapshots; share of snapshots equal to the previous
               one and the longest run of identical values (a bucket that does not move is not a live read); snapshot cadence p50 / p99 / max gap in seconds over the cascade hours 20-22.
No price outcome of any rule is read: only when a source first shows the move.
"""
import csv
import datetime as dt
import io
import json
import os
import sys
import zipfile

REF = {"BTCUSDT": "20:56:17", "ETHUSDT": "20:52:33", "SOLUSDT": "20:54:29", "DOGEUSDT": "20:54:22", "ATOMUSDT": "20:54:24"}
DAY = dt.datetime(2025, 10, 10, tzinfo=dt.timezone.utc)


def ms_of(hms):
    h, m, s = (int(x) for x in hms.split(":"))
    return int((DAY + dt.timedelta(hours=h, minutes=m, seconds=s)).timestamp() * 1000)


def hms(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%H:%M:%S")


def rows(zpath):
    with zipfile.ZipFile(zpath) as z:
        names = z.namelist()
        assert len(names) == 1, names
        txt = io.TextIOWrapper(z.open(names[0]), encoding="utf-8")
        return list(csv.reader(txt))


def klines(zpath):
    out = []
    for r in rows(zpath):
        if not r or not r[0].isdigit():
            continue
        out.append((int(r[0]), float(r[1]), float(r[2]), float(r[3]), float(r[4])))        # open_time, o, h, l, c
    return out


def kline_first(k, ref_ms, lo_ms, hi_ms):
    res = {}
    for i in range(5, len(k)):
        t = k[i][0]
        if t < lo_ms or t >= hi_ms:
            continue
        c1, c5 = k[i - 1][4], k[i - 5][4]
        if "low_vs_prev_close_100" not in res and k[i][3] <= c1 * 0.99:
            res["low_vs_prev_close_100"] = t
        if "close_vs_close1_100" not in res and k[i][4] <= c1 * 0.99:
            res["close_vs_close1_100"] = t
        if "close_vs_close5_100" not in res and k[i][4] <= c5 * 0.99:
            res["close_vs_close5_100"] = t
    return {n: {"bar_open": hms(t), "known_at": hms(t + 60_000), "known_minus_ref_s": (t + 60_000 - ref_ms) / 1000, "open_minus_ref_s": (t - ref_ms) / 1000} for n, t in res.items()}


def main():
    d, out = sys.argv[1], sys.argv[2]
    res = {}
    lo, hi = ms_of("20:30:00"), ms_of("23:00:00")
    for sym in sys.argv[3:]:
        ref = ms_of(REF[sym])
        r = {"ref_our_tape": REF[sym]}
        r["mark_1m"] = kline_first(klines(os.path.join(d, f"mark-{sym}.zip")), ref, lo, hi)
        r["index_1m"] = kline_first(klines(os.path.join(d, f"index-{sym}.zip")), ref, lo, hi)
        m = rows(os.path.join(d, f"metrics-{sym}.zip"))
        hdr = m[0]
        ci, cv = hdr.index("create_time"), hdr.index("sum_open_interest_value")
        oi = []
        for x in m[1:]:
            t = int(dt.datetime.strptime(x[ci], "%Y-%m-%d %H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
            oi.append((t, float(x[cv])))
        oi.sort()
        base = next(v for t, v in oi if t == ms_of("20:00:00"))
        first95 = next(((t, v) for t, v in oi if t >= ms_of("20:00:00") and v <= 0.95 * base), None)
        drop5 = next(((t, v) for (t0, v0), (t, v) in zip(oi, oi[1:]) if t >= ms_of("20:00:00") and v <= 0.95 * v0), None)
        gaps = sorted((b[0] - a[0]) / 1000 for a, b in zip(oi, oi[1:]))
        r["oi"] = {
            "bars": len(oi), "bar_gap_s_p50_max": [gaps[len(gaps) // 2], gaps[-1]],
            "value_20_00_M": base / 1e6,
            "first_le_95pct_of_20_00": hms(first95[0]) if first95 else None,
            "first_le_95pct_minus_ref_s": (first95[0] - ref) / 1000 if first95 else None,
            "first_bar_drop_ge_5pct": hms(drop5[0]) if drop5 else None,
            "first_bar_drop_minus_ref_s": (drop5[0] - ref) / 1000 if drop5 else None,
            "stamps_20_00_to_21_30_M": [(hms(t), round(v / 1e6, 1)) for t, v in oi if ms_of("20:45:00") <= t <= ms_of("21:30:00")],
        }
        dp = rows(os.path.join(d, f"depth-{sym}.zip"))
        hdr = dp[0]
        cts, cp, cn = hdr.index("timestamp"), hdr.index("percentage"), hdr.index("notional")
        snaps = {}
        for x in dp[1:]:
            t = int(dt.datetime.strptime(x[cts], "%Y-%m-%d %H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
            snaps.setdefault(t, {})[float(x[cp])] = float(x[cn])
        ts = sorted(snaps)
        gaps = sorted((b - a) / 1000 for a, b in zip(ts, ts[1:]) if lo - 30 * 60_000 <= a < hi)
        bk = {}
        for pc in (-1.0, -2.0, -3.0, -4.0, -5.0):
            ser = [(t, snaps[t][pc]) for t in ts if pc in snaps[t]]
            basev = sorted(v for t, v in ser if ms_of("20:30:00") <= t < ms_of("20:50:00"))
            bm = basev[len(basev) // 2] if basev else None
            f50 = next((t for t, v in ser if t >= ms_of("20:50:00") and bm and v <= 0.5 * bm), None)
            run = best = 0
            for (_, a), (_, b) in zip(ser, ser[1:]):
                run = run + 1 if a == b else 0
                best = max(best, run)
            eq = sum(1 for (_, a), (_, b) in zip(ser, ser[1:]) if a == b) / max(len(ser) - 1, 1)
            bk[str(int(pc))] = {"base_median_M": bm / 1e6 if bm else None, "first_le_50pct": hms(f50) if f50 else None,
                                "first_le_50pct_minus_ref_s": (f50 - ref) / 1000 if f50 else None, "equal_prev_share_day": round(eq, 3), "longest_equal_run_snapshots": best}
        r["bookDepth"] = {"snapshots_day": len(ts), "gap_s_p50_p99_max_20_23": [gaps[len(gaps) // 2], gaps[int(len(gaps) * .99)], gaps[-1]] if gaps else None, "bid_buckets": bk}
        res[sym] = r
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res, indent=1)[:6000])


if __name__ == "__main__":
    main()
