#!/usr/bin/env python3
"""TK-994: the zone exit of `stall_count.py` armed only AFTER a flow signal of TK-985 arm 3 has fired on the trade (E1 = taker-sell flow >= 2 x its median with no lower low over 30 s, «absorption»;
E2 = taker-sell flow of the last 30 s < 1/3 of the 30 s before the entry, «the selling dried up»). 9 cells (3 guards x E1 / E2 / either), ONE re-entry as in stall_count. Seen data, a description.

  TK991_TICKFIX=/data/tk991/entry_sec.json python3 stall_combo.py /data/tk985/p3/run /data/tk991/tape75
"""
from __future__ import annotations

import sys

sys.path.insert(0, "/tmp/tk994")
import stall_count as S  # noqa: E402

K, Cn = S.K, S.Cn
import ev_rules as R  # noqa: E402


def main(root: str, tape: str):
    T = K.load_trades(root, tape)
    ctxs = Cn.Ctxs(tape)
    natrs = {t.id: t.natr() for t in T}
    arm = {}
    for t in T:
        ctx = ctxs.get(t)
        d = {}
        for r in ("E1", "E2"):
            f = R.fire(ctx, r)
            d[r] = None if f is None else max(t.i0, int(f[0]) // 1000 - t.b0 - 1)
        both = [x for x in d.values() if x is not None]
        d["E1|E2"] = min(both) if both else None
        arm[t.id] = d
    print("cell | fires s·m·w | of100 stops | noR c1 pp | R1 c1: stop small win pp (25 / 26 / K5N) | R1 c5 pp | months +/-")
    for g in (10.0, 20.0, 40.0):
        for r in ("E1", "E2", "E1|E2"):
            rows = []
            for t in T:
                s0 = arm[t.id][r]
                if s0 is None:
                    continue
                d = S.one(t, ctxs, natrs[t.id], t.E * (1.0 + g / 1e4), 1, s0)
                if d:
                    rows.append(d)
            s = S.summ(rows, T)
            fr, a, b = s["fires"], s["no_c1"], s["re_c1"]
            print(f"E+{g:g}bps after {r} | {fr['stop']}·{fr['small']}·{fr['win']} | {s['of100_stops'] or 0:.1f} | {a['pp']:+.2f} | {b['stop']:+.2f} {b['small']:+.2f} {b['win']:+.2f} {b['pp']:+.2f} ({b['pp25']:+.2f} / {b['pp26']:+.2f} / {b['pp_k5']:+.2f}) | {s['re_c5']['pp']:+.2f} | {s['months_pos']}/{s['months_neg']}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
