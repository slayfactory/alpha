#!/usr/bin/env python3
"""TK-822 T3 (PS-1117): funding of the R2 trades recomputed from the raw funding.csv of the window (not through the .b42 cache).

Threshold 1: |sum of my funding - sum of the engine `funding` column| <= 0.01 $ on the 500 $ notional, per period.
Threshold 2 (source completeness): trades that hold a position over a 00 / 08 / 16 UTC grid moment while the coin's funding.csv
has no row within +-1 min of it (or the file starts later than the first owned entry day of the window). The $ effect is a MODEL:
rate of the nearest row of the same coin (m_near) and the mean rate of the coin's file (m_mean), mark / entry = 1.
Writes tables t3_funding (per period) and t3_missing (per trade x grid moment) into /data/p42-tk822/tk822.sqlite.
"""
import os
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
import lib822 as L
import lots as LT

DB = "/data/p42-tk822/tk822.sqlite"
BASE = "/data/p42-tk822/base"
KL = "/data/p42-tk621"
MIN = 60_000
H8 = 8 * 3_600_000


def load_base_orders():
    fr = []
    for w in L.WIN:
        df = pd.read_csv(f"{BASE}/{w}/r2/short-orders.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    return pd.concat(fr, ignore_index=True)


def funding_file(w, sym, cache={}):
    k = (w, sym)
    if k not in cache:
        p = f"{KL}/{w}/klines/{sym}/funding.csv"
        if os.path.exists(p):
            df = pd.read_csv(p)
            cache[k] = (df.funding_time.values.astype("int64"), df.funding_rate.values.astype(float), df.mark_price.values.astype(float))
        else:
            cache[k] = None
    return cache[k]


def rem_at(lots, ms):
    """Open size (micro-$ of entry notional) per lot at time ms: lot entered strictly before, legs strictly before closed."""
    out = []
    for lt in lots:
        if lt["entry_abs"] < ms:
            r = lt["size_u"] - sum(u for (lm, _, u, _) in lt["legs"] if lm < ms)
            if r > 0:
                out.append((r, lt["e"]))
    return out


def main():
    trades = L.load_trades(BASE)
    lots = LT.build_lots(trades, load_base_orders(), LT.load_setup(BASE))
    by = {}
    for lt in lots:
        by.setdefault((lt["win"], lt["sym"], lt["sig_ms"]), []).append(lt)
    rows, miss = [], []
    for tr in trades.itertuples():
        k = (tr.win, tr.sym, tr.sig_ms)
        ll = by[k]
        ent, ext = int(tr.entry_ms_ep), int(tr.exit_ms_ep)
        ff = funding_file(tr.win, tr.sym)
        mine = 0.0
        n_pay = 0
        if ff is not None:
            ft, fr_, fm = ff
            for t, r, m in zip(ft, fr_, fm):
                fms = (int(t) // MIN) * MIN
                if not (ent < fms < ext):
                    continue
                for rem, e in rem_at(ll, fms):
                    mine += r * (rem / 1e6) * (m * 1e8 / e)
                n_pay += 1
        rows.append((tr.win, tr.sym, tr.sig_ms, tr.period, float(tr.funding), mine, n_pay, ent, ext))
        # grid moments 00 / 08 / 16 UTC held over
        g = (ent // H8 + 1) * H8
        w0 = pd.Timestamp(L.WIN[tr.win][1]).value // 1_000_000
        while g < ext:
            has = ff is not None and bool(np.any(np.abs(ff[0] - g) <= MIN))
            late = ff is None or int(ff[0].min()) > w0 + 86_400_000 - 1
            if not has or late:
                rem = sum(r for r, _ in rem_at(ll, g)) / 1e6
                if ff is not None and len(ff[0]):
                    i = int(np.argmin(np.abs(ff[0] - g)))
                    near, mean, gap_d = float(ff[1][i]), float(ff[1].mean()), abs(int(ff[0][i]) - g) / 86_400_000
                else:
                    near, mean, gap_d = 0.0, 0.0, float("nan")
                miss.append((tr.win, tr.sym, tr.sig_ms, tr.period, g, int(has), int(late), int(ff is None), rem, near * rem, mean * rem, gap_d))
            g += H8
    t = pd.DataFrame(rows, columns=["win", "sym", "sig_ms", "period", "fund_engine", "fund_mine", "n_pay", "entry_abs", "exit_abs"])
    m = pd.DataFrame(miss, columns=["win", "sym", "sig_ms", "period", "grid_abs", "has_row", "file_late", "no_file", "rem_usd500", "m_near", "m_mean", "near_gap_d"])
    out = []
    for p in L.PERIODS:
        x, y = t[t.period == p], m[m.period == p]
        yy = y[y.has_row == 0]
        out.append({
            "period": p, "trades": len(x), "fund_engine_500": x.fund_engine.sum(), "fund_mine_500": x.fund_mine.sum(), "abs_diff_500": abs(x.fund_engine.sum() - x.fund_mine.sum()),
            "max_trade_diff_500": (x.fund_engine - x.fund_mine).abs().max(), "trades_paid": int((x.n_pay > 0).sum()),
            "trades_over_grid": int(len(set(map(tuple, pd.concat([y[["win", "sym", "sig_ms"]], x[x.n_pay > 0][["win", "sym", "sig_ms"]]]).values)))),
            "trades_missing_row": int(len(set(map(tuple, yy[["win", "sym", "sig_ms"]].values)))), "moments_missing_row": len(yy),
            "trades_file_late": int(len(set(map(tuple, y[y.file_late == 1][["win", "sym", "sig_ms"]].values)))), "no_file_moments": int(y.no_file.sum()),
            "model_near_usd1500": yy.m_near.sum() * L.MULT, "model_mean_usd1500": yy.m_mean.sum() * L.MULT,
            "model_abs_near_usd1500": yy.m_near.abs().sum() * L.MULT, "near_gap_d_median": yy.near_gap_d.median() if len(yy) else float("nan"),
            "rem_usd1500_over_missing": yy.rem_usd500.sum() * L.MULT,
        })
    s = pd.DataFrame(out)
    con = sqlite3.connect(DB)
    s.to_sql("t3_funding", con, if_exists="replace", index=False)
    m.to_sql("t3_missing", con, if_exists="replace", index=False)
    t.to_sql("t3_trades", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 40)
    print(s.round(4).T.to_string())
    # coverage of the source: first / last row per window over all coins of the trades
    for w in L.WIN:
        fs = [funding_file(w, sym) for sym in trades[trades.win == w].sym.unique()]
        fs = [f for f in fs if f is not None and len(f[0])]
        if fs:
            a, b = min(int(f[0].min()) for f in fs), max(int(f[0].max()) for f in fs)
            late = sum(int(f[0].min()) > pd.Timestamp(L.WIN[w][1]).value // 1_000_000 for f in fs)
            print(w, "owned from", L.WIN[w][1], "to", L.WIN[w][2], "| funding rows from", pd.Timestamp(a, unit="ms"), "to", pd.Timestamp(b, unit="ms"), "| coins", len(fs), "first row after first owned day:", late)
    # funding interval of the files (share of rows off the 8 h grid)
    off = tot = 0
    for (w, sym), f in list(funding_file.__defaults__[0].items()):
        if f is None:
            continue
        tot += len(f[0])
        off += int(np.sum(((f[0] // MIN * MIN) % H8) != 0))
    print("funding rows read", tot, "off the 8 h grid", off)


if __name__ == "__main__":
    main()
