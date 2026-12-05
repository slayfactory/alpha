"""TK-882 shared loader: K0 / K5 trade lists (TK-878 C0 / C5) with the warm-up trades of 12.12-31.12.2025 (m01 T0), the «first / repeat» flags and the per-trade context columns.

Imported by static_b.py and report.py (srv, venv python with numpy / pandas; ROOT = /data/tk878/batch via cells_report argv).
"""
import csv
import datetime as dt
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
sys.path.insert(0, HERE)
import cells_report as C  # noqa: E402  (ROOT from argv[1], default /data/tk878/batch must be passed by the caller)

T = C.T
ROOT = C.ROOT
DAYMS = 86_400_000
CACHE = {w: f"/data/p42-tk621/{w}/cache" for w, *_ in T.WIN}
CACHE["fwd"] = "/data/tk855/bot/cache"
T0 = {w: t0 for w, t0, *_ in T.WIN}
T0["fwd"] = T.FWD_T0


def cell_rows(cell):
    """K list (window rows 01.01-04.12) + the warm-up rows (entry 12.12-31.12.2025 from m01, flagged warm=True)."""
    main = C.load_cell(cell)
    for r in main:
        r["warm"] = False
    warm = C.ld(f"{ROOT}/hist/m01/{cell}", "m01", "2025-12-12", "2025-12-12", "2025-12-31")
    for r in warm:
        r["warm"] = True
    return main, warm


def add_flags(main, warm):
    """first_inf: no earlier trade of this coin in the list (since 12.12.2025); first_30: none within the 30 days before the entry; first_0101: none since 01.01 (the brief's literal definition, descriptive).
    prior_usd / gap_d: the previous trade of the coin (NaN / inf if none)."""
    allr = sorted(warm + main, key=lambda r: r["ent"])
    last, seen0101 = {}, set()
    for r in allr:
        p = last.get(r["sym"])
        r["gap_d"] = (r["ent"] - p["ent"]) / DAYMS if p else float("inf")
        r["prior_usd"] = p["pnl"] if p else float("nan")
        r["first_inf"] = p is None
        r["first_30"] = (p is None) or r["gap_d"] > 30
        r["first_0101"] = r["sym"] not in seen0101 and not r["warm"]
        if not r["warm"]:
            seen0101.add(r["sym"])
        last[r["sym"]] = r
    return main


def ctx_cols(rows):
    """nc24 / natr30 / h3 / qv24 from the TK-878 ftab, m3 / rg3 from the TK-881 ctx, coin age (days since the first 1m bar of the coin in the window cache; f0 = 0 -> censored by the grid start)."""
    ft = C.ftab_rows()
    ctx = {}
    for w in [w for w, *_ in T.WIN] + ["fwd"]:
        for r in csv.DictReader(open(f"/data/tk881/ctx/ctx_{w}.csv")):
            ctx[(w, r["sym"], int(r["sig_ms"]))] = r
    sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
    import dissect as D  # noqa: E402
    for r in rows:
        k = r["key"]
        f, c = ft.get(k, {}), ctx.get(k, {})
        r["nc24"] = num(f.get("nc24"))
        r["qv24"] = num(f.get("qv24"))
        r["h3"] = num(f.get("h3"))
        r["natr30"] = num(c.get("natr30") or f.get("natr30"))
        r["m3"] = num(c.get("m3"))
        try:
            b = D.Bars.get(f"{CACHE[k[0]]}/{k[1]}.b42")
            f0 = int(np.argmax(b.ok))
            s = r["sig"] // 60000
            r["f0"] = f0
            r["age_d"] = (s - f0) / 1440.0
        except Exception:
            r["f0"], r["age_d"] = -1, float("nan")
    return rows


def num(x):
    try:
        v = float(x)
        return v if v == v else float("nan")
    except (TypeError, ValueError):
        return float("nan")
