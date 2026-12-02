#!/usr/bin/env python3
"""TK-832 second pass (PS-1135): the batch table and the causes. Reads the w2 batch (run.sh, var2.txt) and ready R0 outputs; seconds. Runs on srv (numpy, pandas).

  python3 second.py -> sqlite tables ps1135_cells, ps1135_days, ps1135_kinds, ps1135_outcome, ps1135_groups, ps1135_new, ps1135_funnel in /data/p42-tk832/tk832.sqlite;
                       markdown /data/p42-tk832/ps1135_tables.md, ps1135_causes.md

Regimes: x2 = E200 (primary, lat=200 ew=200 latx=200), x0 = E0 (latx=0), b = lat=4 latx=4 (reference). Ids: <regime>_<w1..w4>[p]; p = one position (p=1, reference column).
W1 = sw=2 swf=1; W2 = sw=2 swf=1 swc=1; W3 = sw=7 swf=1 swc=1; W4 = sw=1 swf=1 swc=1 (swr=60 swd=2 swt=0). R0 = ready R2 outputs (eval.py R0). Periods A / B, money x3, bootstrap, seed 832:
the functions of eval.py (first pass) are reused. Holm on 8 = the first-pass V1-V4 (p of A in E200, p=3, table ps1129_cells) + W1-W4. Outcome - PS-1135 items 1-3, mechanically.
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
E.BATCH = "/data/p42-tk832/w2"
RG = {"x2": "E200", "x0": "E0", "b": "lat4"}
WS = ["w1", "w2", "w3", "w4"]
WNAME = {"r0": "R0 = R2", "w1": "W1 sw=2 swf=1", "w2": "W2 sw=2 swf=1 swc=1", "w3": "W3 sw=7 swf=1 swc=1", "w4": "W4 sw=1 swf=1 swc=1"}
KEY = ["win", "sym", "sig_ms"]
CACHE = "/data/p42-tk621"


def vid(rg, v, pp):
    return f"{rg}_{v}" + ("p" if pp == 1 else "")


def agg(t):
    if len(t) == 0:
        return {"n": 0, "sum_usd": 0.0, "win_n": 0, "win_avg": 0.0, "loss_n": 0, "loss_avg": 0.0, "stops_n": 0, "stops_usd": 0.0}
    w, lo, s = t[t.usd > 0], t[t.usd < 0], t[t.kind == "stop"]
    return {"n": len(t), "sum_usd": float(t.usd.sum()), "win_n": len(w), "win_avg": float(w.usd.mean()) if len(w) else 0.0,
            "loss_n": len(lo), "loss_avg": float(lo.usd.mean()) if len(lo) else 0.0, "stops_n": len(s), "stops_usd": float(s.usd.sum())}


def table():
    rows, days, kind_rows = [], [], []
    for pp in (3, 1):
        for rg in RG:
            base = E.load(rg, "r0", pp)
            for v in ["r0"] + WS:
                t = base if v == "r0" else E.load(rg, v, pp)
                for per in ("A", "B"):
                    r, s = E.cell(t, None if v == "r0" else base, per)
                    r.update({"id": vid(rg, v, pp), "regime": RG[rg], "p": pp, "variant": WNAME[v]})
                    rows.append(r)
                    g = t[t.period == per].groupby("kind").usd.agg(["size", "sum"])
                    for k, x in g.iterrows():
                        kind_rows.append({"id": r["id"], "period": per, "kind": k, "n": int(x["size"]), "usd": float(x["sum"])})
                    for j, x in enumerate(s):
                        days.append((r["id"], per, str(G.PER_DAYS[per][j]), float(x)))
    cells = pd.DataFrame(rows)
    # Holm on 8 by one-sided p in A, E200, p=3: first-pass V1-V4 (stored) + W1-W4
    old = pd.read_sql("select id, period, p, p_one from ps1129_cells", sqlite3.connect(E.DB))
    ps = {f"V{i}": float(old[(old.id == f"x2_v{i}") & (old.period == "A") & (old.p == 3)].p_one.iloc[0]) for i in (1, 2, 3, 4)}
    for i, v in enumerate(WS, 1):
        x = cells[(cells.id == vid("x2", v, 3)) & (cells.period == "A")]
        ps[f"W{i}"] = float(x.p_one.iloc[0])
    order = sorted(ps.items(), key=lambda kv: kv[1])
    holm, run = {}, 0.0
    for rank, (k, p) in enumerate(order):
        run = max(run, min(1.0, p * (len(order) - rank)))
        holm[k] = run
    cells["p_holm8"] = cells.apply(lambda r: holm.get("W" + r["id"].split("_w")[1][0]) if ("_w" in r["id"] and r["id"].startswith("x2_") and r["id"][-1] != "p" and r["period"] == "A") else np.nan, axis=1)

    def c(rg, v, per, col, pp=3):
        x = cells[(cells.id == vid(rg, v, pp)) & (cells.period == per)]
        return float(x[col].iloc[0]) if len(x) else float("nan")

    out = []
    for i, v in enumerate(WS, 1):
        thr = {rg: (0.1 * c(rg, "r0", "A", "sum_usd") if c(rg, "r0", "A", "sum_usd") > 0 else 0.0) for rg in ("x2", "x0")}
        cand = (holm[f"W{i}"] < 0.05 and c("x2", v, "B", "delta_usd") > 0 and c("x0", v, "A", "delta_usd") > 0 and c("x0", v, "B", "delta_usd") > 0)
        ref = all(c(rg, v, "A", "d_hi") < thr[rg] for rg in ("x2", "x0"))
        mde = {rg: c(rg, v, "A", "mde80") for rg in ("x2", "x0")}
        blind = {rg: mde[rg] > abs(c(rg, "r0", "A", "sum_usd")) for rg in ("x2", "x0")}
        res = "candidate for forward check" if cand else ("refuted" if ref else "not seen")
        out.append({"variant": WNAME[v], "dA_E200": c("x2", v, "A", "delta_usd"), "ciA_E200": f"[{c('x2', v, 'A', 'd_lo'):.2f}; {c('x2', v, 'A', 'd_hi'):.2f}]", "p_E200": ps[f"W{i}"],
                    "holm8": holm[f"W{i}"], "dB_E200": c("x2", v, "B", "delta_usd"),
                    "dA_E0": c("x0", v, "A", "delta_usd"), "ciA_E0": f"[{c('x0', v, 'A', 'd_lo'):.2f}; {c('x0', v, 'A', 'd_hi'):.2f}]", "dB_E0": c("x0", v, "B", "delta_usd"),
                    "thr_E200": thr["x2"], "thr_E0": thr["x0"], "mde80_E200": mde["x2"], "mde80_E0": mde["x0"], "blind_E200": blind["x2"], "blind_E0": blind["x0"], "outcome": res,
                    "dA_lat4": c("b", v, "A", "delta_usd"), "dB_lat4": c("b", v, "B", "delta_usd")})
    out = pd.DataFrame(out)
    for nm, df in (("ps1135_cells", cells), ("ps1135_days", pd.DataFrame(days, columns=["id", "period", "day", "usd"])), ("ps1135_kinds", pd.DataFrame(kind_rows)), ("ps1135_outcome", out)):
        G.put(nm, df, E.DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    show = ["id", "period", "sum_usd", "pct_margin", "delta_usd", "d_lo", "d_hi", "p_one", "p_holm8", "n_trades", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd",
            "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "sharpe_day", "compound_pct", "days_pos", "days_neg"]
    print(cells[show].to_string(index=False))
    print(out.T.to_string())
    print("first-pass p (A, E200, p=3):", ps)
    with open("/data/p42-tk832/ps1135_tables.md", "w", encoding="utf-8") as f:
        f.write(G.md(cells[show]) + "\n\n" + G.md(pd.DataFrame(kind_rows)) + "\n\n" + G.md(out) + "\n")
    return ps


_cache = {}


def lows(w, sym):
    k = (w, sym)
    if k not in _cache:
        p = f"{CACHE}/{w}/cache/{sym}.b42"
        with open(p, "rb") as f:
            n = int.from_bytes(f.read(8)[4:8], "little")
        a = np.fromfile(p, dtype="<i8", offset=8, count=5 * n).reshape(5, n)
        _cache[k] = a[2].astype(float)
    return _cache[k]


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


def causes():
    groups, newrows, funnel, stoprows = [], [], [], []
    for rg in ("x2", "x0", "b"):
        r0 = E.load(rg, "r0", 3)
        k0 = set(map(tuple, r0[KEY].values))
        key_0 = pd.Series(list(map(tuple, r0[KEY].values)), index=r0.index)
        for v in WS:
            tv = E.load(rg, v, 3).merge(sweeps(rg, v, 3), on=KEY, how="left")
            is_new = tv.case.notna()
            key_v = pd.Series(list(map(tuple, tv[KEY].values)), index=tv.index)
            kv = set(map(tuple, tv[~is_new][KEY].values))
            new, other, common_v = tv[is_new], tv[~is_new & ~key_v.isin(k0)], tv[~is_new & key_v.isin(k0)]
            common_0, lost = r0[key_0.isin(kv)], r0[~key_0.isin(kv)]
            new = new.copy()
            new["delay_min"] = new.entry_min - new.ret_min
            new["bps"] = (new.entry_px_e8 - new.e_px) / new.e_px * 1e4
            # the first break of the same level already traded by R0 (same window, symbol, level; earlier signal)
            m0 = r0[["win", "sym", "level", "sig_ms", "kind", "usd"]].rename(columns={"sig_ms": "r0_sig_ms", "kind": "r0_kind", "usd": "r0_usd"})
            nm = new.merge(m0, on=["win", "sym", "level"], how="left")
            nm["r0_before"] = nm.r0_sig_ms.notna() & (nm.r0_sig_ms < nm.sig_ms)
            nm = nm.drop_duplicates(subset=KEY + ["r0_sig_ms"])
            # stops of the new trades: did the price touch the re-break level E (minute low <= E) from the entry minute up to the minute before the exit minute
            st = new[new.kind == "stop"]
            for _, x in st.iterrows():
                lo = lows(x.win, x.sym)
                a, b = int(x.entry_min), int(x.exit_min)
                before = bool(a < b and np.nanmin(lo[a:b]) <= x.e_px)
                incl = bool(np.nanmin(lo[a:b + 1]) <= x.e_px)
                stoprows.append({"regime": RG[rg], "id": vid(rg, v, 3), "win": x.win, "sym": x.sym, "period": x.period, "usd": x.usd, "delay_min": int(x.delay_min), "bps": float(x.bps),
                                 "touched_before_exit_min": before, "touched_incl_exit_min": incl})
            for per in ("A", "B"):
                g = {"new": new, "other_new": other, "common_V": common_v, "common_R0": common_0, "lost_R0": lost}
                for name, t in g.items():
                    a = agg(t[t.period == per])
                    a.update({"id": vid(rg, v, 3), "regime": RG[rg], "period": per, "group": name})
                    groups.append(a)
                nn = new[new.period == per]
                nb = nm[nm.period == per]
                row = {"id": vid(rg, v, 3), "regime": RG[rg], "period": per, "new_n": len(nn),
                       "delay_q10": float(nn.delay_min.quantile(.1)) if len(nn) else np.nan, "delay_med": float(nn.delay_min.median()) if len(nn) else np.nan,
                       "delay_q90": float(nn.delay_min.quantile(.9)) if len(nn) else np.nan,
                       "in_1_5_n": int(((nn.delay_min >= 1) & (nn.delay_min <= 5)).sum()), "in_1_5_share": float(((nn.delay_min >= 1) & (nn.delay_min <= 5)).mean()) if len(nn) else np.nan,
                       "in_1_5_usd": float(nn[(nn.delay_min >= 1) & (nn.delay_min <= 5)].usd.sum()), "after_5_usd": float(nn[nn.delay_min > 5].usd.sum()),
                       "bps_mean": float(nn.bps.mean()) if len(nn) else np.nan}
                same = nb[nb.r0_before]
                row.update({"same_level_n": len(same), "same_level_usd": float(same.usd.sum()), "same_level_r0_usd": float(same.r0_usd.sum()),
                            "same_level_r0_kinds": ",".join(f"{k}:{n}" for k, n in same.r0_kind.value_counts().items()),
                            "other_level_n": len(nb) - len(same), "other_level_usd": float(nb[~nb.r0_before].usd.sum())})
                newrows.append(row)
            s1, s2 = [0] * 11, [0] * 7
            for w in L.WIN:
                mj = json.load(open(f"{E.BATCH}/{w}/{vid(rg, v, 3)}/meta.json"))["short"]
                for i, x in enumerate(mj["sw_[pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals]"]):
                    s1[i] += x
                for i, x in enumerate(mj["sw_sig_[level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded]"]):
                    s2[i] += x
            f = {"id": vid(rg, v, 3), "regime": RG[rg]}
            f.update(dict(zip("pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals".split(","), s1)))
            f.update({"sig_" + k: x for k, x in zip("level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded".split(","), s2)})
            funnel.append(f)
    gr, nw, fu, sr = (pd.DataFrame(x) for x in (groups, newrows, funnel, stoprows))
    for nm, df in (("ps1135_groups", gr), ("ps1135_new", nw), ("ps1135_funnel", fu), ("ps1135_stops", sr)):
        G.put(nm, df, E.DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    cols = ["id", "period", "group", "n", "sum_usd", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd"]
    print(gr[gr.regime.isin(["E200", "E0"])][cols].to_string(index=False))
    print(nw.to_string(index=False))
    print(fu.to_string(index=False))
    if len(sr):
        print(sr.groupby(["id", "period"]).agg(n=("usd", "size"), usd=("usd", "sum"), touched=("touched_before_exit_min", "sum"), touched_incl=("touched_incl_exit_min", "sum")).to_string())
    with open("/data/p42-tk832/ps1135_causes.md", "w", encoding="utf-8") as f:
        f.write(G.md(gr[cols + ["regime"]]) + "\n\n" + G.md(nw) + "\n\n" + G.md(fu) + "\n\n" + G.md(sr) + "\n")


if __name__ == "__main__":
    table()
    causes()
