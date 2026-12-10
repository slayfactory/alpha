#!/usr/bin/env python3
"""TK-985 audit: vendor continuity per data type from the status-API object counts (tk931 coverage.csv + vendor_fresh.py csv).

  python3 vendor_cov.py <coverage.csv> <fresh.csv> <out.md>

Per type (trades, orderbook, ticker, mark_price, open_interest, liquidations): first / last hour with objects, hours with 0 objects between them,
hours with < 90 % of the type's trailing 48-hour median object count («partial»); last full hour and the lag to now (UTC).
Counts are objects of the vendor's hour prefix (one object = one symbol file), not rows.
"""
import csv
import datetime as dt
import statistics
import sys

TYPES = ["trades", "orderbook", "ticker", "mark_price", "open_interest", "liquidations"]


def load(p):
    out = {}
    for r in csv.DictReader(open(p)):
        out[r["hour"]] = {t: (int(r[t]) if r[t].lstrip("-").isdigit() else None) for t in TYPES}
    return out


def main(cov, fresh, out):
    d = load(cov)
    d.update(load(fresh))
    hours = sorted(d)
    now = dt.datetime.utcnow()
    lines = [f"Vendor object counts per hour (CryptoHFTData status API, binance_futures), {hours[0]} .. {hours[-1]} UTC, n = {len(hours)} hours; computed {now:%Y-%m-%d %H:%M} UTC.", "",
             "| type | first hour with objects | last hour with objects | last hour ≥ 90 % of trailing median | lag of the last full hour to now (h) | hours with 0 objects inside | hours < 90 % of trailing 48-h median inside | list of the zero hours (first 12) |",
             "|---|---|---|---|---|---|---|---|"]
    detail = []
    for t in TYPES:
        v = [(h, d[h][t]) for h in hours]
        nz = [h for h, c in v if c]
        first, last = nz[0], nz[-1]
        inside = [(h, c) for h, c in v if first <= h <= last]
        zero = [h for h, c in inside if not c]
        part, lastfull = [], None
        win = []
        for h, c in inside:
            if len(win) >= 12:
                med = statistics.median(win[-48:])
                if c and c < 0.9 * med:
                    part.append((h, c, int(med)))
                if c and c >= 0.9 * med:
                    lastfull = h
            if c:
                win.append(c)
        if lastfull is None:
            lastfull = last
        lh = dt.datetime.strptime(lastfull, "%Y-%m-%d %H") + dt.timedelta(hours=1)
        lag = (now - lh).total_seconds() / 3600
        lines.append(f"| {t} | {first} | {last} | {lastfull} | {lag:.1f} | {len(zero)} | {len(part)} | {', '.join(zero[:12])} |")
        detail.append((t, part))
    lines += ["", "Partial hours (count < 90 % of the trailing 48-h median; hour, objects, median):", ""]
    for t, part in detail:
        lines.append(f"- {t}: " + ("; ".join(f"{h} {c}/{m}" for h, c, m in part[:40]) + (f" … +{len(part) - 40}" if len(part) > 40 else "") if part else "none"))
    lines += ["", "Dead runs (consecutive hours with objects < 25 % of the trailing 48-h median or 0; for liquidations: < 10 % of the same hour's trades objects, the tk931 rule — a liquidation object exists only for a coin that had a print, so «fewer objects» alone is not a gap):", ""]
    for t in TYPES:
        runs, cur, win = [], None, []
        t0 = next(x for x in hours if d[x][t])
        for h in hours:
            c = d[h][t]
            if h < t0:
                dead = False
            elif t == "liquidations":
                tr = d[h]["trades"] or 0
                dead = (c or 0) < 0.10 * tr if tr else False
            else:
                dead = bool(win) and (c or 0) < 0.25 * statistics.median(win[-48:])
            if dead:
                cur = [h, h, 1] if cur is None else [cur[0], h, cur[2] + 1]
            else:
                if cur:
                    runs.append(cur)
                cur = None
            if c:
                win.append(c)
        if cur:
            runs.append(cur)
        lines.append(f"- {t}: {sum(r[2] for r in runs)} dead hours in {len(runs)} runs" + (": " + "; ".join(f"{a}..{b} ({n} h)" for a, b, n in runs[:25]) if runs else ""))
    open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main(*sys.argv[1:4])
