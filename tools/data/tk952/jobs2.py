#!/usr/bin/env python3
"""TK-952 part 2 sample: every P-42 trade (TK-927 event list, ev = trade, t >= 28.06.2025) -> its hour and the hour before
(the TK-930 book window t − 90 min); + random coin-days (seed 952): coin from the CHFT orderbook list (USDT perps), day uniform
over 28.06.2025 … last full day, 2 random hours each.
usage: jobs2.py <events.csv> <sym-orderbook.json> <last day> <n random> <out.json>
"""
import csv
import datetime as dt
import json
import random
import sys


def main(ev_path, syms_path, last_day, n_rand, out):
    start = dt.date(2025, 6, 28)
    jobs = {}
    for r in csv.DictReader(open(ev_path)):
        if r["ev"] != "trade":
            continue
        t = int(r["t_ms"])
        T = dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc)
        if T.date() < start:
            continue
        for x in (T - dt.timedelta(hours=1), T):
            k = (r["sym"], x.date().isoformat())
            j = jobs.setdefault(k, {"sym": r["sym"], "day": k[1], "hours": [], "why": {}})
            if x.hour not in j["hours"]:
                j["hours"].append(x.hour)
                j["why"][str(x.hour)] = f"trade {r['src']} {r['out']}"
    syms = [s for s in json.load(open(syms_path))["symbols"] if s.endswith("USDT")]
    rnd = random.Random(952)
    ndays = (dt.date.fromisoformat(last_day) - start).days + 1
    for _ in range(int(n_rand)):
        s = rnd.choice(syms)
        d = (start + dt.timedelta(days=rnd.randrange(ndays))).isoformat()
        j = jobs.setdefault((s, d), {"sym": s, "day": d, "hours": [], "why": {}})
        for h in rnd.sample(range(24), 2):
            if h not in j["hours"]:
                j["hours"].append(h)
                j["why"][str(h)] = "random"
    L = sorted(jobs.values(), key=lambda j: (j["day"], j["sym"]))
    for j in L:
        j["hours"].sort()
    json.dump(L, open(out, "w"))
    print(len(L), "coin-days", sum(len(j["hours"]) for j in L), "coin-hours")


if __name__ == "__main__":
    main(*sys.argv[1:])
