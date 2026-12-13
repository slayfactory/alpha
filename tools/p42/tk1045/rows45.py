#!/usr/bin/env python3
"""TK-1045 light cell reader: the same rows as `ev_tape.load_cell` + `tk1024/lib.rows` (owned entry days, entries <= 13.11.2026, money = engine net x 5, first-come flag `fc`), but from
`short-trades.csv` only (no orders / setup files), so a null batch run without `--keep-orders` can be read; equality with the full reader is a gate (`check_equal`).

  PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1024/code:/data/tk1045/code python -c "import rows45"
"""
import csv
import os

import ev_tape as T

LAST_DAY = "2026-11-13"
WINS = ("y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc")


def light_rows(root, cell, fc_only=True):
    out = []
    for w in WINS:
        t0, lo, hi = T.WINDOWS[w]
        b = T.ms_of(t0)
        p = f"{root}/{w}/{cell}/short-trades.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, encoding="utf-8")):
            ent = b + int(r["entry_ms"])
            d = T.day_str(ent)
            if not (lo <= d <= hi):
                continue
            pnl = float(r["net"]) * 5
            out.append(dict(w=w, sym=r["sym"], level=int(r["level"]), sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d, mo=d[:7], period=T.period_of(w),
                            kind=r["kind"], pnl=pnl, ent_px=int(r["entry_px_e8"])))
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    for r in out:
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy = r["ext"]
    return [r for r in out if r["day"] <= LAST_DAY and (r["fc"] or not fc_only)]


def check_equal(root, cell):
    """light rows == lib.rows (first-come, <= 13.11) on key, entry, exit, kind, pnl."""
    import lib as L
    a = light_rows(root, cell)
    b = L.rows(root, cell)
    f = lambda rr: [(r["w"], r["sym"], r["level"], r["sig"], r["ent"], r["ext"], r["kind"], round(r["pnl"], 9)) for r in rr]   # noqa: E731
    return f(a) == f(b), len(a), len(b)
