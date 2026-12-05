#!/usr/bin/env python3
"""TK-871 part A analysis (H3): descriptive МПП/МПУ of the first seconds by outcome class + the static no-progress exit cells.
  /data/tk592/venv/bin/python tk871_an.py <tape_trades.csv> <trades_table.csv> <out dir>

Rule cell = (unit, x, T): at T s after the lot-1 entry, if МПП_T < x (x in NATR30 of TK-863 / engine 1m NATR / fixed %), every lot still open is closed at the tape price
(market buy, 4 ms latency, +1 bp; the takes already filled stay), a lot 2 not yet filled never opens. Base class (win / loss / stop) is the engine outcome of the base trade.
"""
from __future__ import annotations

import datetime as dt
import math
import os
import sys

import numpy as np
import pandas as pd
from scipy.stats import mannwhitneyu

LEV = 5.0
GMT4 = 4 * 3_600_000
DAY = 86_400_000
TS_DESC = [5, 10, 20, 30, 60, 120]
TS_EXIT = [10, 20, 30, 60]
NBOOT = 2000
rng = np.random.default_rng(871)


def gmt4(ms):
    return dt.datetime.fromtimestamp((ms + GMT4) / 1000, dt.timezone.utc).strftime("%d.%m %H:%M:%S")


def day_idx(ms):
    return (np.asarray(ms) + GMT4) // DAY


def metrics(x):
    x = np.asarray(x, float)
    sd = x.std(ddof=1)
    sh = float(x.mean() / sd * math.sqrt(365)) if sd > 0 else 0.0
    cum = np.cumsum(x)
    eq = np.concatenate([[0.0], cum])
    dd = float(np.max(np.maximum.accumulate(eq) - eq))
    peak, since, longest = -1e18, 0, 0
    for v in cum:
        if v > peak:
            peak, since = v, 0
        else:
            since += 1
        longest = max(longest, since)
    return sh, dd, longest


def block_boot(dv, nb=NBOOT):
    """moving-block bootstrap of the day vector sum; block = ceil(n^(1/3))."""
    n = len(dv)
    b = max(1, math.ceil(n ** (1 / 3)))
    nblk = math.ceil(n / b)
    cs = np.concatenate([[0.0], np.cumsum(dv)])
    starts = rng.integers(0, n - b + 1, size=(nb, nblk))
    sums = (cs[starts + b] - cs[starts]).sum(axis=1)
    return float(np.percentile(sums, 2.5)), float(np.percentile(sums, 97.5))


def load(tape, tab):
    a = pd.read_csv(tape)
    t = pd.read_csv(tab, usecols=["sym", "entry_ms", "exit_ms", "usd", "kind3", "period", "natr30", "natr_1m_page"])
    m = a.merge(t, left_on=["sym", "ent_ms"], right_on=["sym", "entry_ms"], how="left", validate="1:1")
    assert m["usd"].notna().all() and len(m) == int(os.environ.get("TK871_N", 436)), (len(m), m["usd"].isna().sum())
    assert (m["usd"] - m["base_net"] * LEV).abs().max() < 0.05, (m["usd"] - m["base_net"] * LEV).abs().max()
    m["cls"] = np.where(m["kind3"] == "stop", "stop", np.where(m["usd"] > 0, "win", "loss"))
    return m


def q(x, p):
    return float(np.percentile(x, p)) if len(x) else float("nan")


def fmt(v, nd=2):
    return "-" if v is None or (isinstance(v, float) and math.isnan(v)) else f"{v:.{nd}f}"


def desc(m, out):
    rows, md = [], []
    units = [("pct", lambda r, c: m[c]), ("NATR30", lambda r, c: m[c] / m["natr30"]), ("natr1m", lambda r, c: m[c] / m["natr_1m_page"])]
    for T in TS_DESC:
        for metric in ("mpp", "mpu"):
            for un, fn in units:
                v = fn(None, f"{metric}_{T}")
                for cl in ("win", "loss", "stop", "all"):
                    sel = (m["cls"] == cl) if cl != "all" else np.ones(len(m), bool)
                    x = v[sel].to_numpy()
                    rows.append(dict(T=T, metric=metric, unit=un, cls=cl, n=int(sel.sum()), mean=float(x.mean()), p10=q(x, 10), p25=q(x, 25), p50=q(x, 50), p75=q(x, 75), p90=q(x, 90),
                                     closed_by_T=int((m.loc[sel, "last_exit_s"] <= T).sum()), zero_share=float((x <= 1e-12).mean())))
    df = pd.DataFrame(rows)
    df.to_csv(f"{out}/desc_mpp_mpu.csv", index=False)
    # AUC / Mann-Whitney
    au = []
    for T in TS_DESC:
        for metric in ("mpp", "mpu"):
            for un, fn in units:
                v = fn(None, f"{metric}_{T}")
                for (c1, c2) in (("win", "stop"), ("win", "loss"), ("loss", "stop")):
                    for per in ("all", "A1", "A2"):
                        sel = np.ones(len(m), bool) if per == "all" else (m["period"] == per).to_numpy()
                        x1 = v[sel & (m["cls"] == c1).to_numpy()].to_numpy()
                        x2 = v[sel & (m["cls"] == c2).to_numpy()].to_numpy()
                        if len(x1) < 3 or len(x2) < 3:
                            continue
                        u, p = mannwhitneyu(x1, x2, alternative="two-sided")
                        au.append(dict(T=T, metric=metric, unit=un, a=c1, b=c2, period=per, n_a=len(x1), n_b=len(x2), auc=float(u / (len(x1) * len(x2))), p=float(p), med_a=q(x1, 50), med_b=q(x2, 50)))
    ad = pd.DataFrame(au)
    ad.to_csv(f"{out}/desc_auc.csv", index=False)
    return df, ad


def cell_eval(m, unit, x, T, y=None):
    if unit == "NATR30":
        thr = x * m["natr30"]
    elif unit == "natr1m":
        thr = x * m["natr_1m_page"]
    else:
        thr = pd.Series(x, index=m.index)
    cond = m[f"mpp_{T}"] < thr
    if y is not None:
        cond = cond & (m[f"mpu_{T}"] >= y)
    trig = (cond & (m[f"acts_{T}"] == 1)).to_numpy()
    new = np.where(trig, m[f"net_{T}"] * LEV, m["usd"])
    dlt = new - m["usd"].to_numpy()
    ext = np.where(trig, m["ent_ms"] + m[f"xfill_s_{T}"] * 1000, m["ext_ms"]).astype(np.int64)
    cls = m["cls"].to_numpy()
    per = m["period"].to_numpy()
    r = dict(unit=unit, x=x, y=(y if y is not None else float("nan")), T=T, n_trig=int(trig.sum()), n_cancel2=int(m.loc[trig, f"ncancel_{T}"].sum()), n_open_lots=int(m.loc[trig, f"nopen_{T}"].sum()))
    for c in ("stop", "loss", "win"):
        s = trig & (cls == c)
        r[f"n_{c}"] = int(s.sum())
        r[f"base_{c}"] = float(m.loc[s, "usd"].sum())
        r[f"d_{c}"] = float(dlt[s].sum())
    r["delta"] = float(dlt.sum())
    for p in ("A1", "A2", "F"):
        r[f"d_{p}"] = float(dlt[per == p].sum())
    r["wo_best"] = float(dlt.sum() - dlt.max()) if len(dlt) else 0.0
    r["best_one"] = float(dlt.max())
    d0 = int(day_idx(m["ent_ms"].min()))
    nd = int(day_idx(m["ent_ms"].max())) - d0 + 1
    dv = np.zeros(nd)
    np.add.at(dv, (day_idx(m["ent_ms"].to_numpy()) - d0).astype(int), dlt)
    r["ci_lo"], r["ci_hi"] = block_boot(dv)
    # equity series by exit day
    e0 = int(day_idx(dt.datetime(2026, 1, 1, tzinfo=dt.timezone.utc).timestamp() * 1000 - GMT4 + GMT4))
    n2 = int(day_idx(ext.max())) - e0 + 1
    x2 = np.zeros(n2)
    np.add.at(x2, (day_idx(ext) - e0).astype(int), new)
    r["sum_new"], (r["sharpe"], r["dd"], r["rehigh"]) = float(new.sum()), metrics(x2)
    return r, trig, dlt


def cells(m, out):
    rows = []
    store = {}
    for T in TS_EXIT:
        for x in (0.3, 0.5, 1.0):
            for unit in ("NATR30", "natr1m"):
                r, trig, dlt = cell_eval(m, unit, x, T)
                rows.append(r); store[(unit, x, T)] = (trig, dlt)
        for x in (0.2, 0.4):
            r, trig, dlt = cell_eval(m, "pct", x, T)
            rows.append(r); store[("pct", x, T)] = (trig, dlt)
        # post-hoc diagnostics (found on these data): tighter no-progress (x = 1e-9: no print below the entry at all), and no-progress AND adverse move
        for x in (1e-9, 0.02, 0.05, 0.1):
            r, trig, dlt = cell_eval(m, "pct_tight", x, T)
            rows.append(r); store[("pct_tight", x, T)] = (trig, dlt)
        for y in (0.2, 0.4):
            r, trig, dlt = cell_eval(m, "pct_mpu", 0.05, T, y)
            rows.append(r); store[("pct_mpu", y, T)] = (trig, dlt)
    df = pd.DataFrame(rows)
    # base metrics
    e0 = int(day_idx(dt.datetime(2026, 1, 1, tzinfo=dt.timezone.utc).timestamp() * 1000 - GMT4 + GMT4))
    n2 = int(day_idx(m["ext_ms"].max())) - e0 + 1
    x2 = np.zeros(n2)
    np.add.at(x2, (day_idx(m["ext_ms"].to_numpy()) - e0).astype(int), m["usd"].to_numpy())
    bm = metrics(x2)
    df.attrs["base"] = dict(sum=float(m["usd"].sum()), sharpe=bm[0], dd=bm[1], rehigh=bm[2])
    df.to_csv(f"{out}/exit_cells.csv", index=False)
    return df, store


def main(tape, tab, out):
    os.makedirs(out, exist_ok=True)
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 50)
    m = load(tape, tab)
    print("trades", len(m), "classes", m["cls"].value_counts().to_dict(), "Σ", m["usd"].sum(), "periods", m["period"].value_counts().to_dict())
    df, ad = desc(m, out)
    for un in ("pct", "NATR30"):
        for metric in ("mpp", "mpu"):
            print(f"--- {metric} {un} (median / p25 / p75; closed_by_T)")
            for T in TS_DESC:
                s = df[(df["T"] == T) & (df["metric"] == metric) & (df["unit"] == un)].set_index("cls")
                print(T, " | ".join(f"{c}: n{int(s.loc[c,'n'])} mean {s.loc[c,'mean']:.2f} med {s.loc[c,'p50']:.2f} [{s.loc[c,'p25']:.2f},{s.loc[c,'p75']:.2f}] p90 {s.loc[c,'p90']:.2f} z{s.loc[c,'zero_share']:.2f} cl{int(s.loc[c,'closed_by_T'])}" for c in ("win", "loss", "stop")))
    print(ad[(ad["metric"] == "mpp") & (ad["unit"] == "NATR30") & (ad["period"] == "all")].to_string())
    ce, store = cells(m, out)
    print("base", ce.attrs["base"])
    print(ce[["unit", "x", "y", "T", "n_trig", "n_stop", "n_loss", "n_win", "d_stop", "d_loss", "d_win", "delta", "d_A1", "d_A2", "d_F", "wo_best", "ci_lo", "ci_hi", "sharpe", "dd", "rehigh"]].round(1).to_string())
    m.to_csv(f"{out}/joined.csv", index=False)


if __name__ == "__main__":
    main(*sys.argv[1:4])
