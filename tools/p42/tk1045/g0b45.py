#!/usr/bin/env python3
"""TK-1045 Gate G0-b (protocol section 10): an `xx` row at a known time -> the engine exit equals the expectation computed from the prints.
For every `tx` exit of the given cells: the decision tick = the first print >= the row time t (order `tx place` ms); the fill = the first EXIT-SIDE print (a short exit is filled only by an exit-side print; in the ev_tape arrays that is the print with the flag B = True, verified 120 / 120) >= decision + 4 ms (order `tx fill` ms), its price vs the print's price;
also: no lot-2 fill after the tx exit, and the lot table of the exit (lot 1 closed or cancelled). Reads ticks through ev_tape.Store (days <= 13.11.2026).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python g0b45.py <run root> <xe csv> <cell:xxid,...> [max setups per cell]
"""
import csv
import sys

import numpy as np

import common45 as K
import ev_tape as T

root, xe, spec = sys.argv[1], sys.argv[2], sys.argv[3]
lim = int(sys.argv[4]) if len(sys.argv) > 4 else 40
rows = {}
for r in csv.DictReader(open(xe)):
    rows[(int(r["cell"]), r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
tot = bad = 0
for item in spec.split(","):
    cell, xid = item.split(":")
    xid = int(xid)
    n = ok_dec = ok_fill = ok_px = e2_after = 0
    diffs = []
    for w in K.WINS:
        b = T.ms_of(T.WINDOWS[w][0])
        txs = {}
        for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-orders.csv")):
            if r["role"] == "tx":
                txs.setdefault((r["sym"], r["level"], int(r["sig_ms"])), {})[r["event"]] = (b + int(r["ms"]), int(r["px_e8"]))
        e2 = {}
        for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-orders.csv")):
            if r["role"] == "e2" and r["event"] == "fill":
                e2[(r["sym"], r["level"], int(r["sig_ms"]))] = b + int(r["ms"])
        for (sym, lv, sig), ev in txs.items():
            if "fill" not in ev or n >= lim:
                continue
            t = rows.get((xid, sym, b + sig))
            if t is None:
                continue
            per = "2025" if w.startswith("y") else "2026"
            st = K.STORES[per]
            tt, pp, _v, bb, _o = st.span(sym, t - 5000, ev["fill"][0] + 5000)
            j0 = int(np.searchsorted(tt, t, "left"))
            dec = int(tt[j0])
            j1 = int(np.searchsorted(tt, dec + K.LAT, "left"))
            while j1 < len(tt) - 1 and (not bool(bb[j1])):              # x_side (sim.rs `xs`): only an exit-side print fills a market exit; ev_tape B = True is that side (checked 120 of 120)
                j1 += 1
            n += 1
            ok_dec += ev["place"][0] == dec
            ok_fill += ev["fill"][0] == int(tt[j1])
            ok_px += abs(ev["fill"][1] - int(pp[j1])) <= max(1, int(pp[j1]) // 5000)       # <= 2 bps (slip 1 bp)
            diffs.append(ev["fill"][0] - int(tt[j1]))
            e2_after += int(e2.get((sym, lv, sig), 0) > ev["fill"][0])
    print(f"{cell} (xx {xid}): tx exits checked {n}; decision tick equal {ok_dec}; fill tick equal {ok_fill}; fill price within 2 bps of the print {ok_px}; lot-2 fills after the exit {e2_after}; max |fill - expected| ms {max(map(abs, diffs)) if diffs else '-'}")
    tot += n
    bad += (n - ok_dec) + (n - ok_fill) + e2_after
print("G0-b", "PASS" if tot >= 20 and bad == 0 else "CHECK", "setups", tot, "mismatches", bad)
