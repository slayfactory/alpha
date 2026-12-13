#!/usr/bin/env python3
"""TK-1045 Gate G0-d (protocol section 10): the producers against independent recomputations.
(1) BTC minute closes (the npz of btc_xx.py) vs a one-pass integer scan of the raw prints on 5 days; (2) the +kR touch and the H1 (1-h close >= SMA20) moment of 20 touched setups vs a minute-based recomputation
(hour close = the last print before the hour end, taken from the minute closes of the hour; SMA20 of 20 hour closes incl. the current); (3) the touch counts of `ceiling.py` reproduced on the 615 first-come rows
(131 / 271 of 614 complete windows at +6R / +4R, no stop); (4) the share of B1 / B2 fires at age < 60 s.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python g0d45.py <h418 out> <h383 out>
"""
import json
import random
import sys

import numpy as np

import common45 as K
import ev_tape as T

h418, h383 = sys.argv[1], sys.argv[2]
m0, btc = K.btc_minute_array(f"{h418}/btc_min.npz")
# (1) five days, a pure-python scan
rnd = random.Random(45)
days = sorted(rnd.sample(range(T.ms_of("2025-07-05") // K.DAY, T.ms_of("2026-11-10") // K.DAY), 5))
bad = 0
for d in days:
    st = K.STORES["2025"] if d * K.DAY < T.ms_of("2026-01-01") else K.STORES["2026"]
    x = st.day("BTCUSDT", d)
    last = {}
    for t, p in zip(x[0].tolist(), x[1].tolist()):
        last[(t - d * K.DAY) // K.MIN] = p
    cur = int(btc[d * 1440 - m0 - 1]) if d * 1440 - m0 > 0 else 0          # carry from the previous day's last minute
    for mi in range(1440):
        if mi in last:
            cur = last[mi]
        bad += int(btc[d * 1440 - m0 + mi]) != cur
print(f"(1) BTC minute closes: 5 days {[T.day_str(d * K.DAY) for d in days]}, mismatching minutes {bad} of {5 * 1440}")
# (2) 20 touched setups
pool = K.pool()
paths = json.load(open(f"{h383}/paths_h383.json"))
idx = [i for i, p in enumerate(paths) if p["6"] is not None and p["6"]["h1"] is not None]
rnd.shuffle(idx)
okt = okh = 0
for i in idx[:20]:
    r = pool[i]
    st = K.STORES[r["per"]]
    a, e = r["ent"], r["ent_px"]
    tt, pp, _v, _b, _o = st.span(r["sym"], a - 22 * K.HOUR, a + 24 * K.HOUR)
    lo = e * (1 - 6 * K.R_PCT / 100)
    touch = next((int(t) for t, p in zip(tt.tolist(), pp.tolist()) if t >= a and p <= lo), None)
    okt += touch == paths[i]["6"]["touch"]
    j0 = (a - 22 * K.HOUR) // K.HOUR
    n_h = int((a + 24 * K.HOUR) // K.HOUR - j0 + 2)
    mc = K.minute_closes_from_ticks(tt, pp, j0 * 60, n_h * 60)
    hc = np.array([mc[(h + 1) * 60 - 1] for h in range(n_h)])
    exp = None
    jt = touch // K.HOUR - j0
    for h in range(jt, n_h):
        close_ms = (j0 + h + 1) * K.HOUR
        if close_ms > a + 24 * K.HOUR:
            break
        w = hc[h - 19:h + 1]
        if h >= 19 and (w > 0).all() and hc[h] >= w.mean():
            exp = close_ms
            break
    okh += exp == paths[i]["6"]["h1"]
print(f"(2) touch moment equal {okt} of 20, H1 moment equal {okh} of 20")
# (3) counts on first-come rows with a complete 24 h window
fc = [i for i, r in enumerate(pool) if r["fc"] and paths[i]["full"]]
print(f"(3) first-come rows with a full 24 h window {len(fc)}; touches +6R {sum(1 for i in fc if paths[i]['6'] is not None)} (ceiling.py: 131), +4R {sum(1 for i in fc if paths[i]['4'] is not None)} (271)")
# (4) share of B1 / B2 fires at age < 60 s
fires = {int(k): v for k, v in json.load(open(f"{h418}/fires_h418.json")).items()}
for c, nm in ((2, "B1"), (3, "B2")):
    ages = [(t - pool[i]["ent"]) / 1000 for i, t in enumerate(fires[c]) if t is not None]
    print(f"(4) {nm}: fires {len(ages)}, age < 60 s: {sum(1 for a in ages if a < 60)} ({100 * sum(1 for a in ages if a < 60) / max(1, len(ages)):.0f} %), median {np.median(ages):.0f} s")
