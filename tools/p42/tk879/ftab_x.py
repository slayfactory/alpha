#!/usr/bin/env python3
"""TK-879: skip flags ra4 / s0004 for the engine candidate table (`breakout tick --ftab`), added to an existing TK-867 ftab (keeps its columns).

  python3 ftab_x.py <ftab in.csv> <T0 yyyy-mm-dd of the window> <ftab out.csv>        (srv, venv python with numpy / numba / pandas; reads tape.py of TK-864 and the tick store through ftab_h.py of TK-874)

One row per candidate (sym, sig_ms relative to the window T0 = P42_T0). abs = T0 ms + sig_ms. Everything causal: only prints with t < abs signal ms.
  ret15x = 100 * (p_last / p_15min_ago - 1), p_last = the last print before the signal, p_15min_ago = the first print at or after sig - 15 min (the TK-874 `ret15`, same code path).
  ra4    = 1 if ret15x <= -4 (the approach filter `ra=4`, TK-817: the price fell 4 % or more in the 15 minutes before the signal; 1 = skip); empty if no print in the 24 h (the engine lets the candidate pass).
  s0004  = 1 if the signal hour GMT+4 (UTC + 4 h) is 00..03 (the session 00-04 GMT+4; 1 = skip); always defined.
"""
import csv
import datetime as dt
import sys

import numpy as np

sys.path.insert(0, "/data/tk874/code")
import ftab_h as H  # noqa: E402  (imports tape.py of TK-864 and patches the bot tree reader)

TP, DAY, HOUR = H.TP, H.DAY, H.HOUR
MIN = 60_000
NEW = ["ret15x", "ra4", "s0004"]
RA = -4.0


def ret15(tape, sig):
    t, p, _q, _bm = tape.span(sig - DAY, sig - 1)
    if len(t) == 0:
        return None
    k = int(np.searchsorted(t, sig - 15 * MIN, "left"))
    if k >= len(t):
        return None
    return (p[-1] / p[k] - 1) * 100


def main(fin, t0, fout):
    base = int(dt.datetime.strptime(t0, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    rows = list(csv.DictReader(open(fin)))
    cols = list(rows[0].keys())
    by = {}
    for i, r in enumerate(rows):
        by.setdefault(r["sym"], []).append(i)
    out = [None] * len(rows)
    undefined = 0
    for sym, idx in by.items():
        tape = TP.Tape(sym, keep=4)
        for i in idx:
            sig = base + int(rows[i]["sig_ms"])
            v = ret15(tape, sig)
            o = {"ret15x": "", "ra4": "", "s0004": str(int(((sig + 4 * HOUR) // HOUR) % 24 < 4))}
            if v is None:
                undefined += 1
            else:
                o["ret15x"] = f"{v:.10g}"
                o["ra4"] = str(int(v <= RA))
            out[i] = o
    with open(fout, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(cols + NEW)
        for r, o in zip(rows, out):
            w.writerow([r[c] for c in cols] + [o[c] for c in NEW])
    sys.stderr.write(f"ftab_x: {len(rows)} candidates, ra4 = 1: {sum(o['ra4'] == '1' for o in out)}, s0004 = 1: {sum(o['s0004'] == '1' for o in out)}, ret15 undefined: {undefined} -> {fout}\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
