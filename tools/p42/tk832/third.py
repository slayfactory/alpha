#!/usr/bin/env python3
"""TK-832 third pass (PS-1136): the batch table, robustness and the causes. Reads the w3 batch (run.sh, var3.txt) and ready R0 outputs; seconds. Runs on srv (numpy, pandas).

  python3 third.py -> sqlite tables ps1136_cells, ps1136_days, ps1136_kinds, ps1136_outcome, ps1136_robust, ps1136_groups, ps1136_new, ps1136_case, ps1136_depth, ps1136_funnel,
                      ps1136_newtrades in /data/p42-tk832/tk832.sqlite; markdown /data/p42-tk832/ps1136_tables.md, ps1136_causes.md

Regimes: x2 = E200 (primary, lat=200 ew=200 latx=200), x0 = E0 (latx=0). Batch ids: e200_<x1|x2|x3|x1s|x2s>[p], e0_<...>[p]; p = one position (p=1, reference column).
X1 = sw=2 swb=1; X2 = sw=1 swb=1; X3 = sw=7 swb=1 (reference); X1s = sw=2 swb=2, X2s = sw=1 swb=2 (reference, stop R2) (swr=60 swd=2 swt=0 swc=1).
R0 = ready R2 outputs (eval.py R0). Periods A / B, money x3, bootstrap, seed 832: the functions of eval.py (first pass) are reused.
Holm on 10 = first-pass V1-V4 (p of A in E200, p=3, ps1129_cells) + W1-W4 (ps1135_cells) + X1, X2. Outcome - PS-1136 items 1-3, mechanically.
Nothing from 01.12.2026 is read. Every number is "found on these data".
"""
import importlib.util
import json
import os
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk824/code")
import lib824 as G  # noqa: E402
from lib824 import L  # noqa: E402


def _mod(name, fn):
    spec = importlib.util.spec_from_file_location(name, os.path.join(os.path.dirname(os.path.abspath(__file__)), fn))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


E = _mod("ev832", "eval.py")
E.BATCH = "/data/p42-tk832/w3"
RG = {"x2": "E200", "x0": "E0"}
RID = {"x2": "e200", "x0": "e0"}
XS = ["x1", "x2", "x3", "x1s", "x2s"]
XNAME = {"r0": "R0 = R2", "x1": "X1 sw=2 swb=1", "x2": "X2 sw=1 swb=1", "x3": "X3 sw=7 swb=1 (ref.)", "x1s": "X1s sw=2 swb=2 (ref.)", "x2s": "X2s sw=1 swb=2 (ref.)"}
HOLM_V = ["x1", "x2"]
KEY = ["win", "sym", "sig_ms"]
CACHE = "/data/p42-tk621"
BINS = [(0, 500, "<0.5"), (500, 1000, "0.5-1"), (1000, 2000, "1-2"), (2000, 10 ** 9, ">2")]


def _src(rg, v, p):
    if v == "r0":
        return E.R0[(rg, p)]
    return E.BATCH, f"{RID[rg]}_{v}" + ("p" if p == 1 else "")


E.src = _src


def vid(rg, v, pp):
    return f"{RID[rg]}_{v}" + ("p" if pp == 1 else "")


def agg(t):
    if len(t) == 0:
        return {"n": 0, "sum_usd": 0.0, "win_n": 0, "win_avg": 0.0, "loss_n": 0, "loss_avg": 0.0, "wl_ratio": np.nan, "stops_n": 0, "stops_usd": 0.0, "stop_avg": np.nan}
    w, lo, s = t[t.usd > 0], t[t.usd < 0], t[t.kind == "stop"]
    wa, la = (float(w.usd.mean()) if len(w) else 0.0), (float(lo.usd.mean()) if len(lo) else 0.0)
    return {"n": len(t), "sum_usd": float(t.usd.sum()), "win_n": len(w), "win_avg": wa, "loss_n": len(lo), "loss_avg": la, "wl_ratio": (wa / abs(la)) if la else np.nan,
            "stops_n": len(s), "stops_usd": float(s.usd.sum()), "stop_avg": float(s.usd.mean()) if len(s) else np.nan}


def table():
    rows, days, kind_rows = [], [], []
    for pp in (3, 1):
        for rg in RG:
            base = E.load(rg, "r0", pp)
            for v in ["r0"] + XS:
                t = base if v == "r0" else E.load(rg, v, pp)
                for per in ("A", "B"):
                    r, s = E.cell(t, None if v == "r0" else base, per)
                    r.update({"id": vid(rg, v, pp), "regime": RG[rg], "p": pp, "variant": XNAME[v]})
                    rows.append(r)
                    g = t[t.period == per].groupby("kind").usd.agg(["size", "sum"])
                    for k, x in g.iterrows():
                        kind_rows.append({"id": r["id"], "period": per, "kind": k, "n": int(x["size"]), "usd": float(x["sum"])})
                    for j, x in enumerate(s):
                        days.append((r["id"], per, str(G.PER_DAYS[per][j]), float(x)))
    cells = pd.DataFrame(rows)
    # Holm on 10 by one-sided p in A, E200, p=3: first-pass V1-V4 + second-pass W1-W4 (stored) + X1, X2
    db = sqlite3.connect(E.DB)
    ps = {}
    for tbl, pre, nm in (("ps1129_cells", "x2_v", "V"), ("ps1135_cells", "x2_w", "W")):
        old = pd.read_sql(f"select id, period, p, p_one from {tbl}", db)
        for i in (1, 2, 3, 4):
            ps[f"{nm}{i}"] = float(old[(old.id == f"{pre}{i}") & (old.period == "A") & (old.p == 3)].p_one.iloc[0])
    for v in HOLM_V:
        x = cells[(cells.id == vid("x2", v, 3)) & (cells.period == "A")]
        ps[v.upper()] = float(x.p_one.iloc[0])
    order = sorted(ps.items(), key=lambda kv: kv[1])
    holm, run = {}, 0.0
    for rank, (k, p) in enumerate(order):
        run = max(run, min(1.0, p * (len(order) - rank)))
        holm[k] = run
    cells["p_holm10"] = cells.apply(lambda r: holm.get(r["variant"].split()[0]) if (r["id"].startswith("e200_") and not r["id"].endswith("p") and r["period"] == "A" and r["variant"].split()[0] in ("X1", "X2")) else np.nan, axis=1)
    rob = robust()

    def c(rg, v, per, col, pp=3):
        x = cells[(cells.id == vid(rg, v, pp)) & (cells.period == per)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    def rb(rg, v, per, col):
        x = rob[(rob.id == vid(rg, v, 3)) & (rob.period == per)]
        return x[col].iloc[0]

    out = []
    for v in HOLM_V:
        k = v.upper()
        thr = {rg: (0.1 * c(rg, "r0", "A", "sum_usd") if c(rg, "r0", "A", "sum_usd") > 0 else 0.0) for rg in ("x2", "x0")}
        sign_ok = all(rb(rg, v, "A", "delta_wo_top3") > 0 and rb(rg, v, "A", "delta_wo_best_coin") > 0 for rg in ("x2", "x0"))
        cand = (holm[k] < 0.05 and c("x2", v, "B", "delta_usd") > 0 and c("x0", v, "A", "delta_usd") > 0 and c("x0", v, "B", "delta_usd") > 0 and sign_ok)
        ref = all(c(rg, v, "A", "d_hi") < thr[rg] for rg in ("x2", "x0"))
        mde = {rg: c(rg, v, "A", "mde80") for rg in ("x2", "x0")}
        blind = {rg: mde[rg] > abs(c(rg, "r0", "A", "sum_usd")) for rg in ("x2", "x0")}
        res = "candidate for forward check" if cand else ("refuted" if ref else "not seen")
        out.append({"variant": XNAME[v], "dA_E200": c("x2", v, "A", "delta_usd"), "ciA_E200": f"[{c('x2', v, 'A', 'd_lo'):.2f}; {c('x2', v, 'A', 'd_hi'):.2f}]", "p_E200": ps[k],
                    "holm10": holm[k], "dB_E200": c("x2", v, "B", "delta_usd"),
                    "dA_E0": c("x0", v, "A", "delta_usd"), "ciA_E0": f"[{c('x0', v, 'A', 'd_lo'):.2f}; {c('x0', v, 'A', 'd_hi'):.2f}]", "dB_E0": c("x0", v, "B", "delta_usd"),
                    "thr_E200": thr["x2"], "thr_E0": thr["x0"], "mde80_E200": mde["x2"], "mde80_E0": mde["x0"], "blind_E200": blind["x2"], "blind_E0": blind["x0"],
                    "sign_A_stable": sign_ok, "outcome": res,
                    "dA_E200_p1": c("x2", v, "A", "delta_usd", 1), "dB_E200_p1": c("x2", v, "B", "delta_usd", 1), "dA_E0_p1": c("x0", v, "A", "delta_usd", 1), "dB_E0_p1": c("x0", v, "B", "delta_usd", 1)})
    out = pd.DataFrame(out)
    for nm, df in (("ps1136_cells", cells), ("ps1136_days", pd.DataFrame(days, columns=["id", "period", "day", "usd"])), ("ps1136_kinds", pd.DataFrame(kind_rows)), ("ps1136_outcome", out), ("ps1136_robust", rob)):
        G.put(nm, df, E.DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "p_one", "p_holm10", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd",
            "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "sharpe_day", "compound_pct", "days_pos", "days_neg"]
    print(cells[show].to_string(index=False))
    print(out.T.to_string())
    print(rob.to_string(index=False))
    print("Holm10 inputs (A, E200, p=3):", ps)
    with open("/data/p42-tk832/ps1136_tables.md", "w", encoding="utf-8") as f:
        f.write(G.md(cells[show]) + "\n\n" + G.md(pd.DataFrame(kind_rows)) + "\n\n" + G.md(out) + "\n\n" + G.md(rob) + "\n")
    return ps


def robust():
    """Delta without the 3 best new trades, without the best coin, without the best day (per variant, regime, period; p=3). Delta = sum(V) - sum(R0) of the period."""
    rows = []
    for rg in RG:
        r0 = E.load(rg, "r0", 3)
        k0 = set(map(tuple, r0[KEY].values))
        for v in XS:
            tv = E.load(rg, v, 3)
            key_v = pd.Series(list(map(tuple, tv[KEY].values)), index=tv.index)
            tv["is_new"] = ~key_v.isin(k0)
            for per in ("A", "B"):
                a, b = tv[tv.period == per], r0[r0.period == per]
                d = float(a.usd.sum() - b.usd.sum())
                top3 = a[a.is_new].usd.nlargest(3)
                cv, c0 = a.groupby("sym").usd.sum(), b.groupby("sym").usd.sum()
                cd = cv.sub(c0, fill_value=0.0).sort_values()
                dv = G.daily(tv.day, tv.usd, per) - G.daily(r0.day, r0.usd, per)
                j = int(np.argmax(dv))
                rows.append({"id": vid(rg, v, 3), "regime": RG[rg], "period": per, "delta": d, "top3_new_usd": float(top3.sum()), "delta_wo_top3": d - float(top3.sum()),
                             "best_coin": cd.index[-1] if len(cd) else "", "best_coin_delta": float(cd.iloc[-1]) if len(cd) else 0.0, "delta_wo_best_coin": d - (float(cd.iloc[-1]) if len(cd) else 0.0),
                             "worst_coin": cd.index[0] if len(cd) else "", "worst_coin_delta": float(cd.iloc[0]) if len(cd) else 0.0,
                             "delta_wo_worst_coin": d - (float(cd.iloc[0]) if len(cd) else 0.0),
                             "best_day": str(G.PER_DAYS[per][j]), "best_day_delta": float(dv[j]), "delta_wo_best_day": d - float(dv[j]),
                             "worst_day": str(G.PER_DAYS[per][int(np.argmin(dv))]), "worst_day_delta": float(dv.min()), "delta_wo_worst_day": d - float(dv.min())})
    return pd.DataFrame(rows)


_hi = {}


def highs(w, sym):
    k = (w, sym)
    if k not in _hi:
        p = f"{CACHE}/{w}/cache/{sym}.b42"
        with open(p, "rb") as f:
            n = int.from_bytes(f.read(8)[4:8], "little")
        a = np.fromfile(p, dtype="<i8", offset=8, count=5 * n).reshape(5, n)  # rows: open, high, low, close, quote volume
        _hi[k] = a[1].astype(float)
    return _hi[k]


def sweeps(rg, v, pp):
    fr = []
    for w in L.WIN:
        d = pd.read_csv(f"{E.BATCH}/{w}/{vid(rg, v, pp)}/short-setup.csv", keep_default_na=False)
        d = d[d.role == "sweep"].copy()
        d["win"] = w
        kv = d.reason.str.split(";").apply(lambda xs: dict(x.split("=") for x in xs))
        d["case"] = kv.map(lambda m: m["case"])
        d["depth_m"] = kv.map(lambda m: int(m["depth_milli_natr"]))
        d["e_px"] = d.px_e8.astype("int64")
        d["ret_min"] = d.to_ms.astype("int64") // 60000
        fr.append(d[KEY + ["case", "depth_m", "e_px", "ret_min"]])
    return pd.concat(fr, ignore_index=True)


def orders(rg, v, pp):
    """first stop `place` and the e1 `place` price of the position (lot 0) from short-orders.csv (--keep-orders)."""
    fr = []
    for w in L.WIN:
        f = f"{E.BATCH}/{w}/{vid(rg, v, pp)}/short-orders.csv"
        if not os.path.exists(f):
            continue
        d = pd.read_csv(f, keep_default_na=False)
        d = d[(d.lot == 0) & (d.event == "place")]
        st = d[d.role == "stop"].drop_duplicates(subset=["sym", "level", "sig_ms"])[["sym", "level", "sig_ms", "px_e8"]].rename(columns={"px_e8": "stop_px"})
        e1 = d[d.role == "e1"].drop_duplicates(subset=["sym", "level", "sig_ms"])[["sym", "level", "sig_ms", "px_e8"]].rename(columns={"px_e8": "place_px"})
        m = st.merge(e1, on=["sym", "level", "sig_ms"], how="outer")
        m["win"] = w
        fr.append(m)
    return pd.concat(fr, ignore_index=True) if fr else pd.DataFrame(columns=["sym", "level", "sig_ms", "stop_px", "place_px", "win"])


def rtfills(rg, v, pp):
    """first `rt` fill price of the position (lot 0): the return-to-level exit (short-orders.csv)."""
    fr = []
    for w in L.WIN:
        f = f"{E.BATCH}/{w}/{vid(rg, v, pp)}/short-orders.csv"
        if not os.path.exists(f):
            continue
        d = pd.read_csv(f, keep_default_na=False)
        d = d[(d.lot == 0) & (d.event == "fill") & (d.role == "rt")].drop_duplicates(subset=["sym", "level", "sig_ms"])[["sym", "level", "sig_ms", "px_e8"]].rename(columns={"px_e8": "rt_px"})
        d["win"] = w
        fr.append(d)
    return pd.concat(fr, ignore_index=True) if fr else pd.DataFrame(columns=["sym", "level", "sig_ms", "rt_px", "win"])


def causes():
    groups, newrows, byd, byc, funnel, ntr, nkinds, chk, rtd = [], [], [], [], [], [], [], [], []
    for rg in RG:
        for pp in (3, 1):
            r0 = E.load(rg, "r0", pp)
            k0 = set(map(tuple, r0[KEY].values))
            key_0 = pd.Series(list(map(tuple, r0[KEY].values)), index=r0.index)
            for v in XS:
                tv = E.load(rg, v, pp).merge(sweeps(rg, v, pp), on=KEY, how="left")
                is_new = tv.case.notna()
                key_v = pd.Series(list(map(tuple, tv[KEY].values)), index=tv.index)
                kv = set(map(tuple, tv[~is_new][KEY].values))
                new, other, common_v = tv[is_new].copy(), tv[~is_new & ~key_v.isin(k0)], tv[~is_new & key_v.isin(k0)]
                common_0, lost = r0[key_0.isin(kv)], r0[~key_0.isin(kv)]
                od = orders(rg, v, pp)
                new = new.merge(od, on=["win", "sym", "level", "sig_ms"], how="left").merge(rtfills(rg, v, pp), on=["win", "sym", "level", "sig_ms"], how="left")
                new["delay_min"] = new.entry_min - new.ret_min
                new["slip_e_bp"] = (new.e_px - new.entry_px_e8) / new.e_px * 1e4          # short: > 0 = entry below E (sold lower than the level)
                new["slip_place_bp"] = (new.place_px - new.entry_px_e8) / new.place_px * 1e4  # entry against the proxy price at the placement
                new["stop_bp"] = (new.stop_px - new.entry_px_e8) / new.entry_px_e8 * 1e4
                for k in (1, 5):
                    fr = []
                    for _, x in new.iterrows():
                        h = highs(x.win, x.sym)
                        m = int(x.entry_min)
                        fr.append(bool(np.nanmax(h[m + 1:m + 1 + k]) >= x.e_px) if m + 1 < len(h) else False)
                    new[f"fr{k}"] = fr
                new["id"] = vid(rg, v, pp)
                new["hold_min"] = new.exit_min - new.entry_min
                if pp == 3:
                    # the exits of the new trades by kind (rt = return to the level, trail, stop) and the engine-rule checks of the rows
                    for per in ("A", "B"):
                        nn_ = new[new.period == per]
                        for k_, t in nn_.groupby("kind"):
                            nkinds.append({"id": vid(rg, v, pp), "regime": RG[rg], "period": per, "kind": k_, "n": len(t), "usd": float(t.usd.sum()), "usd_mean": float(t.usd.mean()),
                                           "hold_med_min": float(t.hold_min.median()), "hold_q90_min": float(t.hold_min.quantile(.9)), "fr1_share": float(t.fr1.mean()), "slipE_med": float(t.slip_e_bp.median())})
                    # the rt exits of the new trades: the price loss split into the entry below E and the exit above E (bp of E), lot 0
                    new["rt_above_e_bp"] = (new.rt_px - new.e_px) / new.e_px * 1e4
                    new["rt_price_bp"] = (new.rt_px - new.entry_px_e8) / new.entry_px_e8 * 1e4
                    for per in ("A", "B"):
                        r_ = new[(new.period == per) & (new.kind == "rt") & new.rt_px.notna()]
                        if len(r_):
                            rtd.append({"id": vid(rg, v, pp), "regime": RG[rg], "period": per, "rt_n": len(r_), "rt_usd": float(r_.usd.sum()), "rt_usd_mean": float(r_.usd.mean()),
                                        "entry_below_E_bp_mean": float(r_.slip_e_bp.mean()), "entry_below_E_bp_med": float(r_.slip_e_bp.median()),
                                        "exit_above_E_bp_mean": float(r_.rt_above_e_bp.mean()), "exit_above_E_bp_med": float(r_.rt_above_e_bp.median()), "exit_above_E_bp_q90": float(r_.rt_above_e_bp.quantile(.9)),
                                        "price_move_bp_mean": float(r_.rt_price_bp.mean()), "price_move_bp_med": float(r_.rt_price_bp.median()),
                                        "price_loss_usd_mean": float((-r_.rt_price_bp * 1500 / 1e4).mean()), "rt_fill_share_above_E": float((r_.rt_px > r_.e_px).mean())})
                    dup = new.groupby(["win", "sym", "level", "e_px", "ret_min"]).size()
                    chk.append({"id": vid(rg, v, pp), "regime": RG[rg], "new_n": len(new), "levels": len(dup), "levels_with_2plus_trades": int((dup > 1).sum()),
                                "entry_before_return": int((new.entry_min < new.ret_min).sum()), "entry_after_1440": int((new.delay_min > 1440).sum()),
                                "entry_above_E": int((new.slip_e_bp < 0).sum()), "entry_above_E_min_bp": float(new.slip_e_bp.min()) if len(new) else np.nan,
                                "slipE_ge_tol_share": float((new.slip_e_bp >= 1).mean()) if len(new) else np.nan, "no_orders_row": int(new.stop_px.isna().sum())})
                if pp == 3:
                    ntr.append(new[["id", "win", "sym", "level", "sig_ms", "period", "case", "depth_m", "e_px", "entry_px_e8", "place_px", "stop_px", "ret_min", "entry_min", "exit_min", "kind", "usd",
                                    "delay_min", "slip_e_bp", "slip_place_bp", "stop_bp", "fr1", "fr5"]])
                for per in ("A", "B"):
                    g = {"new": new, "other_new": other, "common_V": common_v, "common_R0": common_0, "lost_R0": lost}
                    for name, t in g.items():
                        a = agg(t[t.period == per])
                        a.update({"id": vid(rg, v, pp), "regime": RG[rg], "p": pp, "period": per, "group": name})
                        groups.append(a)
                    nn = new[new.period == per]
                    st = nn[nn.kind == "stop"]
                    q = lambda s, p: float(s.quantile(p)) if len(s.dropna()) else np.nan  # noqa: E731
                    row = {"id": vid(rg, v, pp), "regime": RG[rg], "p": pp, "period": per, "new_n": len(nn),
                           "delay_q10": q(nn.delay_min, .1), "delay_med": q(nn.delay_min, .5), "delay_q90": q(nn.delay_min, .9),
                           "slipE_med": q(nn.slip_e_bp, .5), "slipE_q90": q(nn.slip_e_bp, .9), "slipE_worse10": float((nn.slip_e_bp > 10).mean()) if len(nn) else np.nan,
                           "slipP_med": q(nn.slip_place_bp, .5), "slipP_q90": q(nn.slip_place_bp, .9), "slipP_worse10": float((nn.slip_place_bp > 10).mean()) if len(nn) else np.nan,
                           "stopbp_med": q(nn.stop_bp, .5), "stopbp_q90": q(nn.stop_bp, .9), "stopbp_stops_med": q(st.stop_bp, .5), "stopbp_stops_q90": q(st.stop_bp, .9),
                           "fr1_n": int(nn.fr1.sum()), "fr1_share": float(nn.fr1.mean()) if len(nn) else np.nan, "fr1_usd": float(nn[nn.fr1].usd.sum()),
                           "fr5_n": int(nn.fr5.sum()), "fr5_share": float(nn.fr5.mean()) if len(nn) else np.nan, "fr5_usd": float(nn[nn.fr5].usd.sum()),
                           "fr5_stops_n": int((nn.fr5 & (nn.kind == "stop")).sum())}
                    row.update({k: v_ for k, v_ in agg(nn).items()})
                    newrows.append(row)
                    for cs, t in nn.groupby("case"):
                        a = agg(t)
                        a.update({"id": vid(rg, v, pp), "regime": RG[rg], "p": pp, "period": per, "case": cs})
                        byc.append(a)
                    for lo, hi, nm in BINS:
                        t = nn[(nn.depth_m >= lo) & (nn.depth_m < hi)]
                        if len(t):
                            a = agg(t)
                            a.update({"id": vid(rg, v, pp), "regime": RG[rg], "p": pp, "period": per, "depth_natr": nm})
                            byd.append(a)
                if pp == 3:
                    s1, s2 = [0] * 11, [0] * 7
                    for w in L.WIN:
                        mj = json.load(open(f"{E.BATCH}/{w}/{vid(rg, v, pp)}/meta.json"))["short"]
                        for i, x in enumerate(mj["sw_[pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals]"]):
                            s1[i] += x
                        for i, x in enumerate(mj["sw_sig_[level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded]"]):
                            s2[i] += x
                    f = {"id": vid(rg, v, pp), "regime": RG[rg]}
                    f.update(dict(zip("pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals".split(","), s1)))
                    f.update({"sig_" + k: x for k, x in zip("level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded".split(","), s2)})
                    funnel.append(f)
    gr, nw, bc, bd, fu, nk, ck, rd = (pd.DataFrame(x) for x in (groups, newrows, byc, byd, funnel, nkinds, chk, rtd))
    nt = pd.concat(ntr, ignore_index=True)
    for nm, df in (("ps1136_newkinds", nk), ("ps1136_checks", ck), ("ps1136_rtdecomp", rd), ("ps1136_groups", gr), ("ps1136_new", nw), ("ps1136_case", bc), ("ps1136_depth", bd), ("ps1136_funnel", fu), ("ps1136_newtrades", nt)):
        G.put(nm, df, E.DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    cols = ["id", "period", "group", "n", "sum_usd", "win_n", "win_avg", "loss_n", "loss_avg", "wl_ratio", "stops_n", "stops_usd", "stop_avg"]
    print(gr[gr.p == 3][cols].to_string(index=False))
    print(nw[nw.p == 3].T.to_string())
    print(bc[bc.p == 3][["id", "period", "case", "n", "sum_usd", "win_n", "loss_n", "stops_n", "stops_usd"]].to_string(index=False))
    print(bd[bd.p == 3][["id", "period", "depth_natr", "n", "sum_usd", "win_n", "loss_n", "stops_n", "stops_usd"]].to_string(index=False))
    print(fu.to_string(index=False))
    with open("/data/p42-tk832/ps1136_causes.md", "w", encoding="utf-8") as f:
        f.write(G.md(gr[cols + ["regime", "p"]]) + "\n\n" + G.md(nw) + "\n\n" + G.md(bc) + "\n\n" + G.md(bd) + "\n\n" + G.md(fu) + "\n")


if __name__ == "__main__":
    table()
    causes()
