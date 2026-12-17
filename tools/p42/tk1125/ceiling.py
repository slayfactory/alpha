#!/usr/bin/env python3
"""TK-1125 pass 2, item 2: how often the causal selector fires over ALL coins, and the ceiling as a count (descriptive, seen months only: days up to 2026-11-13).

  hours <out dir>            : 1-min bars `/data/bars/m42` -> per month: coin-hours (in-state minutes / 60), distinct coin-hour cells, coin-days, coins with trailing 60-min range (max high / min low over the last 60 min,
                                 >= 30 valid minutes) >= 10 % and >= 30 %; also the same on the sample's own coin-days (bars against the 100-ms tape reading) -> <out>/hours.md, hours.json
  ceiling <armed out> <hours json> : fills per in-state coin-hour of the pass-2 sample (fills whose trailing range at the fill >= x %), result per fill (L 4 ms), money per fill at a size cap, x coin-hours a month
                                 (модель: no queue, no impact, capacity = the sweep notional) -> <armed out>/ceiling.md

  srv: nice -n 19 /data/tk592/venv/bin/python ceiling.py hours <out> ; ... ceiling <armed out> <hours json>   (cwd: the code dir; imports tools/p42/bars42.py copy `bars42.py` placed next to it)
"""
import datetime as dt
import glob
import json
import os
import sys

import numpy as np
import pandas as pd

import bars42
import wick_armed as wa

CUT_DAY = (dt.date(2026, 11, 13) - dt.date(1970, 1, 1)).days
D = 1440


def coin_range(path):
    b, days, _ = bars42.read_store(path)
    days = [d for d in days if d[0] <= CUT_DAY]
    if not days:
        return None
    d0, d1 = days[0][0], days[-1][0]
    n = (d1 - d0 + 1) * D
    h = np.zeros(n, np.int64)
    lo = np.zeros(n, np.int64)
    for dd, off, ln in days:
        a = bars42.decode_day(b[off:off + ln])
        h[(dd - d0) * D:(dd - d0 + 1) * D] = a[1]
        lo[(dd - d0) * D:(dd - d0 + 1) * D] = a[2]
    ok = (h > 0) & (lo > 0)
    hs = pd.Series(np.where(ok, h, np.nan).astype(np.float64))
    ls = pd.Series(np.where(ok, lo, np.nan).astype(np.float64))
    rng = ((hs.rolling(60, min_periods=30).max() / ls.rolling(60, min_periods=30).min() - 1) * 100).to_numpy()
    return d0, rng, ok


def hours(out):
    files = sorted(glob.glob("/data/bars/m42/*.m42"))
    ms = {}
    perday = {}          # (sym, date) -> in-state minutes (10, 30)
    ncoin = 0
    for fn in files:
        sym = os.path.basename(fn)[:-4]
        r = coin_range(fn)
        if r is None:
            continue
        ncoin += 1
        d0, rng, ok = r
        nd = len(rng) // D
        dates = (np.datetime64("1970-01-01") + np.arange(d0, d0 + nd)).astype("datetime64[D]")
        mo = dates.astype("datetime64[M]").astype(str)
        for x in (10, 30):
            ins = (rng >= x).reshape(nd, D)
            per_day = ins.sum(axis=1)
            hr = ins.reshape(nd, 24, 60).any(axis=2).sum(axis=1)
            for j in np.flatnonzero(per_day):
                m = ms.setdefault(mo[j], {})
                m[f"min{x}"] = m.get(f"min{x}", 0) + int(per_day[j])
                m[f"cells{x}"] = m.get(f"cells{x}", 0) + int(hr[j])
                m[f"cd{x}"] = m.get(f"cd{x}", 0) + 1
                m.setdefault(f"coins{x}", set()).add(sym)
                perday.setdefault((sym, str(dates[j])), [0, 0])[0 if x == 10 else 1] = int(per_day[j])
        for mname in set(mo):
            m = ms.setdefault(mname, {})
            m["coin_days"] = m.get("coin_days", 0) + int((mo == mname).sum() and ok.reshape(nd, D)[mo == mname].any(axis=1).sum())
            m["days"] = max(m.get("days", 0), int((mo == mname).sum()))
    res = {}
    for mname in sorted(ms):
        m = ms[mname]
        res[mname] = dict(days=m.get("days", 0), coin_days=m.get("coin_days", 0), **{f"coin_hours{x}": round(m.get(f"min{x}", 0) / 60.0, 1) for x in (10, 30)},
                          **{f"cells{x}": m.get(f"cells{x}", 0) for x in (10, 30)}, **{f"cd{x}": m.get(f"cd{x}", 0) for x in (10, 30)}, **{f"coins{x}": len(m.get(f"coins{x}", ())) for x in (10, 30)})
    json.dump(dict(months=res, coins=ncoin), open(os.path.join(out, "hours.json"), "w"))
    f = open(os.path.join(out, "hours.md"), "w")
    f.write(f"# TK-1125 pass 2, item 2: coin-hours with the trailing 60-min range >= x % over all coins (measured, 1-min bars /data/bars/m42, {ncoin} coins with data up to 2026-11-13)\n\n"
            "Range = max high / min low over the last 60 one-minute bars (>= 30 with trades) − 1; a coin-hour = 60 in-state minutes; cells = distinct (coin, UTC hour) with >= 1 in-state minute; "
            "coin-days = coin-days with >= 1 in-state minute. 2026-11 holds 13 days only.\n\n"
            "| month | days | coin-days with data | coin-hours >= 10 % | cells >= 10 % | coin-days >= 10 % | coins >= 10 % | coin-hours >= 30 % | cells >= 30 % | coin-days >= 30 % | coins >= 30 % |\n|" + "---|" * 11 + "\n")
    for mname, r in res.items():
        f.write(f"| {mname} | {r['days']} | {r['coin_days']} | {r['coin_hours10']:,.0f} | {r['cells10']:,} | {r['cd10']:,} | {r['coins10']} | {r['coin_hours30']:,.0f} | {r['cells30']:,} | {r['cd30']:,} | {r['coins30']} |\n")
    # sample coin-days: bars against the tape reading
    try:
        E, T, meta, planned, wall = wa.load_all("/data/tk1125/out-armed")
        f.write("\n## Bars against the 100-ms tape on the sample's own coin-days (in-state hours; the bars window runs across midnight, the tape's starts at 00:10)\n\n| set | coin-days | bars >= 10 % | tape >= 10 % | bars >= 30 % | tape >= 30 % |\n|---|---|---|---|---|---|\n")
        for g in ("old", "new"):
            sel = [m for m in meta if (m["grp"] == "new") == (g == "new")]
            b10 = sum(perday.get((m["sym"], m["date"]), [0, 0])[0] for m in sel) / 60.0
            b30 = sum(perday.get((m["sym"], m["date"]), [0, 0])[1] for m in sel) / 60.0
            f.write(f"| {g} | {len(sel)} | {b10:.1f} | {sum(m['h10'] for m in sel):.1f} | {b30:.1f} | {sum(m['h30'] for m in sel):.1f} |\n")
    except Exception as e:  # the armed run is not there yet
        f.write(f"\n(sample cross-check not written: {e})\n")
    f.close()
    print(open(os.path.join(out, "hours.md")).read())


def ceiling(armed_out, hours_json):
    H = json.load(open(hours_json))["months"]
    E, T, meta, planned, wall = wa.load_all(armed_out)
    cd = E[:, wa.NCOL].astype(int)
    grp = np.array([m["grp"] for m in meta])[cd]
    side, k, rng, PL = E[:, 0], E[:, 1], E[:, 5], E[:, 3]
    gross, net, cls, Dd = wa.outcome(E, 2)
    cxl = E[:, 12 + 6 * 2 + 5]
    months = [m for m in sorted(H) if "2026-06" <= m <= "2026-11"]
    f = open(os.path.join(armed_out, "ceiling.md"), "w")
    W = f.write
    W("# TK-1125 pass 2, item 2: the ceiling as a count (модель; seen months 2026-06 … 13.11; descriptive)\n\n"
      "ceiling a month = in-state coin-hours of the month (all coins, `hours.md`) × fills per in-state coin-hour (the sample) × money per fill. The sample's in-state hours are the 100-ms tape hours of its coin-days with the same range definition; "
      "fills = the fills whose trailing 60-min range at the fill is >= x %. Money per fill = net bps (L 4 ms) × size / 1e4, size = min(cap X, capA, capX of the exit for wins) — no queue, no impact, the level's capacity = the notional printed in the sweep. "
      "The rate uses one set (the new random set is the unbiased one; the old set was picked by same-day size and is shown beside).\n\n")
    for x, hk in ((10, "h10"), (30, "h30")):
        W(f"## Range >= {x} %\n\nLine A = size min(X, capA) (exit always completes), line B = size min(X, capA, capX) for wins, losses in full (see section 5 of the report).\n\n"
          "| set | cut | coin-days | in-state coin-hours | fills | fills per in-state hour | mean hold s (L 4 ms) | open fills per in-state coin (avg) | net / fill, bps | A $ per fill at X = 500 | at 1k | at 10k | B $ per fill at 1k | at 10k |\n|" + "---|" * 14 + "\n")
        rows = {}
        for g in ("old", "new"):
            sel = [i for i, m in enumerate(meta) if (m["grp"] == "new") == (g == "new")]
            hrs = sum(meta[i][hk] for i in sel)
            inset = np.isin(cd, sel)
            for kk in wa.KS:
                for sd in (1, -1):
                    m = inset & (k == kk) & (side == sd) & (rng >= x)
                    if not m.any() or hrs <= 0:
                        continue
                    sz = {}
                    for X in (500.0, 1e3, 1e4):
                        sa = np.minimum(X, E[:, 8])
                        sz[("A", X)] = (net * sa / 1e4)[m].mean()
                        sz[("B", X)] = (net * np.minimum(sa, np.where(cls == 1, np.nan_to_num(cxl, nan=0.0), 1e18)) / 1e4)[m].mean()
                    rows[(g, kk, sd)] = (int(m.sum()) / hrs, sz)
                    hold = E[m, 12 + 6 * 2 + 2].mean() / 1000.0
                    W(f"| {g} | k {kk:g} · {'buy under' if sd > 0 else 'sell over'} | {len(sel)} | {hrs:.1f} | {int(m.sum())} | {int(m.sum()) / hrs:.2f} | {hold:.0f} | {int(m.sum()) / hrs * hold / 3600:.2f} | {net[m].mean():+.1f} | "
                      f"{sz[('A', 500.0)]:+.2f} | {sz[('A', 1e3)]:+.2f} | {sz[('A', 1e4)]:+.2f} | {sz[('B', 1e3)]:+.2f} | {sz[('B', 1e4)]:+.2f} |\n")
        for sd, nm in ((1, "buy under"), (-1, "sell over")):
            W(f"\nCeiling a month, {nm}: the month's in-state coin-hours of all coins (`hours.md`) × the set's fills per in-state hour × the set's A $ per fill; cell = fills a month ; $ a month at X = 500 (= pp of a 500 $ deposit × 5) ; $ a month at X = 10k. "
              "Old = days picked by same-day size (not tradable), new = random days (few in-state hours, thin).\n\n| month | in-state coin-hours | " + " | ".join(f"k {kk:g} old | k {kk:g} new" for kk in wa.KS) + " |\n|" + "---|" * (2 + 2 * len(wa.KS)) + "\n")
            for mo in months:
                ch = H[mo][f"coin_hours{x}"]
                cells = []
                for kk in wa.KS:
                    for g in ("old", "new"):
                        r = rows.get((g, kk, sd))
                        cells.append("n/a" if r is None else f"{r[0] * ch:,.0f} ; {r[0] * ch * r[1][('A', 500.0)]:+,.0f} ; {r[0] * ch * r[1][('A', 1e4)]:+,.0f}")
                W(f"| {mo} | {ch:,.0f} | " + " | ".join(cells) + " |\n")
        W("\n")
    f.close()
    print(open(os.path.join(armed_out, "ceiling.md")).read()[:3000])


if __name__ == "__main__":
    if sys.argv[1] == "hours":
        hours(sys.argv[2])
    else:
        ceiling(sys.argv[2], sys.argv[3])
