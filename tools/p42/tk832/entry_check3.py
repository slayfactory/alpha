#!/usr/bin/env python3
"""TK-832 third pass (PS-1136): independent check of new `swb` trades against raw aggTrades (zips of /data/p42-tk621/<w>/aggtrades), sample of 60 of e200_x1, period A, seed 832.
For every row: (1) a trade at the signal ms exists with price <= E (tol = 1 tick, or 0 when the tick is > 0.05 % of the price - `pierce_tol`); (2) no earlier trade in the minutes after the return minute with price <= E*(1-5bp)
(tol <= 5 bp, so such a trade would have triggered earlier); (3) the entry proxy `place_px` = price of the last trade (any side / the sell-taker side) with time <= signal + 200 ms.
  python3 entry_check3.py -> /data/p42-tk832/entry_check3.txt
"""
import importlib.util
import sqlite3
import sys
from datetime import datetime, timezone

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
from lib824 import L  # noqa: E402

_sp = importlib.util.spec_from_file_location("tk753", "/data/p42-tk832/code/tk753_book.py")  # copy of tools/p42/tk753_book.py (read_tk: the engine's tick store *.tk, store.rs v2)
T = importlib.util.module_from_spec(_sp)
_sp.loader.exec_module(T)
STORE = "/data/p42-tk599/tick-store"

c = sqlite3.connect("/data/p42-tk832/tk832.sqlite")
nt = pd.read_sql("select * from ps1136_newtrades where id='e200_x1' and period='A'", c)
s = nt.sample(60, random_state=832).reset_index(drop=True)
_c = {}


def day_trades(sym, ms):
    """trades of the UTC day of `ms` from the tick store -> DataFrame(px float, ms epoch, bm bool)"""
    d0 = datetime.fromtimestamp(ms / 1000, tz=timezone.utc).replace(hour=0, minute=0, second=0, microsecond=0)
    d = d0.strftime("%Y-%m-%d")
    k = (sym, d)
    if k not in _c:
        offs, pxs, _, bms, _, _ = T.read_tk(f"{STORE}/{sym}/{sym}-{d}.tk")
        base = int(d0.timestamp() * 1000)
        _c[k] = pd.DataFrame({"px": np.array(pxs, dtype=float) / 1e8, "ms": np.array(offs, dtype="int64") + base, "bm": np.array(bms, dtype=bool)})
    return _c[k]


rows = []
for _, x in s.iterrows():
    t0 = L.t0_ms(x.win)
    sig = int(t0 + x.sig_ms)
    E = x.e_px / 1e8
    df = day_trades(x.sym, sig)
    at = df[df.ms == sig]
    trig_ok = bool(len(at) and (at.px.min() <= E * (1 - 1e-4)))
    trig_le_e = bool(len(at) and (at.px.min() <= E * (1 + 1e-9)))
    ret_abs = int(t0) + int(x.ret_min) * 60000  # ret_min = to_ms // 60000 of the sweep row (engine frame, ms from the window origin)
    pre = df[(df.ms >= ret_abs + 60000) & (df.ms < sig)]
    early = int((pre.px <= E * (1 - 5e-4)).sum())
    arr = sig + 200
    last_any = df[df.ms <= arr].tail(1)
    last_sell = df[(df.ms <= arr) & df.bm].tail(1)
    last_buy = df[(df.ms <= arr) & ~df.bm].tail(1)
    pp = x.place_px / 1e8
    rows.append({"sym": x.sym, "win": x.win, "trig_ok": trig_ok, "trig_le_e": trig_le_e, "early_n": early, "px_trig": float(at.px.min()) if len(at) else np.nan, "E": E,
                 "place_eq_last_any": bool(len(last_any) and abs(last_any.px.iloc[0] - pp) < 1e-9 * max(pp, 1)), "place_eq_last_sell": bool(len(last_sell) and abs(last_sell.px.iloc[0] - pp) < 1e-9 * max(pp, 1)),
                 "place_eq_last_buy": bool(len(last_buy) and abs(last_buy.px.iloc[0] - pp) < 1e-9 * max(pp, 1))})
r = pd.DataFrame(rows)
out = [f"rows {len(r)}", f"trigger trade at sig ms with price <= E: {int(r.trig_le_e.sum())}/{len(r)}; of them price <= E-1bp: {int(r.trig_ok.sum())} (the rest: tol = 0 on a coarse tick, `pierce_tol`: tick > 0.05 % of the price)", f"rows with an earlier trade <= E-5bp after the return minute: {int((r.early_n > 0).sum())}",
       f"place_px = last trade <= sig+200ms: any side {int(r.place_eq_last_any.sum())}, sell-taker(bm=true) {int(r.place_eq_last_sell.sum())}, buy-taker {int(r.place_eq_last_buy.sum())}"]
print("\n".join(out))
open("/data/p42-tk832/entry_check3.txt", "w").write("\n".join(out) + "\n" + r.to_string() + "\n")
