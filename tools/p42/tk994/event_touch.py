#!/usr/bin/env python3
"""TK-994 (framing audit): the touch count the frame asks for, for the event rules of TK-985 arm 3 that were built (PS-1347, thresholds as written, nothing tuned) and never run on the trades.

  python3 event_touch.py /data/tk991/tape75 <out.json>        (srv; TK985_CODE = /data/tk985/code-s1b-a3)

Per rule: on how many of the 616 stored trades it fires while the position is open (stops · small minuses · wins), «of 100 firings N on stop trades» (base 6,8), and the money of its own action
(`ev_cf.counterfactual`, engine formulas, no slip) as three lines in % of the deposit and pp a month, by year. NOT the pre-registered read (no twin, no gates, no comparator for E3): a count that
says which rule touches what — the first field of a VESSELS row. Seen data, 9 rules.
"""
from __future__ import annotations

import collections
import json
import sys

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_cf as C  # noqa: E402
import ev_rules as R  # noqa: E402
import ev_twin as W  # noqa: E402

RULES = ("E1", "E2", "E3", "E4", "E6", "E7", "E8", "E10", "E11")
DAYS = {"2025": 153.0, "2026": 317.0}
MON = 30.44
CLS = ("stop", "small", "win")


def main(tape: str, outp: str):
    metas = [json.loads(ln) for ln in open(f"{tape}/meta.jsonl", encoding="utf-8")]
    metas = [m for m in metas if m.get("n", 0) > 0 and not m.get("iso")]
    res = {r: dict(fires=collections.Counter(), d=collections.Counter(), dy=collections.Counter(), changed=collections.Counter(), err=0) for r in RULES}
    for m in metas:
        ctx = W.load_ctx(dict(m), tape, None)
        for r in RULES:
            try:
                f = R.fire(ctx, r)
            except Exception:
                res[r]["err"] += 1
                continue
            if f is None:
                continue
            cf = C.counterfactual(ctx, r, int(f[0]))
            res[r]["fires"][m["cl"]] += 1
            if cf["changed"]:
                res[r]["changed"][m["cl"]] += 1
                dlt = (cf["cf_pnl"] - m["pnl"]) / 25.0
                res[r]["d"][m["cl"]] += dlt
                res[r]["dy"][m["period"]] += dlt
    months = sum(DAYS.values()) / MON
    print("trades", len(metas), dict(collections.Counter(m["cl"] for m in metas)))
    print("rule | fires stop·small·win | changed stop·small·win | of 100 firings on stops | Δ Σ %: stop small win | pp a month all (2025 / 2026) | errors")
    out = {}
    for r in RULES:
        x = res[r]
        n = sum(x["fires"].values())
        tot = sum(x["d"].values())
        out[r] = dict(fires=dict(x["fires"]), changed=dict(x["changed"]), d=dict(x["d"]), dy=dict(x["dy"]), err=x["err"])
        print(f"{r} | {x['fires']['stop']}·{x['fires']['small']}·{x['fires']['win']} | {x['changed']['stop']}·{x['changed']['small']}·{x['changed']['win']} | {100 * x['fires']['stop'] / n if n else 0:.1f} | "
              f"{x['d']['stop']:+.2f} {x['d']['small']:+.2f} {x['d']['win']:+.2f} | {tot / months:+.2f} ({x['dy']['2025'] / (DAYS['2025'] / MON):+.2f} / {x['dy']['2026'] / (DAYS['2026'] / MON):+.2f}) | {x['err']}")
    json.dump(out, open(outp, "w"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
