#!/usr/bin/env python3
"""TK-875 part B (H11): candidate stream of the base (TK-867 signals-only dump, C0 keys, no portfolio) vs the 436 taken trades.
  python3 -I tk875_cand.py build   — /data/tk875/cand.csv: every candidate signal of the owned days with absolute time, match to a taken trade, reason not taken
Source: /data/tk867/cells/dump/<w>/c0/short-sigsx.csv (+ short-entryrej.csv) — one row per signal minute of every (coin, level) the base's signal logic produced, BEFORE the portfolio;
absolute time = T0 + sig_ms; owned days = TK-856 WIN. Taken = the 436 base trades (/data/tk875/in/trades.csv, matched by coin + signal ms).
"""
import csv, datetime as dt, os, sys
import numpy as np

R = "/data/tk875"
DUMP = "/data/tk867/cells/dump"
WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-05")]


def ms(d):
    return int(dt.datetime.strptime(d, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def build():
    taken = {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(R + "/in/trades.csv"))}
    rows = []
    for w, t0, lo, hi in WIN:
        b = ms(t0); a = ms(lo); z = ms(hi) + 86400000
        rej = {}
        p = "%s/%s/c0/short-entryrej.csv" % (DUMP, w)
        # entryrej belongs to the real run, not to the signals-only dump: read the base run's rows instead
        pr = "/data/tk861/b25/hist/%s/b25/short-entryrej.csv" % w
        if os.path.exists(pr):
            for r in csv.DictReader(open(pr)):
                rej[(r["sym"], b + int(r["sig_ms"]))] = r["why"]
        for r in csv.DictReader(open("%s/%s/c0/short-sigsx.csv" % (DUMP, w))):
            t = b + int(r["sig_ms"])
            if not (a <= t < z):
                continue
            k = (r["sym"], t)
            rows.append(dict(w=w, sym=r["sym"], level=r["level"], sig_ms=t, level_px=int(r["level_px_e8"]) / 1e8, dist=int(r["dist_e8"]) / 1e8, natr=int(r["natr_e8"]) / 1e8,
                             taken=1 if k in taken else 0, rej=rej.get(k, "")))
    rows.sort(key=lambda x: (x["sym"], x["sig_ms"]))
    with open(R + "/cand.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, list(rows[0])); wr.writeheader(); wr.writerows(rows)
    n_t = sum(r["taken"] for r in rows)
    print("candidates", len(rows), "matched to taken", n_t, "of", len(taken))
    miss = [k for k in taken if k not in {(r["sym"], r["sig_ms"]) for r in rows}]
    print("taken without candidate row", len(miss), miss[:5])


if __name__ == "__main__":
    build()
