#!/usr/bin/env python3
"""TK-833 (PS-1130 item 2): why a 1-2 ms shift of the entry arrival (lat 4 -> 3, 4 -> 2) replaces trades of R2.

Each trade present on one side only gets one cause:
  reject:<why>   the signal is in short-entryrej.csv of the side without the trade (entry check at signal + lat: beyond / zone / stale)
  cascade        the signal is in neither rejection log - the portfolio did not admit it (consumed / busy / pause / cap) after an earlier changed trade
For `reject` causes the tape (tick store, read only) gives the deciding seller prints of both latencies: the entry proxy is the last seller print with
time <= signal + lat not older than 5 ms (entry.rs:183-213); `new_print` = a seller print inside the shifted milliseconds (signal + lat_var, signal + 4].
Writes table `ms1` into /data/p42-tk833/tk833.sqlite; prints counts and sums, portfolio rejection counters of meta.json.
"""
import json
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L  # noqa: E402
import replica as R  # noqa: E402

KEY = ["win", "sym", "sig_ms"]
BASE = ("/data/p42-tk822/base", "r2")
VARS = {"l3": (("/data/p42-tk833/run", "l3"), 3), "l2": (("/data/p42-tk833/run", "l2"), 2)}


def rej(root, var):
    fr = []
    for w in L.WIN:
        d = pd.read_csv(f"{root}/{w}/{var}/short-entryrej.csv")
        d["win"] = w
        fr.append(d)
    d = pd.concat(fr, ignore_index=True)
    return {(r.win, r.sym, int(r.sig_ms)): r.why for r in d.itertuples()}


def meta(root, var):
    tot = np.zeros(6, int)
    for w in L.WIN:
        tot += np.array(json.load(open(f"{root}/{w}/{var}/meta.json"))["short"]["rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]"])
    return tot


def proxy(t, px, bm, t_abs):
    r = R.last_seller(t, px, bm, t_abs)
    return (int(t[r[1]]), r[0]) if r else (None, None)


def main():
    bt = L.load_trades(*BASE)
    bt["usd"] = bt.net * L.MULT
    brej = rej(*BASE)
    tapes = R.Tapes()
    rows = []
    for tag, (src, lat) in VARS.items():
        vt = L.load_trades(*src)
        vt["usd"] = vt.net * L.MULT
        vrej = rej(*src)
        j = bt[KEY + ["usd", "period", "sig_ms_ep", "entry_ms"]].merge(vt[KEY + ["usd", "period", "sig_ms_ep", "entry_ms"]], on=KEY, how="outer", suffixes=("_b", "_v"), indicator="mrg")
        for r in j[j.mrg != "both"].itertuples():
            lost = r.mrg == "left_only"
            k = (r.win, r.sym, int(r.sig_ms))
            why = (vrej if lost else brej).get(k)
            sig = int(r.sig_ms_ep_b if lost else r.sig_ms_ep_v)
            row = {"var": tag, "side": "lost" if lost else "new", "win": r.win, "sym": r.sym, "sig_ms": int(r.sig_ms), "period": r.period_b if lost else r.period_v,
                   "usd": float(r.usd_b if lost else r.usd_v), "cause": f"reject:{why}" if why else "cascade"}
            if why:
                t, px, q, bm = tapes.span(r.sym, sig - 10, sig + 10)
                tv, pv = proxy(t, px, bm, sig + lat)
                t4, p4 = proxy(t, px, bm, sig + 4)
                s = bm & (t > sig + lat) & (t <= sig + 4)
                row.update({"proxy_var_dt": None if tv is None else tv - sig, "proxy_var_px": pv, "proxy_base_dt": None if t4 is None else t4 - sig, "proxy_base_px": p4,
                            "new_seller_prints": int(s.sum()), "same_proxy": bool(tv == t4 and pv == p4)})
            rows.append(row)
        print(f"== {tag}: portfolio rejections [consumed,busy,coin_pause,global_pause,cap,no_outcome] base {meta(*BASE).tolist()} var {meta(*src).tolist()}")
        com = j[j.mrg == "both"]
        ch = com[(com.usd_b - com.usd_v).abs() > 1e-9]
        print(f"   common {len(com)}; with changed P&L {len(ch)} (sum of delta {float((ch.usd_v - ch.usd_b).sum()):+.2f} $); with changed entry ms beyond the shift {int((com.entry_ms_b - com.entry_ms_v != 4 - lat).sum())}")
    df = pd.DataFrame(rows)
    con = sqlite3.connect("/data/p42-tk833/tk833.sqlite")
    df.to_sql("ms1", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    pd.set_option("display.max_rows", 300)
    print(df.groupby(["var", "period", "side", "cause"]).usd.agg(["size", "sum"]).round(2).to_string())
    d = df[df.cause != "cascade"]
    print(d.groupby(["var", "period", "side", "cause", "same_proxy"]).agg(n=("usd", "size"), new_prints=("new_seller_prints", lambda s: int((s > 0).sum()))).to_string())
    print(d[d.period == "A"][["var", "side", "sym", "cause", "proxy_var_dt", "proxy_base_dt", "proxy_var_px", "proxy_base_px", "new_seller_prints", "usd"]].round(2).to_string(index=False))


if __name__ == "__main__":
    main()
