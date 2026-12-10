#!/usr/bin/env python3
"""TK-986 critic round 1 (items 1, 3, 5, 13b, 14): the print clock E - T and the print CONTENT by month, the switch hour, the symbol filter of the compact files.

  python3 liq_fix_clock.py <liq all dir[,dir2,...]> <vendor_sizes.csv> <out md> <out json>      (srv, system python3: numpy + pyarrow; compact hour files = TK-931 `extract.py` output)

Per month over ALL compact hour files present (hours are bucketed by RECEIVE hour):
  E - T percentiles p1 / p5 / p10 / p25 / p50 / p75 / p95 / p99 / max (ms), share of prints with E - T < 900 ms and > 1100 ms;
  print notional (quote): all prints p50 and mean, BTCUSDT p50, ISOLATED prints (no print of the same symbol within 10 s before or after, E clock) p50 and their share,
  p50 notional of prints with E - T < 900 ms and with E - T >= 1000 ms; receive lag (recv - E) p50 / p95.
Switch hour: per hour file from 2026-04-12 to 2026-04-16 the median E - T (the hours that exist).
Symbol filter: the extractor keeps only symbols ending in USDT; compare symbols in the file with the vendor objects / USDT objects (`vendor_sizes.csv`, 18 sampled hours) where both exist.
"""
import csv
import datetime as dt
import glob
import json
import os
import sys

import numpy as np
import pyarrow.parquet as pq

QS = (1, 5, 10, 25, 50, 75, 95, 99, 100)


def main():
    d, sizes, outmd, outjs = sys.argv[1:5]
    files = sorted({os.path.basename(f): f for dd in d.split(",") for f in glob.glob(f"{dd}/*.parquet")}.values(), key=os.path.basename)
    per = {}
    hours_sw = []
    symcnt = {}
    for f in files:
        h = os.path.basename(f)[:-8]
        t = pq.read_table(f, columns=["sym", "trade_time", "event_time", "recv_ms", "notional"]).to_pydict()
        n = len(t["sym"])
        if n == 0:
            continue
        sym = np.array(t["sym"], dtype=object)
        E = np.array(t["event_time"], dtype=np.int64); T = np.array(t["trade_time"], dtype=np.int64)
        R = np.array(t["recv_ms"], dtype=np.int64); nt = np.array(t["notional"], dtype=np.float64)
        symcnt[h.replace("_", " ")] = len(set(t["sym"]))
        if "2026-04-12" <= h[:10] <= "2026-04-16":
            hours_sw.append((h, n, float(np.median(E - T))))
        o = np.lexsort((E, sym))
        s2, e2 = sym[o], E[o]
        prv = np.full(n, 10**12, np.int64); nxt = np.full(n, 10**12, np.int64)
        same = s2[1:] == s2[:-1]
        gaps = np.where(same, e2[1:] - e2[:-1], 10**12)
        prv[1:] = gaps; nxt[:-1] = gaps
        iso = np.zeros(n, bool); iso[o] = (prv >= 10000) & (nxt >= 10000)
        btc = sym == "BTCUSDT"
        a = per.setdefault(h[:7], dict(emt=[], nt=[], iso=[], btc=[], lag=[]))
        a["emt"].append(E - T); a["nt"].append(nt); a["iso"].append(iso); a["btc"].append(btc); a["lag"].append(R - E)
    rows = []
    for m in sorted(per):
        a = per[m]
        emt = np.concatenate(a["emt"]); nt = np.concatenate(a["nt"]); iso = np.concatenate(a["iso"]); btc = np.concatenate(a["btc"]); lag = np.concatenate(a["lag"])
        r = dict(month=m, prints=int(len(emt)), **{f"emt_p{q}": float(np.percentile(emt, q)) for q in QS})
        r["lt900"] = round(float((emt < 900).mean()), 4); r["gt1100"] = round(float((emt > 1100).mean()), 4)
        r["nt_p50"] = round(float(np.median(nt)), 1); r["nt_mean"] = round(float(nt.mean()), 1)
        r["btc_p50"] = round(float(np.median(nt[btc])), 1) if btc.any() else None
        r["iso_share"] = round(float(iso.mean()), 3); r["iso_p50"] = round(float(np.median(nt[iso])), 1) if iso.any() else None
        lt = emt < 900; ge = emt >= 1000
        r["nt_p50_emt_lt900"] = round(float(np.median(nt[lt])), 1) if lt.sum() > 30 else None
        r["nt_p50_emt_ge1000"] = round(float(np.median(nt[ge])), 1) if ge.sum() > 30 else None
        r["lag_p50"] = float(np.percentile(lag, 50)); r["lag_p95"] = float(np.percentile(lag, 95))
        rows.append(r)
    # symbol filter vs vendor objects
    filt = []
    for r in csv.DictReader(open(sizes)):
        if r["type"] == "liquidations" and r["hour"] in symcnt:
            filt.append(dict(hour=r["hour"], objects=int(r["objects"]), usdt_objects=int(r["usdt_objects"]), file_symbols=symcnt[r["hour"]]))
    json.dump(dict(months=rows, switch=hours_sw, filter=filt), open(outjs, "w"), indent=1)
    with open(outmd, "w") as w:
        w.write("| month | prints | E-T p1 / p5 / p10 / p25 / p50 / p75 / p95 / p99 / max (ms) | < 900 ms | > 1100 ms | all p50 / mean $ | BTC p50 $ | isolated share / p50 $ | p50 $ E-T < 900 / >= 1000 | recv-E p50 / p95 ms |\n|---|---|---|---|---|---|---|---|---|---|\n")
        for r in rows:
            w.write(f"| {r['month']} | {r['prints']} | " + " / ".join(f"{r[f'emt_p{q}']:g}" for q in QS) + f" | {r['lt900']} | {r['gt1100']} | {r['nt_p50']:g} / {r['nt_mean']:g} | {r['btc_p50']} | {r['iso_share']} / {r['iso_p50']} | {r['nt_p50_emt_lt900']} / {r['nt_p50_emt_ge1000']} | {r['lag_p50']:g} / {r['lag_p95']:g} |\n")
        w.write("\nSwitch hours (file hour = receive hour; n; median E-T ms):\n\n" + "\n".join(f"- {h}: {n} prints, {m:g}" for h, n, m in hours_sw) + "\n\nSymbol filter (hour: vendor objects / USDT objects / symbols in the compact file):\n\n" + "\n".join(f"- {x['hour']}: {x['objects']} / {x['usdt_objects']} / {x['file_symbols']}" for x in filt) + "\n")
    print(open(outmd).read()[:6000])


if __name__ == "__main__":
    main()
