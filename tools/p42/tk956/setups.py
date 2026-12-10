#!/usr/bin/env python3
"""TK-956 step 2: every K5N setup (short-setup.csv, role = level, any reason) with its absolute signal time and level px, and the coin-days
its [signal, signal + 4 h] touches (the extraction jobs for the trimmed store).

  python3 setups.py <out dir>      → <out>/setups.csv (w, sym, sig_rel, sig_abs, L_e8, ent_abs, day, reason), <out>/jobs.csv (sym, day)

Windows / owned days as tools/p42/tk906/causes.py (owned = entry day — signal day without a trade — within the window's owned range; months 2025-08 … 2026-11).
"""
import csv
import datetime as dt
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from causes import W25, W26, day_of, ms  # noqa: E402

SPAN = 4 * 3_600_000
FIRST, LAST = "2025-08-01", "2026-11-30"


def main(out):
    os.makedirs(out, exist_ok=True)
    rows, jobs = [], set()
    for year, wins, root in (("2025", W25, "/data/tk904/run/hist"), ("2026", [w for w in W26 if w[0] != "fwd"], "/data/tk903/gate/hist")):
        for w, t0, lo, hi in wins:
            base = ms(t0)
            env = f"{root}/{w}/run-env.json"
            if os.path.exists(env):
                e0 = json.load(open(env))["env"].get("P42_T0")
                assert e0 is None or ms(e0) == base, (w, e0, t0)
            ent = {(r["sym"], int(r["sig_ms"])): base + int(r["entry_ms"]) for r in csv.DictReader(open(f"{root}/{w}/c5n/short-trades.csv"))}
            for r in csv.DictReader(open(f"{root}/{w}/c5n/short-setup.csv")):
                if r["role"] != "level":
                    continue
                sig = base + int(r["sig_ms"])
                e_ = ent.get((r["sym"], int(r["sig_ms"])))
                day = day_of(e_ if e_ else sig)  # owned by the entry day (as causes.py), else the signal day
                if not (lo <= day <= hi) or not (FIRST <= day <= LAST):
                    continue
                rows.append(dict(year=year, w=w, sym=r["sym"], sig_rel=int(r["sig_ms"]), sig_abs=sig, L_e8=int(r["px_e8"]), ent_abs=ent.get((r["sym"], int(r["sig_ms"])), ""), day=day,
                                 reason=r["reason"].split(";")[0]))
                jobs.add((r["sym"], day_of(sig)))
                jobs.add((r["sym"], day))
                jobs.add((r["sym"], day_of(max(sig + SPAN, int(rows[-1]["ent_abs"] or 0)))))
    with open(f"{out}/setups.csv", "w", newline="") as f:
        wr = csv.DictWriter(f, list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    with open(f"{out}/jobs.csv", "w", newline="") as f:
        f.write("sym,day\n")
        for s, d in sorted(jobs, key=lambda x: (x[1], x[0])):
            f.write(f"{s},{d}\n")
    print(len(rows), "setups,", len(jobs), "coin-days", dt.datetime.now(dt.timezone.utc).isoformat())


if __name__ == "__main__":
    main(sys.argv[1])
