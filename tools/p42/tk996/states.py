#!/usr/bin/env python3
"""TK-996: the second population (coordinator addition, TK-995 probe): the STATE «open N s, never went 10 bps our way, level not touched» (N = 60 / 300), counted on the stored trades + the stored 1-s tape (no book here).

  TK991_TICKFIX=/data/tk991/entry_sec.json python3 states.py <p3 run> <tape dir> <out.json>        (srv; /data/tk991/code on the path)
Reference (coordinator, TK-995 probe): at 60 s 182 trades = 84 wins · 60 small minuses · 38 stops; 38 of 42 stops never go 10 bps our way over their life.
State moment tau_S = the END of the 1-s bar that holds fill + N s = (b0 + ke + N + 1) x 1000 ms (no price after it is used); all of:
  open at tau_S (exit ms > tau_S) · every 1-s close of bars ke + 1 .. ke + N >= entry x (1 - 10 bps) · every 1-s low > L (level untouched) · the close of bar ke + N >= entry («not in profit»: the price is not under our fill).
Output rows carry id, sym, cl, part, mo, L, fill_ms, fire_ms = tau_S (the book / flow condition is evaluated at tau_S like at a fire), ext_ms, day.
"""
from __future__ import annotations

import collections
import datetime as dt
import json
import sys

sys.path.insert(0, "/data/tk991/code")
import lib as K  # noqa: E402


def in_state(t, n: int) -> bool:
    ke, ent, px = t.ke, t.ent_px / 1e8, t.px
    tau = (t.b0 + ke + n + 1) * 1000
    if t.ext <= tau or ke + n >= len(px["last"]):
        return False
    a, b = ke + 1, ke + n + 1                       # bars ke + 1 .. ke + n
    if (px["last"][a:b] < ent * 0.999).any():
        return False
    if (px["lo"][a:b] <= t.L).any():
        return False
    return bool(px["last"][ke + n] >= ent)


def main(root: str, tape: str, outp: str):
    T = K.load_trades(root, tape)
    out = {}
    for n in (60, 300):
        rows = []
        for t in T:
            if in_state(t, n):
                fill = int(t.ent)
                rows.append(dict(id=t.id, sym=t.sym, cl=t.cl, mo=t.mo, part=t.period, line=t.line, L=t.L, fill_ms=fill, fire_ms=int((t.b0 + t.ke + n + 1) * 1000), ext_ms=int(t.ext),
                                 day=dt.datetime.fromtimestamp(fill / 1000, dt.timezone.utc).strftime("%Y-%m-%d")))
        c = collections.Counter(r["cl"] for r in rows)
        cy = {y: collections.Counter(r["cl"] for r in rows if r["part"] == y) for y in ("2025", "2026")}
        print(f"S{n}: {len(rows)} = {c['win']} wins · {c['small']} small · {c['stop']} stops (stops of 100 {100 * c['stop'] / len(rows):.1f}); 2025 {dict(cy['2025'])} 2026 {dict(cy['2026'])}")
        out[f"S{n}"] = rows
    json.dump(out, open(outp, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:4])
