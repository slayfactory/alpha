#!/usr/bin/env python3
"""TK-835 (PS-1133) step 1: events table = every R2 market exit and every entry of the two compositions with event day in [DAY0, DAY1] (UTC).

Runs on srv (tick store, order logs, TK-833 tables are there). Inputs, all read-only:
  /data/p42-tk833/tk833.sqlite   tables exits / exits_elat (engine-copy exit prices: T0, Tx0, H4, H200, D4, D200)
  /data/p42-tk833/rev/tape_{base,elat}.csv   verifier's per-exit table (trigger threshold `thr_px`, last buyer print of the ms)
  engine order logs of the two runs (base: /data/p42-tk822/base r2 lat 4; elat: /data/p42-tk822/exec elat lat 200) -> entries
  tick store through replica.Tapes (Hb200 = worst of H200 and the last seller print <= trigger + 200 ms)
Output: <out>/events.csv (one row per event; model prices e8 integers). Usage: events.py DAY0 DAY1 OUT_DIR   (days YYYY-MM-DD)

Event time: exit = ms of the trigger print (engine `trig_ms`); entry = ms the entry order was placed (signal), arrival = + lat.
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
sys.path.insert(0, "/data/p42-tk833/code")
import exits as E  # noqa: E402
import lib822 as L  # noqa: E402
import lots as LT  # noqa: E402
import replica as R  # noqa: E402

COMPS = {"base": ("/data/p42-tk822/base", "r2", 4, ""), "elat": ("/data/p42-tk822/exec", "elat", 200, "_elat")}
DB = "/data/p42-tk833/tk833.sqlite"
KEYS = ["win", "sym", "sig_ms", "lot"]


def day_of(ms):
    return pd.Series(pd.to_datetime(ms, unit="ms")).dt.strftime("%Y-%m-%d").to_numpy() if hasattr(ms, "__len__") else pd.to_datetime(ms, unit="ms").strftime("%Y-%m-%d")


def exit_events(comp, d0, d1, tapes):
    import sqlite3

    root, var, lat, tag = COMPS[comp]
    tp = pd.read_csv(f"/data/p42-tk833/rev/tape_{comp}.csv")
    ex = pd.read_sql(f"select * from exits{tag}", sqlite3.connect(DB))
    m = tp.merge(ex[KEYS + ["tx0_px", "tick_e8", "size_u", "e", "rem_usd", "eng_ok"]], on=KEYS, how="left", validate="1:1")
    assert m.tx0_px.notna().all(), "tape csv / exits table keys differ"
    m["day"] = day_of(m.trig_ms)
    m = m[(m.day >= d0) & (m.day <= d1)].copy()
    rows = []
    for r in m.itertuples():
        t, px, q, bm = tapes.span(r.sym, r.trig_ms - 60_000, r.trig_ms + 250)
        hi = int(np.searchsorted(t, r.trig_ms + 200, "right"))
        s = np.flatnonzero(bm[:hi])
        ls = int(px[s[-1]]) if len(s) else 0
        hb200 = max(int(r.lb200_px), ls) if ls else int(r.lb200_px)
        rows.append({"comp": comp, "ev": "exit", "lot": r.lot, "day": r.day, "sym": r.sym, "kind": r.kind, "win": r.win, "sig_ms": r.sig_ms,
                     "trig_ms": int(r.trig_ms), "thr_px": int(r.thr_px), "trig_px": int(r.trig_px), "trig_bm": bool(r.trig_bm), "tick_e8": int(r.tick_e8),
                     "e": int(r.e), "size_usd": r.size_u / 1e6 * L.MULT, "rem_usd": float(r.rem_usd), "k3": int(r.k3),
                     "m_t0": int(r.t0_px), "m_last": int(r.last_ms_px), "m_tx0": int(r.tx0_px), "m_h4": int(r.lb4_px), "m_h200": int(r.lb200_px),
                     "m_hb200": hb200, "m_d4": int(r.d4_px), "m_d200": int(r.d200_px), "m_p0": 0, "engine_ok": bool(r.eng_ok)})
    return rows


def entry_events(comp, d0, d1, tapes):
    root, var, lat, tag = COMPS[comp]
    ew = max(5, lat)
    trades = L.load_trades(root, var)
    orders = E.load_orders(root, var)
    lots = LT.build_lots(trades, orders, LT.load_setup(root, var))
    # entry trigger: lot 0 (e1, market) - the placement ms (= signal); lot 1 (e2, conditional) - the ms its condition fired (fill row aux_ms), arrival = + lat
    pl = orders[(orders.event == "place") & orders.role.isin(["e1", "e2"])].copy()
    pl["abs"] = pl.ms + pl.win.map(L.t0_ms)
    place = {(r.win, r.sym, r.sig_ms, 0 if r.role == "e1" else 1): int(r.abs) for r in pl.itertuples()}
    fl = orders[(orders.event == "fill") & orders.role.isin(["e1", "e2"]) & (orders.aux_ms > 0)].copy()
    fl["abs"] = fl.aux_ms + fl.win.map(L.t0_ms)
    for r in fl.itertuples():
        place[(r.win, r.sym, r.sig_ms, 0 if r.role == "e1" else 1)] = int(r.abs)
    rows = []
    for lt in lots:
        day = day_of(lt["entry_abs"])
        if not (d0 <= day <= d1):
            continue
        sym, ea = lt["sym"], lt["entry_abs"]
        if lt["p0"] is None or lt["lot"] == 1:
            t, px, q, bm = tapes.span(sym, ea - ew - 5, ea)
            ls = R.last_seller(t, px, bm, ea, cap=ew)
            p0 = ls[0] if ls else None
            if p0 is None or p0 - p0 // 10_000 != lt["e"]:
                c = [p for p in range(lt["e"] * 10_000 // 9_999 - 2, lt["e"] * 10_000 // 9_999 + 3) if p - p // 10_000 == lt["e"]]
                p0 = c[0] if c else None
        else:
            p0 = lt["p0"]
        tk = place[(lt["win"], sym, lt["sig_ms"], lt["lot"])]
        rows.append({"comp": comp, "ev": "entry", "lot": lt["lot"], "day": day, "sym": sym, "kind": "entry", "win": lt["win"], "sig_ms": lt["sig_ms"],
                     "trig_ms": int(tk), "arr_ms": int(ea), "thr_px": 0, "trig_px": 0, "trig_bm": False, "tick_e8": int(lt["tick_e8"]), "e": int(lt["e"]),
                     "size_usd": lt["size_u"] / 1e6 * L.MULT, "rem_usd": 0.0, "k3": -1, "m_p0": int(p0) if p0 else 0, "engine_ok": True})
    return rows


def main():
    d0, d1, out = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(out, exist_ok=True)
    tapes = R.Tapes()
    rows = []
    for comp in COMPS:
        rows += exit_events(comp, d0, d1, tapes)
        rows += entry_events(comp, d0, d1, tapes)
    df = pd.DataFrame(rows).fillna(0)
    df.to_csv(f"{out}/events.csv", index=False)
    print(df.groupby(["comp", "ev", "lot"]).size().to_string())
    print("days", df.day.nunique(), "symbols", df.sym.nunique(), "p0 missing", int(((df.ev == "entry") & (df.m_p0 == 0)).sum()))


if __name__ == "__main__":
    main()
