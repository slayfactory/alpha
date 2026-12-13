#!/usr/bin/env python3
"""TK-1053 shared reader pieces (one reader for the cells, the null draws and the tables; reuses tools/p42/tk1024/lib.py, tk1045/rows45.py, tk1045/read45.py).

Rows = `rows45.light_rows` (entries <= 13.11.2026, `pnl` = engine net x 5, % of the deposit = pnl / 25 at position = deposit, `fc` = the cell's OWN first-come flag).
  Reading A  = the cell's own first-come (one place, the far part holds it for its whole life): the label of record (В-274).
  Reading B  = the place is released at the BASE trade's exit (same key in the base cell): a MODEL of a parallel sleeve, gross exposure <= 1 + 3 x fp / 100: a LEVERAGE row, information only.
  A-pre      = the cells whose far part is closed when the next first-come base trade enters: the set is the base's own 615 keys (the cell rows with those keys; a base key the engine did not
               produce is `lost`), no leverage; read as reading A. The strict first-come rule is not applied (the far exit sits 4 ms .. seconds after the next entry by construction); the overlap is printed.
  per-touch  = mean over the touched setups (base first-come keys with a take touch and a cell row) of (cell net - base net) / (fp / 100): % of the far notional, printed in bps.

  srv: PYTHONPATH=/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python -c "import lib53"
"""
import numpy as np

import lib as L
import rows45 as W

CAP = 24 * 3_600_000


def key(r):
    return L.skey(r)


def all_rows(root, cell):
    return W.light_rows(root, cell, fc_only=False)


def reading_a(allr):
    return [r for r in allr if r["fc"]]


def reading_b(allr, base_all):
    bext = {key(r): r["ext"] for r in base_all}
    out, busy = [], -1
    for r in sorted(allr, key=lambda r: (r["ent"], r["sym"])):
        if r["ent"] >= busy:
            out.append(r)
            busy = bext.get(key(r), r["ext"])
    return out


def reading_apre(allr, base_all):
    """(rows, lost keys, overlap list ms): the base's first-come keys that the cell has; `overlap` = cell exit minus the NEXT first-come base entry (positive = the far exit lies after it)."""
    bfc = sorted((r for r in base_all if r["fc"]), key=lambda r: r["ent"])
    ents = [r["ent"] for r in bfc]
    cell = {key(r): r for r in allr}
    rows, lost, ov = [], [], []
    for i, b in enumerate(bfc):
        c = cell.get(key(b))
        if c is None:
            lost.append(key(b))
            continue
        rows.append(c)
        if i + 1 < len(bfc) and c["ext"] > ents[i + 1]:
            ov.append(c["ext"] - ents[i + 1])
    return sorted(rows, key=lambda r: (r["ent"], r["sym"])), lost, ov


def per_touch(cell_all, base_all, touched, fp):
    """{year: [bps of far notional per touched setup]}; touched = set of (sym, sig)."""
    bfc = {(r["sym"], r["sig"]): r for r in base_all if r["fc"]}
    out = {"2025": [], "2026": []}
    for r in cell_all:
        k = (r["sym"], r["sig"])
        b = bfc.get(k)
        if b is None or k not in touched:
            continue
        out[r["period"]].append((r["pnl"] - b["pnl"]) / 25.0 / (fp / 100.0) * 100.0)
    return out


def dd_pair(rr, base, per):
    return L.pp(rr, per) - L.pp(base, per)
