#!/usr/bin/env python3
"""TK-998 critic: what the 10 % stop insured against — the path of the unique tail trades of the 10 % + far take cell AFTER the stop fill (tick store, read only).

  python3 critic_after_stop.py [/data/tk985/p3/run]  ->  stdout      (srv; /data/tk985/code-s1b-a3 on the path; days >= 14.11.2026 are never opened)

Per trade: lot-1 entry, the stop fill, then the highest / lowest price within 1 h / 6 h / 24 h / 72 h after the stop in % of the entry, and when (if) the price came back to the entry.
"""
from __future__ import annotations

import sys

import numpy as np

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk985/p3/run"
H = 3_600_000


def main():
    store = T.Store(T.ROOT25, T.ROOT26, keep=5)
    seen = set()
    for cell in ("cn_s10p0_m2", "k5_s10p0_m2"):
        for r in T.load_cell(ROOT, cell):
            k = (r["sym"], r["sig"])
            if not r["fc"] or r["day"] > "2026-11-13" or r["pnl"] / 25.0 >= -2.5 or k in seen:
                continue
            seen.add(k)
            e = [o for o in r["orders"] if o[1] == "e1" and o[2] == "fill"][0][4]
            st = [o for o in r["orders"] if o[1] == "stop" and o[2] == "fill"]
            sp, sms = st[-1][4], st[-1][3]
            tt, pp, _, _, okd = store.span(r["sym"], sms, sms + 72 * H)
            out = [f"{r['sym']} {r['day']} pnl {r['pnl'] / 25.0:+.2f} % lots {len([o for o in r['orders'] if o[1] in ('e1', 'e2') and o[2] == 'fill'])} open {(r['ext'] - r['ent']) / H:.1f} h; stop fill {(sp / e - 1) * 100:+.2f} % of the entry"]
            if len(tt) == 0:
                print(out[0] + " | no ticks after the stop")
                continue
            for h in (1, 6, 24, 72):
                i = int(np.searchsorted(tt, sms + h * H, "left"))
                if i == 0:
                    continue
                seg = pp[:i]
                out.append(f"{h} h: max {(seg.max() / e - 1) * 100:+.1f} min {(seg.min() / e - 1) * 100:+.1f}")
            back = np.flatnonzero(pp <= e)
            out.append(f"back at the entry after {(tt[back[0]] - sms) / H:.1f} h" if len(back) else f"not back at the entry in {(tt[-1] - sms) / H:.0f} h")
            out.append(f"days read {sum(okd.values())} of {len(okd)}")
            print(" | ".join(out))


if __name__ == "__main__":
    main()
