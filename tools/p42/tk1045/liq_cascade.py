#!/usr/bin/env python3
"""TK-1045 v2 pre-run count (critic FIX 1): the owner's H-407 object counted DIRECTLY, not inside the price-proxy cells.

His object (SRC-004 V26-V28, В-301 list item «cover alt shorts when BTC turns up off a liquidation low»): a BTC long-liquidation cascade, then the first BTC buy-back minute.
Count per base trade (615, `x_e25_cn`, the same rows as ceiling.py): while the short is open, at a BTC minute close t the BTCUSDT long-liquidation notional (side SELL = a forced sale
of a long) in (t - 10 min, t] is >= L ($1 / 3 / 10 M) -> the cascade is ARMED; the FIRE is the first BTC minute close strictly after the arming minute that closes up (close > the previous minute
close) while the position is still open (decision at the minute close, the exit would arrive +4 ms: as ceiling.bounce_fire). Two readings of «while the short is open»:
  A: the 10-min window may reach back before our entry (a cascade seen while we are short);
  B: only liquidations after our entry count (the cascade happens while we are short).
Coverage: a trade is COVERED when every UTC hour of [entry - 10 min, exit] has a liquidation hour file in one of the three roots; uncovered trades are counted apart (gaps 2025-10, 2025-11, 2026-04).
Per-year rate = fires x 12 / 16 months (TK-1024 reader: 2025 5,0 + 2026 11,0 months); coverage-scaled rate = fires of a period / the covered share of that period's trades, then the same x 12 / 16.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python liq_cascade.py <trades.csv> <out dir>      (one process, systemd-run; reads days <= 14.11.2026 only)
"""
import csv
import json
import os
import sys

import numpy as np

import ceiling as C
import ev_tape as T

MIN, HOUR, LAT = 60_000, 3_600_000, 4
WIN = 10 * MIN
L_GRID = (1e6, 3e6, 10e6)
MONTHS = {"2025": 5.0, "2026": 11.0}
_cache = {}


def hour_events(h):
    """(event_time, notional) arrays of BTCUSDT SELL (= long liquidations) in the UTC hour index h, sorted; None when no hour file exists in any root."""
    if h in _cache:
        return _cache[h]
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    name = T.dt.datetime.fromtimestamp(h * HOUR / 1000, T.dt.timezone.utc).strftime("%Y-%m-%d_%H") + ".parquet"
    path = next((os.path.join(d, name) for d in C.LIQ_DIRS if os.path.exists(os.path.join(d, name))), None)
    if path is None:
        _cache[h] = None
        return None
    tb = pq.read_table(path, columns=["sym", "side", "event_time", "notional"])
    tb = tb.filter(pc.and_(pc.equal(tb["sym"], "BTCUSDT"), pc.equal(tb["side"], "SELL")))
    et = np.array(tb["event_time"].to_pylist(), dtype=np.int64)
    nt = np.array(tb["notional"].to_pylist(), dtype=np.float64)
    o = np.argsort(et, kind="stable")
    _cache[h] = (et[o], nt[o])
    if len(_cache) > 400:
        _cache.pop(next(iter(_cache)))
    return _cache[h]


def trade_events(ent, ext):
    """all BTC SELL liquidation events of [entry - 10 min, exit] (arrays), or None when an hour file is missing."""
    ets, nts = [], []
    for h in range((ent - WIN) // HOUR, ext // HOUR + 1):
        x = hour_events(h)
        if x is None:
            return None
        ets.append(x[0])
        nts.append(x[1])
    et = np.concatenate(ets) if ets else np.zeros(0, np.int64)
    nt = np.concatenate(nts) if nts else np.zeros(0)
    return et, nt


def window_sum(et, cs, t, lo_bound):
    """sum of notional with max(t - WIN, lo_bound) < event_time <= t (cs = cumulative sum with a leading 0)."""
    lo = max(t - WIN, lo_bound)
    return cs[np.searchsorted(et, t, "right")] - cs[np.searchsorted(et, lo, "right")]


def cascade_fire(c, ref_min, ent, ext, et, nt, L, strict):
    """(fire ms, arming ms, W at arming) or (None, arm ms or None, W): the first up-minute close strictly after the arming minute, while open."""
    cs = np.concatenate([[0.0], np.cumsum(nt)])
    lo_bound = ent if strict else -1
    arm = None
    armw = 0.0
    for i in range(1, len(c)):
        close_ms = (ref_min + i + 1) * C.MIN
        if close_ms + LAT >= ext:
            break
        ci, cp = int(c[i]), int(c[i - 1])
        if ci <= 0 or cp <= 0:
            continue
        if arm is not None and ci > cp:
            return close_ms, arm, armw
        if arm is None:
            w = window_sum(et, cs, close_ms, lo_bound)
            if w >= L:
                arm, armw = close_ms, w
    return None, arm, armw


def main(trades_csv, out):
    os.makedirs(out, exist_ok=True)
    rows = []
    for r in csv.DictReader(open(trades_csv)):
        rows.append(dict(per=r["period"], w=r["w"], sym=r["sym"], mo=r["mo"], ent=int(r["ent"]), ext=int(r["ext"]), kind=r["kind"], pnl=float(r["pnl_pct"])))
    for r in rows:
        r["cl"] = C.cls(r)
    cache = {}
    cells = {(L, v): [] for L in L_GRID for v in ("A", "B")}
    cov, btc_ok = [], []
    for k, r in enumerate(rows):
        st = C.STORES[r["per"]]
        ref = r["ent"] // C.MIN - 1
        m0, c, ok = T.btc_minutes(st, ref * C.MIN, r["ext"] + C.MIN, cache)
        good = bool(len(ok) and ok.all())
        btc_ok.append(good)
        ev = trade_events(r["ent"], r["ext"]) if good else None
        cov.append(ev is not None)
        for (L, v), lst in cells.items():
            if ev is None:
                lst.append(None)
                continue
            lst.append(cascade_fire(c, m0, r["ent"], r["ext"], ev[0], ev[1], L, v == "B"))
    json.dump(dict(rows=rows, cov=cov, btc_ok=btc_ok, cells={f"{int(L / 1e6)}_{v}": [None if x is None else list(x) for x in lst] for (L, v), lst in cells.items()}),
              open(os.path.join(out, "liq_cascade_raw.json"), "w"), default=str)
    report(rows, cov, btc_ok, cells, out)


def report(rows, cov, btc_ok, cells, out):
    P_ = []
    P = P_.append
    n_all = len(rows)
    P("# TK-1045 v2 pre-run count: the owner's H-407 object counted directly (BTC long-liquidation cascade, then the first BTC up-minute, while the short is open)\n")
    P("Descriptive count on stored rows (seen data, no lever P&L). Base 615 trades `x_e25_cn`, BTC minute data complete for "
      f"{sum(btc_ok)} of {n_all}; liquidation side SELL = long liquidation (checked: 10.10.2025 21:00 UTC BTC SELL $129 M vs BUY $34 M).\n")
    P("Definition: cascade ARMED at the first BTC minute close while open with BTCUSDT long-liquidation notional in the last 10 min >= L; FIRE = the first minute close strictly after the arming minute that closes up (close > previous close) "
      "while the position is still open. A: the 10-min window may include liquidations before our entry; B: only liquidations after our entry. Months: 2025 5,0 + 2026 11,0 = 16 (TK-1024 reader).\n")
    P("## Coverage of the liquidation hour files by trade (all hours of [entry - 10 min, exit] present in the union of the three roots)\n")
    P("| period | trades | BTC ok | liquidation-covered | uncovered | uncovered by month |")
    P("|---|---|---|---|---|---|")
    for per in ("2025", "2026"):
        idx = [i for i, r in enumerate(rows) if r["per"] == per]
        unc = [i for i in idx if not cov[i]]
        by = {}
        for i in unc:
            by[rows[i]["mo"]] = by.get(rows[i]["mo"], 0) + 1
        P(f"| {per} | {len(idx)} | {sum(btc_ok[i] for i in idx)} | {sum(cov[i] for i in idx)} | {len(unc)} | {', '.join(f'{m} {n}' for m, n in sorted(by.items())) or '-'} |")
    P("")
    P("## Cascade then first up-minute, per threshold L and reading A / B\n")
    P("| L | reading | trades armed (covered) | fires | stops fired / 42 | small minuses / 239 | wins / 334 | fires 2025 · 2026 (covered) | per year raw (x12/16) | per year coverage-scaled (model) | median age at fire s | median W at arming $M |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    cov_share = {per: sum(cov[i] for i, r in enumerate(rows) if r["per"] == per) / max(1, sum(1 for r in rows if r["per"] == per)) for per in ("2025", "2026")}
    res = {}
    for (L, v), lst in cells.items():
        armed = [i for i, x in enumerate(lst) if x is not None and x[1] is not None]
        fire = [i for i, x in enumerate(lst) if x is not None and x[0] is not None]
        cc = {k: sum(1 for i in fire if rows[i]["cl"] == k) for k in ("stop", "small", "win")}
        y = {per: sum(1 for i in fire if rows[i]["per"] == per) for per in ("2025", "2026")}
        raw = (y["2025"] + y["2026"]) * 12 / 16
        sc = (y["2025"] / cov_share["2025"] + y["2026"] / cov_share["2026"]) * 12 / 16 if all(cov_share.values()) else float("nan")
        age = np.median([(lst[i][0] - rows[i]["ent"]) / 1000 for i in fire]) if fire else float("nan")
        wmed = np.median([lst[i][2] / 1e6 for i in fire]) if fire else float("nan")
        res[(L, v)] = (len(armed), len(fire), y, raw, sc)
        P(f"| ${int(L / 1e6)} M | {v} | {len(armed)} | {len(fire)} | {cc['stop']} | {cc['small']} | {cc['win']} | {y['2025']} · {y['2026']} | {raw:.1f} | {sc:.1f} | {age:.0f} | {wmed:.1f} |")
    P("")
    P(f"Covered share of trades: 2025 {100 * cov_share['2025']:.0f} %, 2026 {100 * cov_share['2026']:.0f} %. Gate written before the count (coordinator): >= 20 fires a year (coverage-scaled, the gaps are lost data not absence) = his object is an H-407 cell; fewer = «his object blind on our trades, n = <fires>».\n")
    open(os.path.join(out, "liq_cascade.md"), "w").write("\n".join(P_) + "\n")
    print("\n".join(P_))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
