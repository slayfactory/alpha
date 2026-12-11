#!/usr/bin/env python3
"""TK-991 round 2 item 1: the entry second on ticks (srv). python3 entry_sec.py <p3 run root> <tape75 dir> <out.json>   (TK985_CODE = ev_tape dir; TK991_TICKFIX must be UNSET)

For every trade: the prints of the entry second split at the fill ms of the order log (`ent`): before / at-or-before the fill and STRICTLY after it (lo, hi, first, last, n), the offset of the fill inside the second, the raw prints (<= 400).
Then (b): every stop whose zone-bounce (K3) fires on the entry bar when the detector starts AT the entry bar (the pre-fix artifact), line by line: did the zone entry and the return happen before or after the fill."""
from __future__ import annotations

import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as K  # noqa: E402

import ev_tape as T  # noqa: E402

G = K.G_PRIMARY / 1e4


def agg(p):
    if len(p) == 0:
        return None
    return [float(p.min()) / 1e8, float(p.max()) / 1e8, float(p[0]) / 1e8, float(p[-1]) / 1e8, int(len(p))]


def main(root, tape, out):
    assert not os.environ.get("TK991_TICKFIX")
    trades = K.load_trades(root, tape)
    stores = {"25": T.Store(T.ROOT25, T.ROOT26), "26": T.Store(T.ROOT26, T.ROOT25)}
    trades.sort(key=lambda t: (t.m["w"] in T.W2025, t.sym, t.ent))
    res, mism, full = {}, 0, {}
    for i, t in enumerate(trades):
        st = stores["25" if t.m["w"] in T.W2025 else "26"]
        s0 = (t.ent // 1000) * 1000
        ts, ps, _, _, okd = st.span(t.sym, s0, s0 + 1000)
        pre, post = ps[ts <= t.ent], ps[ts > t.ent]
        a, b = agg(pre), agg(post)
        full[t.id] = [[int(x - t.ent), int(y)] for x, y in zip(ts, ps)]
        lo_all = min([x[0] for x in (a, b) if x] or [np.nan])
        if len(ps) and abs(lo_all - t.px["lo"][t.ke]) > 1e-9 * max(1.0, abs(lo_all)):
            mism += 1
        res[t.id] = dict(off=int(t.ent - s0), before=a, after=b, ok=bool(okd) and all(okd.values()),
                         prints=[[int(x - t.ent), int(y)] for x, y in zip(ts, ps)] if len(ts) <= 400 else None)
        if i % 100 == 0:
            print(i, len(trades), t.id, flush=True)
    json.dump(res, open(out, "w"), separators=(",", ":"))
    print("done", len(res), "entry-second bars vs tape low mismatches", mism, "no prints in the second", sum(1 for v in res.values() if not v["before"] and not v["after"]),
          "no prints after the fill", sum(1 for v in res.values() if not v["after"]), flush=True)
    print("\nstops whose K3 fires on the ENTRY bar when the detector starts at the entry bar:")
    for t in trades:
        if t.cl != "stop":
            continue
        lo, last = t.px["lo"], t.px["last"]
        r = K.zone_bounce(lo, last, t.ke, t.xe, t.L, G, p0=t.ke)
        if r is None or r[1] != t.ke:
            continue
        edge = t.L * (1 + K.ZONE)
        pr = full[t.id]
        ta, tr = edge * (1 - G), edge * (1 + G)
        arm_b = next((o for o, p in pr if o <= 0 and p / 1e8 <= ta), None)          # first zone entry at or before the fill
        arm_a = next((o for o, p in pr if o > 0 and p / 1e8 <= ta), None)           # first zone entry strictly after the fill
        ret_b = next((o for o, p in pr if arm_b is not None and o >= arm_b and o <= 0 and p / 1e8 >= tr), None)
        close = pr[-1][1] / 1e8 if pr else None
        after_fire = arm_a is not None and close is not None and close >= tr          # the detector on the prints strictly after the fill: arm after the fill, the second's close back above the return line
        npre, npost = sum(1 for o, _ in pr if o <= 0), sum(1 for o, _ in pr if o > 0)
        print(f"{t.id}: fill at +{res[t.id]['off']} ms of the second, prints at-or-before {npre} / after {npost}; zone entry before the fill {arm_b} ms, return before the fill {ret_b} ms; zone entry AFTER the fill {arm_a} ms; "
              f"second close {None if close is None else round((close / edge - 1) * 1e4, 1)} bps vs the zone edge (return line +5); fire on the post-fill prints only: {after_fire}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
