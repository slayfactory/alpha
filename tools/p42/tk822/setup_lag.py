#!/usr/bin/env python3
"""TK-822 control builds: pivot-confirmation lag of the touches of traded signals (SETUP invariant detail).
  setup_lag.py <run-root> [...]   -> per run: distribution of (confirm - bar end) in 30-min bars; trades whose signal comes before
  bar end + 2 bars of one of its touches (signal relies on a pivot not yet confirmable with k = 2) and their sum $ (1 500 $)."""
import collections, csv, sys
W = "m01 m02 m03 m04 m05 m06 wa wb wc n1".split()
BAR = 1_800_000
for root in sys.argv[1:]:
    c = collections.Counter(); early = {}; net = {}
    for w in W:
        for r in csv.DictReader(open(f"{root}/{w}/r2/short-trades.csv")):
            net[(w, r["sym"], r["sig_ms"])] = 3 * float(r["net"])
        for r in csv.DictReader(open(f"{root}/{w}/r2/short-setup.csv")):
            k = (w, r["sym"], r["sig_ms"])
            if r["role"] != "touch" or k not in net:
                continue
            kv = dict(x.split("=") for x in r["reason"].split(";") if "=" in x)
            c[(int(kv["confirm_ms"]) - int(r["to_ms"])) // BAR] += 1
            if int(r["to_ms"]) + 2 * BAR > int(r["sig_ms"]):
                early[k] = min(early.get(k, 10 ** 18), int(r["sig_ms"]) - int(r["to_ms"]))
    s = sum(net[k] for k in early)
    print(f"{root}: trades {len(net)} sum $ {sum(net.values()):+.2f}; touch lag (bars: rows) {sorted(c.items())}; "
          f"trades signalled before bar end + 2 bars of a touch: {len(early)}, sum $ {s:+.2f}, plus {sum(net[k] > 0 for k in early)} minus {sum(net[k] <= 0 for k in early)}")
