#!/usr/bin/env python3
"""TK-864 part 3: minute- and second-level correlation of the base position's mark-to-market P&L change with BTC / ETH returns.

Owner 05.12: «поминутно считал корреляцию?». Rebuilds the fills of the 436 base trades (the same items as tk856_build.main: engine run /data/tk861/b25),
walks the coin's tick prices (tick store, window trees for the forward days) with the fills' open size → gross P&L path V(t) (engine $ at the 500 $ position; lev 5 = × 5),
cuts it into minutes / seconds, and pairs ΔP&L of each step with BTC / ETH returns of the same step (minute: 1m kline open→close; second: tick price at the end of
the previous second → end of this second) and of steps shifted by L = −5, −1, 0, +1, +5 (L < 0: BTC/ETH move came BEFORE our P&L step = BTC leads; L > 0: after = lags).
Fees / funding are not in the path (discrete). Descriptive only.
"""
from __future__ import annotations

import csv
import json
import os
import sys

import numpy as np
import pandas as pd
from scipy import stats

os.environ.setdefault("TK_LINE", "b25")
CODE = os.environ.get("TK856_CODE", "/data/tk856/code")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, CODE)
import tk856_build as B  # noqa: E402
import tape as TP  # noqa: E402
import tk864_btc_eth as M1  # noqa: E402  (kline loader)

ROOT = os.environ.get("TK864_ROOT", "/data/tk861/b25")
D = os.environ.get("TK864_D", "2026-12-03")
OUT = os.environ.get("TK864_OUT", "/data/tk864/out")
TRADES = f"{OUT}/trades_features.csv"
E8, DAY, LEV = 1e8, 86_400_000, 5
LAGS = (-5, -1, 0, 1, 5)
RNG = np.random.default_rng(8643)
NB = 400
ROWS: list[dict] = []


def build_items():
    items = []
    for w, t0, lo, hi in B.WIN:
        items += [dict(x, agg=f"/data/p42-tk621/{w}/aggtrades") for x in B.load(f"{ROOT}/hist/{w}/{B.LINE}", t0, lo, hi)]
    items += [dict(x, agg=f"/data/p42-tk803/w-{D}/n2/tree/aggtrades") for x in B.load(f"{ROOT}/fwd/w-{D}/{B.LINE}", B.FWD_T0, B.FWD_LO, D)]
    import datetime as dt
    nxt = (dt.date.fromisoformat(D) + dt.timedelta(days=1)).isoformat()
    if os.path.exists(f"{ROOT}/live/short-trades.csv"):
        items += [dict(x, agg="/data/tk855/bot/tree/aggtrades", live=1) for x in B.load(f"{ROOT}/live", B.FWD_T0, nxt, "2099-12-31") if x["r"]["kind"] != "forced"]
    items.sort(key=lambda x: x["ent"])
    return items


def coin_ticks(agg, sym, a, b):
    ts, ps, miss = [], [], 0
    for d in range(a // DAY, b // DAY + 1):
        v = TP.read_day(sym, d)
        if v is None or not len(v[0]):
            v = B.tree_day(agg, sym, B.day_of(d * DAY))
        if v is None:
            miss += 1
            continue
        t, px = v[0], v[1]
        m = (t >= a) & (t <= b)
        ts.append(t[m])
        ps.append(px[m].astype(float) / E8)
    if not ts:
        return np.empty(0, np.int64), np.empty(0), miss
    return np.concatenate(ts), np.concatenate(ps), miss


def pnl_path(agg, sym, fills_raw, a, b):
    """Gross P&L path (engine $) at every tick of [a, b] and at the fills after the last tick; the rule of tk856_build.path_ext (a fill is applied at the first print ≥ its ms)."""
    fl = sorted(fills_raw, key=lambda o: (int(o["ms"]), 0 if B.FP.is_entry(o["role"]) else 1))
    F = [(int(o["ms"]), B.FP.is_entry(o["role"]), int(o["lot"]), int(o["px_e8"]) / E8, int(o["size_u"]) / 1e6) for o in fl]
    T, P, miss = coin_ticks(agg, sym, a, b)
    ent, rem = {}, {}
    st = {"real": 0.0, "fi": 0}
    et, ev = [], []

    def apply(upto):
        while st["fi"] < len(F) and F[st["fi"]][0] <= upto:
            _, isent, lot, px, sz = F[st["fi"]]
            st["fi"] += 1
            if isent:
                ent[lot], rem[lot] = px, rem.get(lot, 0.0) + sz
            else:
                q = min(sz, rem[lot])
                st["real"] += q * (1 - px / ent[lot])
                rem[lot] -= q

    n, i = len(T), 0
    while i < n:
        apply(T[i])
        nxt = F[st["fi"]][0] if st["fi"] < len(F) else None
        j = n if nxt is None else max(int(np.searchsorted(T, nxt, "left")), i + 1)
        v = np.full(j - i, st["real"])
        for k, q in rem.items():
            if q > 0:
                v += q * (1 - P[i:j] / ent[k])
        et.append(T[i:j])
        ev.append(v)
        i = j
    while st["fi"] < len(F):      # fills after the last print: marked at their own prices
        ms_, isent, lot, px, sz = F[st["fi"]]
        apply(ms_)
        v = st["real"] + sum(q * (1 - px / ent[k]) for k, q in rem.items() if q > 0)
        et.append(np.array([ms_], np.int64))
        ev.append(np.array([v]))
    if not et:
        return np.empty(0, np.int64), np.empty(0), st["real"], miss, n
    return np.concatenate(et), np.concatenate(ev), st["real"], miss, n


def step_delta(et, ev, step, a):
    """ΔV of every step (ms) from the step of `a` to the step of the last event; V = 0 before the first event, final after the last."""
    s0, s1 = int(a // step), int(et[-1] // step)
    edges = (np.arange(s0 - 1, s1 + 1) + 1) * step - 1
    idx = np.searchsorted(et, edges, "right") - 1
    vend = np.where(idx >= 0, ev[np.maximum(idx, 0)], 0.0)
    return np.arange(s0, s1 + 1), np.diff(vend)


def cstat(x, y):
    x, y = np.asarray(x, float), np.asarray(y, float)
    m = np.isfinite(x) & np.isfinite(y)
    x, y = x[m], y[m]
    if len(x) < 5 or np.std(x) == 0 or np.std(y) == 0:
        return dict(n=int(len(x)), pearson=np.nan, spearman=np.nan, beta=np.nan, p_p=np.nan)
    r, p = stats.pearsonr(x, y)
    return dict(n=int(len(x)), pearson=float(r), spearman=float(stats.spearmanr(x, y)[0]), beta=float(np.polyfit(y, x, 1)[0]), p_p=float(p))


def boot(x, y, g):
    """Cluster bootstrap (resample groups) CI of Pearson and Spearman."""
    x, y, g = np.asarray(x, float), np.asarray(y, float), np.asarray(g)
    m = np.isfinite(x) & np.isfinite(y)
    x, y, g = x[m], y[m], g[m]
    u, inv = np.unique(g, return_inverse=True)
    order = np.argsort(inv, kind="stable")
    bounds = np.r_[0, np.cumsum(np.bincount(inv))]
    groups = [order[bounds[i]:bounds[i + 1]] for i in range(len(u))]
    rp, rs = [], []
    for _ in range(NB):
        pick = RNG.integers(0, len(u), len(u))
        ii = np.concatenate([groups[j] for j in pick])
        xx, yy = x[ii], y[ii]
        if np.std(xx) == 0 or np.std(yy) == 0:
            continue
        rp.append(np.corrcoef(xx, yy)[0, 1])
        rs.append(stats.spearmanr(xx, yy)[0])
    q = lambda a: (float(np.percentile(a, 2.5)), float(np.percentile(a, 97.5)))  # noqa: E731
    return q(rp), q(rs)


def add(sample, asset, lag, x, y, g=None, ci=True):
    r = cstat(x, y)
    if ci and g is not None and r["n"] > 30:
        (pl, ph), (sl, sh) = boot(x, y, g)
    else:
        pl = ph = sl = sh = np.nan
    ROWS.append(dict(sample=sample, asset=asset, lag=lag, **r, p_lo=pl, p_hi=ph, s_lo=sl, s_hi=sh))


def main():
    os.makedirs(OUT, exist_ok=True)
    tf = pd.read_csv(TRADES)
    key = {(r.sym, int(r.entry_ms)): r for r in tf.itertuples()}
    items = [x for x in build_items() if (x["sym"], x["ent"]) in key]
    print("items matched to the 436 trades:", len(items), "of", len(tf))
    mk = {"BTC": M1.Mkt("BTCUSDT"), "ETH": M1.Mkt("ETHUSDT")}
    kret = {a: ((m.c / m.o - 1) * 100) for a, m in mk.items()}
    k0 = {a: m.t0 // 60000 for a, m in mk.items()}
    tapes = {"BTC": TP.Tape("BTCUSDT", keep=3), "ETH": TP.Tape("ETHUSDT", keep=3)}

    # ---- paths
    P_min = []      # trade-minute panel rows
    P_sec = []
    bad, empties, gdev = [], [], 0.0
    port: dict[int, float] = {}
    sec_trades = nosec = 0
    for n_, x in enumerate(items, 1):
        r = x["r"]
        row = key[(x["sym"], x["ent"])]
        et, ev, final, miss, nt = pnl_path(x["agg"], x["sym"], x["fills"], x["ent"], x["ext"])
        if nt == 0 or miss:
            empties.append((int(row.i), x["sym"], nt, miss))
        if len(et) == 0:
            continue
        gdev = max(gdev, abs(final - float(r["gross"])))
        if abs(final - float(r["gross"])) > 1e-5:
            bad.append(int(row.i))
        m_idx, dv = step_delta(et, ev, 60_000, x["ent"])
        dv = dv * LEV
        for k, (m, v) in enumerate(zip(m_idx, dv)):
            P_min.append((int(row.i), int(row.day), int(m), k, v))
            port[int(m)] = port.get(int(m), 0.0) + v
        # per-second for trades shorter than 2 min with BTC/ETH ticks
        if (x["ext"] - x["ent"]) < 120_000:
            s_idx, dvs = step_delta(et, ev, 1000, x["ent"])
            dvs = dvs * LEV
            s0, s1 = int(s_idx[0]), int(s_idx[-1])
            ok, rets = True, {}
            for a, tp in tapes.items():
                days = range(((s0 - 8) * 1000) // DAY, ((s1 + 8) * 1000) // DAY + 1)
                parts = [tp.day(d) for d in days]
                if any(p is None or len(p[0]) == 0 for p in parts):
                    ok = False
                    break
                T = np.concatenate([p[0] for p in parts])
                Pp = np.concatenate([p[1] for p in parts]).astype(float)
                ss = np.arange(s0 - 7, s1 + 7)
                edges = (ss + 1) * 1000 - 1
                ix = np.searchsorted(T, edges, "right") - 1
                if (ix < 0).any():
                    ok = False
                    break
                pe = Pp[ix]
                rets[a] = (ss[1:], (pe[1:] / pe[:-1] - 1) * 100)      # return of step ss[1:]
            if not ok:
                nosec += 1
                continue
            sec_trades += 1
            for k, (s, v) in enumerate(zip(s_idx, dvs)):
                P_sec.append((int(row.i), int(row.day), int(s), v, {a: dict(zip(rr[0].tolist(), rr[1].tolist())) for a, rr in rets.items()}))
        if n_ % 100 == 0:
            print("paths", n_, "of", len(items), flush=True)
    print(f"paths done; path end vs gross: max |dev| {gdev:.2e}, bad {len(bad)}, empty/missing-day paths {len(empties)} {empties[:5]}")
    print(f"per-second sample: {sec_trades} trades < 120 s with BTC/ETH ticks, {nosec} without")

    pm = pd.DataFrame(P_min, columns=["i", "day", "m", "k", "dv"])
    print("trade-minute observations:", len(pm), "trades", pm.i.nunique(), "sum dv", round(pm.dv.sum(), 2), "(page Σ gross×5 differs from net by fees)")

    def ret(a, m, L):
        j = m + L - k0[a]
        out = np.full(len(m), np.nan)
        ok = (j >= 0) & (j < len(kret[a]))
        out[ok] = kret[a][j[ok]]
        return out

    # ---- minute-level samples
    ports = pd.DataFrame(sorted(port.items()), columns=["m", "dv"])
    ports["day"] = ports.m // 1440
    # all calendar minutes between the first and the last trade (zeros when flat)
    allm = np.arange(pm.m.min(), pm.m.max() + 1)
    dall = pd.Series(0.0, index=allm)
    dall.loc[ports.m.values] = ports.dv.values
    for a in ("BTC", "ETH"):
        for L in LAGS:
            add("A portfolio: minutes with >= 1 open position", a, L, ports.dv, ret(a, ports.m.to_numpy(), L), ports.day)
            add("B trade-minute panel (all minutes of the 436 trades, k = minute − entry minute)", a, L, pm.dv, ret(a, pm.m.to_numpy(), L), pm.i)
            q = pm[pm.k >= 1]
            add("B2 panel without the entry minute (k >= 1)", a, L, q.dv, ret(a, q.m.to_numpy(), L), q.i)
            add("C portfolio: all calendar minutes first→last trade (0 when flat)", a, L, dall.values, ret(a, dall.index.to_numpy(), L), None, ci=False)
        for lbl, sel in (("k = 0 (entry minute)", pm.k == 0), ("k = 1", pm.k == 1), ("k = 2..4", pm.k.between(2, 4)), ("k = 5..14", pm.k.between(5, 14)), ("k >= 15", pm.k >= 15)):
            q = pm[sel]
            add(f"B-k panel {lbl}", a, 0, q.dv, ret(a, q.m.to_numpy(), 0), q.i)
    # ---- second-level
    if P_sec:
        sdf = pd.DataFrame([(i, d, s, v) for i, d, s, v, _ in P_sec], columns=["i", "day", "s", "dv"])
        for a in ("BTC", "ETH"):
            for L in LAGS:
                rr = np.array([rets[a].get(s + L, np.nan) for (_, _, s, _, rets) in P_sec])
                add("D per-second, trades shorter than 120 s", a, L, sdf.dv.to_numpy(), rr, sdf.i)
            r0 = np.array([rets[a].get(s, np.nan) for (_, _, s, _, rets) in P_sec])
            nz = (sdf.dv.to_numpy() != 0)
            ROWS.append(dict(sample=f"D info: share of seconds with ΔP&L ≠ 0 / with {a} return ≠ 0", asset=a, lag=0, n=len(sdf), pearson=float(nz.mean()), spearman=float((r0 != 0).mean()), beta=np.nan, p_p=np.nan, p_lo=np.nan, p_hi=np.nan, s_lo=np.nan, s_hi=np.nan))
            q = nz
            add("D2 per-second, only seconds with ΔP&L ≠ 0", a, 0, sdf.dv.to_numpy()[q], r0[q], sdf.i.to_numpy()[q])
    res = pd.DataFrame(ROWS)
    res.to_csv(f"{OUT}/minute_second_corr.csv", index=False)
    json.dump({"trials": len(res), "trade_minute_obs": int(len(pm)), "portfolio_open_minutes": int(len(ports)), "all_minutes": int(len(allm)), "sec_obs": int(len(P_sec)),
               "sec_trades": sec_trades, "sec_trades_no_btc_ticks": nosec, "path_gross_max_dev": gdev, "bad_paths": bad, "empty_paths": empties}, open(f"{OUT}/minute_second_meta.json", "w"), indent=1)
    pd.set_option("display.width", 250, "display.max_columns", 30, "display.max_rows", 400, "display.float_format", lambda v: f"{v:.3f}")
    print(res.to_string())


if __name__ == "__main__":
    main()
