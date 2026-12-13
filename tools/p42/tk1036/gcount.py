#!/usr/bin/env python3
"""TK-1036 gate G-count (protocol section 5): the model's fills against the counts of section 1.2 (268 at d 0.3 %, 104 at d 0, W 15, R pool of TK-1029) and the reasons of the gap.
For every setup of the scan with a break (D 1 %): the model fill (maker, strictly above) at d 30 / 0 bp, W 15; fill time against the TK-1029 event: `t_in` (first print >= L x 0.997 after the break) and `t_leave` (the end of the first bounce: the 0.3 % turn / the 0.5 % break-up).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python gcount.py <retests.csv>
"""
import csv
import sys

import numpy as np

import collect as C
import model as M

rows = list(csv.DictReader(open(sys.argv[1])))
cnt = {}
for r in rows:
    if not r["t_break"]:
        continue
    per, ent, ext, L8 = r["period"], int(r["ent"]), int(r["ext"]), int(r["level_e8"])
    t, p, _v, bf, okd = C.STORES[per].span(r["sym"], ent, ent + 27 * 3_600_000)
    if len(t) == 0:
        continue
    br = M.break_of(t, p, ent, L8, 100)
    if br is None:
        continue
    tb = int(t[br[0]])
    t_in = int(r["t_in"]) if r["t_in"] else 0
    t_leave = int(r["t_leave"]) if r["t_leave"] else 0
    for d in (30, 0):
        f = M.fill_event(t, p, tb, L8, d, 15, "maker")
        k = f"d{d}"
        c = cnt.setdefault(k, dict(csv_pool_lag15=0, model_fill_any=0, fill_R=0, fill_R_in_csv_pool=0, fill_R_not_in_csv_pool=0, csv_pool_no_fill=0, fill_first_event=0, fill_after_first_event=0, fill_before_exit=0))
        in_pool = bool(t_in) and t_in >= ext and t_in - tb <= 900_000
        c["csv_pool_lag15"] += int(in_pool)
        if f is None:
            c["csv_pool_no_fill"] += int(in_pool)
            continue
        tf = int(t[f[0]])
        c["model_fill_any"] += 1
        if tf < ext:
            c["fill_before_exit"] += 1
            continue
        c["fill_R"] += 1
        c["fill_R_in_csv_pool" if in_pool else "fill_R_not_in_csv_pool"] += 1
        if t_leave:
            c["fill_first_event" if tf <= t_leave else "fill_after_first_event"] += 1
for k, v in cnt.items():
    print(k, v)
