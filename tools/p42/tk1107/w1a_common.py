#!/usr/bin/env python3
"""TK-1107 Wave 1 executor 1A: shared reader pieces (stored rows only; no engine, no `--store-verify`).

Reuses the TK-1055 / TK-1053 / TK-1036 readers (lib55, lib53, rows45, ev_tape); nothing of their logic is copied.
  srv: PP=/data/tk1107/code:/data/tk1055/code:/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1055/r/tk1024code:/data/tk1055/r/tk985code-s1b-a3
       PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_*.py

Money = % of the deposit (position = deposit, no leverage, $500; pp = pnl / 25); a month bucket sums the keys that ENTERED in it.
Class of a row (ev_tape.load_cell): stop = kind stop; win = pnl > 0; small minus = the rest. Unseen = the 27 days 14.11–10.12.2026 (seen, used up; no cut may be chosen on them).
"""
import csv
import os

import numpy as np

import ev_tape as T
import lib as L
import lib53 as Z
import lib55 as Q

ROOT55 = "/data/tk1055/run/chain/all"
BASE = "x_e25_cn"
LAST_SEEN = "2026-11-13"
UNSEEN_LO, UNSEEN_HI = "2026-11-14", "2026-12-10"
MON = {"2025": 5.0, "2026": 11.0}
M16 = 16.0
OUT = os.environ.get("W1A_OUT", "/data/tk1107/out")


def cl_of(kind, pnl):
    return "stop" if kind == "stop" else "win" if pnl > 0 else "small"


def months_of(keys_mo):
    return sorted(set(keys_mo))


def base_keys(root=ROOT55):
    """(base_all rows with fc, base first-come 615 list)."""
    base_all = Z.all_rows(root, BASE)
    return base_all, Z.reading_a(base_all)


def cell_delta(root, cell, base_all, base):
    """{skey: Δ pp} of the A-pre reading (a base key the cell lost counts Δ = - base), and {skey: cell row or None}."""
    rows, lost, _ov = Z.reading_apre(Z.all_rows(root, cell), base_all)
    cm = {L.skey(r): r for r in rows}
    d = Q.pair_d(rows, base)
    return d, cm


def unseen_rows(cell=BASE, mix="/data/tk1036/unseen/mix"):
    """first-come rows of the cell on the 27 days (entry days 14.11–10.12) via ev_tape.load_cell on the n1 + fwd windows (as tools/p42/tk1036/unseen36.py)."""
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    rr = T.load_cell(mix, cell, windows=("n1", "fwd"))
    return [r for r in rr if UNSEEN_LO <= r["day"] <= UNSEEN_HI and r["fc"]]


def bucket_of(mo):
    return mo


def md_row(cells):
    return "| " + " | ".join(str(c) for c in cells) + " |"


def md_table(head, rows):
    out = [md_row(head), "|" + "---|" * len(head)]
    out += [md_row(r) for r in rows]
    return "\n".join(out)


def f2(x, w=2):
    return "nc" if x is None or x != x else f"{x:+.{w}f}"


def month_table(delta_by_key, mo_of, cls_base, cls_cell=None, extra=None, label="Δ"):
    """by-month table of paired Δ pp: per month n keys changed (|Δ| > 1e-9), Σ Δ pp, split by the BASE class of the key (stop / small minus / win) with n and Σ; then 2025 / 2026 / pooled
    (pp a month = Σ / 5, / 11, / 16). Returns (rows, summary dict)."""
    ms = sorted(set(mo_of[k] for k in delta_by_key))
    rows = []
    tot = {"2025": 0.0, "2026": 0.0}
    for m in ms:
        ks = [k for k in delta_by_key if mo_of[k] == m]
        ch = [k for k in ks if abs(delta_by_key[k]) > 1e-9]
        s = sum(delta_by_key[k] for k in ks)
        tot["2025" if m < "2026" else "2026"] += s
        cells = [m, len(ks), len(ch), f2(s)]
        for c in ("stop", "small", "win"):
            kk = [k for k in ch if cls_base[k] == c]
            cells += [len(kk), f2(sum(delta_by_key[k] for k in kk))]
        rows.append(cells)
    return rows, tot


def yr_sum(d, mo_of):
    t = {"2025": 0.0, "2026": 0.0}
    for k, v in d.items():
        t["2025" if mo_of[k] < "2026" else "2026"] += v
    return t


def pp_month(tot):
    """{2025: Σ/5, 2026: Σ/11, pooled: Σ/16}."""
    return {"2025": tot["2025"] / MON["2025"], "2026": tot["2026"] / MON["2026"], "pooled": (tot["2025"] + tot["2026"]) / M16}


def lot2_flags(root, cell, windows=None):
    """{(w, sym, level, sig): 1 if the second lot filled else 0} from short-lots.csv of the cell (the far part of fp % of each lot is 0.05 of the deposit with one lot, 0.10 with two: measured, TK-1107 1A)."""
    out = {}
    for w in (windows or list(T.WINDOWS)):
        t0 = T.WINDOWS[w][0]
        b = T.ms_of(t0)
        p = f"{root}/{w}/{cell}/short-lots.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, encoding="utf-8")):
            out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = int(r["lot2"])
    return out


def lot2_details(root, cell, windows=None):
    """{(w, sym, level, sig): (lot2 flag, absolute ms of the second lot's fill or 0, its fill price e8 or 0)} from short-lots.csv (entry2_ms is relative to the window start like sig_ms)."""
    out = {}
    for w in (windows or list(T.WINDOWS)):
        b = T.ms_of(T.WINDOWS[w][0])
        p = f"{root}/{w}/{cell}/short-lots.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, encoding="utf-8")):
            f = int(r["lot2"])
            out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = (f, b + int(r["entry2_ms"]) if f and r["entry2_ms"] else 0, int(r["entry2_px_e8"]) if f and r["entry2_px_e8"] else 0)
    return out
