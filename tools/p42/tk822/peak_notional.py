#!/usr/bin/env python3
"""TK-822: peak open notional of an R2 run with --keep-orders (portfolio check; the engine caps the NUMBER of positions only).
  peak_notional.py <run-root>   -> per window and period: max concurrent trades, peak open notional at the 1 500 $ position scale
  (entry fills +, exit fills -, sizes of the order log x 3), share of time above 1 500 $, trades entered while another one is open."""
import collections, csv, datetime as dt, sys
W = {"m01": ("2025-12-12", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28"), "m03": ("2026-02-09", "2026-03-01", "2026-03-31"),
     "m04": ("2026-03-12", "2026-04-01", "2026-04-30"), "m05": ("2026-04-11", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
     "wa": ("2026-06-17", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24"), "wc": ("2026-09-01", "2026-09-25", "2026-11-13"),
     "n1": ("2026-10-25", "2026-11-14", "2026-11-24")}
DAY = 86_400_000
root = sys.argv[1]
roles = collections.Counter()
tot = {"A": [0, 0.0, 0, 0, 0, 0], "B": [0, 0.0, 0, 0, 0, 0]}   # max trades, peak $, ms above 1500, ms above 0, entered-while-open, trades
for w, (t0, lo, hi) in W.items():
    d0 = dt.date.fromisoformat(t0)
    lo_ms = (dt.date.fromisoformat(lo) - d0).days * DAY
    hi_ms = ((dt.date.fromisoformat(hi) - d0).days + 1) * DAY
    keep = {}
    for r in csv.DictReader(open(f"{root}/{w}/r2/short-trades.csv")):
        if lo_ms <= int(r["entry_ms"]) < hi_ms:
            keep[(r["sym"], r["sig_ms"])] = (int(r["entry_ms"]), int(r["exit_ms"]))
    ev = []
    for r in csv.DictReader(open(f"{root}/{w}/r2/short-orders.csv")):
        if r["event"] != "fill" or (r["sym"], r["sig_ms"]) not in keep:
            continue
        roles[r["role"]] += 1
        ev.append((int(r["ms"]), -int(r["size_u"]) if r["role"] not in ("e1", "e2") else int(r["size_u"])))
    ev.sort(key=lambda x: (x[0], x[1]))
    cur = 0; peak = 0; above = 0; anyp = 0; last = None
    for ms, d in ev:
        if last is not None:
            if cur > 500_000_000: above += ms - last
            if cur > 0: anyp += ms - last
        cur += d; peak = max(peak, cur); last = ms
    tv = sorted([(a, 1) for a, b in keep.values()] + [(b, -1) for a, b in keep.values()], key=lambda x: (x[0], x[1]))
    c = mx = while_open = 0
    for _, s in tv:
        if s == 1 and c > 0: while_open += 1
        c += s; mx = max(mx, c)
    per = "B" if w in ("wc", "n1") else "A"
    x = tot[per]; x[0] = max(x[0], mx); x[1] = max(x[1], peak * 3 / 1e6); x[2] += above; x[3] += anyp; x[4] += while_open; x[5] += len(keep)
    print(f"{w}: trades {len(keep)} max open trades {mx} peak notional {peak * 3 / 1e6:.0f} $ entered while another is open {while_open} time above 1 500 $ {above / 3.6e6:.1f} h of {anyp / 3.6e6:.1f} h in position; residual {cur}")
for p, x in tot.items():
    print(f"period {p}: trades {x[5]} max open trades {x[0]} peak notional {x[1]:.0f} $ ({x[1] / 500 * 100:.0f} % of margin 500 $) entered while another is open {x[4]} time above 1 500 $ {x[2] / 3.6e6:.1f} h = {100 * x[2] / max(x[3], 1):.1f} % of time in position")
print("fill roles:", dict(roles))
