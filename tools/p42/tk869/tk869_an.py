#!/usr/bin/env python3
"""TK-869 analysis: (0) the owner's hypothesis «the bigger the price step, the lower the chance of a breakout» on ALL setups and on the traded ones,
(a) per-trade table, (b) per-coin table, (c) bucket tables (step%, step x activity, step x holeyness, mechanism), trial counter.

  /data/tk592/venv/bin/python tk869_an.py <features_all.csv> <orders.csv> <trades866.csv> <outdir>

Fixed BEFORE reading any P&L by bucket (see the card):
  step_pct = exchange step / last print before the signal x 100;  buckets = tertiles of the 436 traded trades (P&L tables) / quintiles + tertiles of the unique setups (breakout tables);
  activity = nc24 (prints in the 24 h before the signal) tertiles;  holeyness = h_any_24 tertiles;  NATR30 strata <= 3 % / > 3 %;  A1 = entry 01.01-30.06, A2 = 01.07-24.11 (GMT+4), F = 25.11+.
  kind: win = usd > 0, loss = non-stop usd <= 0, stop = kind 'stop'.  Money = page usd (engine pnl x 5, lev 5).  CI = day-block bootstrap (days of the entry, GMT+4), 4000 draws, seed 869.
  Breakout of a setup = a print <= level - 1 step (through the level) / <= level x (1 - 0.003) (first-take proxy) / <= level x (1 - NATR30) (1 x NATR30 beyond), within 60 min after the signal.
"""
import os
import sys

import numpy as np
import pandas as pd

F, O, T, OUT = sys.argv[1:5]
os.makedirs(OUT, exist_ok=True)
RNG = np.random.default_rng(869)
TRIALS = {"cells": 0, "tests": 0}
GMT4 = 4 * 3600 * 1000
A1_END = pd.Timestamp("2026-07-01")
F_START = pd.Timestamp("2026-11-25")


def per(ms):
    d = pd.to_datetime(ms + GMT4, unit="ms")
    return np.where(d < A1_END, "A1", np.where(d < F_START, "A2", "F"))


def day(ms):
    return pd.to_datetime(ms + GMT4, unit="ms").normalize()


def f2(x, n=1):
    return "" if x is None or (isinstance(x, float) and not np.isfinite(x)) else f"{x:.{n}f}".replace(".", ",")


# ------------------------------------------------------------------ load
feat = pd.read_csv(F)
orders = pd.read_csv(O)
t866 = pd.read_csv(T)
feat["tick_eff"] = feat["tick_gcd"].fillna(feat["tick_e8"])
orders = orders.rename(columns={"tick_e8": "tick_eng"})
tr = feat[feat.traded == 1].merge(orders.drop(columns=["sym", "entry_ms", "kind"]), left_on="trade_i", right_on="i", how="left")
tr = tr.merge(t866[["i", "usd", "kind", "entry_ms", "exit_ms", "natr30", "natr4h", "dur_s", "notional", "age_d"]].rename(columns={"natr30": "natr30_t", "kind": "exit_kind"}), left_on="trade_i", right_on="i", how="left", suffixes=("", "_t"))
tr["natr30"] = tr["natr30_t"].fillna(tr["natr30"])
tr["period"] = per(tr["entry_ms"].to_numpy())
tr["day"] = day(tr["entry_ms"].to_numpy())
tr["kind3"] = np.where(tr["exit_kind"] == "stop", "stop", np.where(tr["usd"] > 0, "win", "loss"))
tr["px"] = tr["level_e8"] * 1.003 / 1e8                      # price at the signal = level x (1 + e), e = 0,3 % (the entry trigger, within one step)
tr["step_pct"] = tr["tick_eff"] / 1e8 / tr["px"] * 100
tr["step_pct_file"] = tr["tick_e8"] / 1e8 / tr["px"] * 100
tr["step_pct_eng"] = tr["tick_eng"] / 1e8 / tr["px"] * 100
tr["e1_slip_t"] = (tr["e1_trig"] - tr["e1_fill"]) / tr["tick_eff"]
tr["exit_slip_t"] = tr["exit_slip_t"] * tr["tick_eng"] / tr["tick_eff"]
tr["step_bps"] = tr["step_pct"] * 100
tr["step_natr"] = tr["step_pct"] / tr["natr30"]
tr["ticks_zone"] = 0.3 / tr["step_pct"]
tr["ticks_stop"] = 2.5 / tr["step_pct"]
tr["ticks_px"] = 100 / tr["step_pct"]
tr["time"] = pd.to_datetime(tr["entry_ms"] + GMT4, unit="ms").dt.strftime("%d.%m %H:%M")
tr["hi_nat"] = np.where(tr["natr30"] > 3, ">3", "<=3")

# setups (first signal per level instance) for the breakout part
feat["step_pct"] = feat["tick_eff"] / 1e8 / (feat["level_e8"] * 1.003 / 1e8) * 100
feat["period"] = per(feat["sig_ms"].to_numpy())
feat["day"] = day(feat["sig_ms"].to_numpy())
feat["step_natr"] = feat["step_pct"] / feat["natr30"]
feat = feat.sort_values(["sym", "sig_ms"])
setups = feat.drop_duplicates(["sym", "level_e8", "lvl_id", "born"], keep="first").copy()
# the traded trade of a setup counts as the setup's signal row if it is the first or a later one: keep a flag
trd_set = feat[feat.traded == 1].drop_duplicates(["sym", "level_e8", "lvl_id", "born"])[["sym", "level_e8", "lvl_id", "born"]].assign(set_traded=1)
setups = setups.merge(trd_set, on=["sym", "level_e8", "lvl_id", "born"], how="left")
setups["set_traded"] = setups["set_traded"].fillna(0).astype(int)
for h in (60, 240):
    for nm in ("L", "thr", "tk", "nat"):
        setups[f"b_{nm}{h}"] = np.where(setups["out_ok"] == 1, (setups[f"t_{nm}"] <= h).astype(float), np.nan)
    setups[f"up{h}"] = np.where(setups["out_ok"] == 1, (setups["t_up"] <= h).astype(float), np.nan)
setups["upfirst60"] = np.where(setups["out_ok"] == 1, ((setups["t_up"] <= 60) & ~(setups["t_tk"] < setups["t_up"])).astype(float), np.nan)
setups["hi_nat"] = np.where(setups["natr30"] > 3, ">3", "<=3")
setups["dist_pct"] = 0.3
setups["dist_ticks"] = 0.003 * setups["level_e8"] / setups["tick_eff"]


def tert(s, cuts=None):
    if cuts is None:
        cuts = (s.quantile(1 / 3), s.quantile(2 / 3))
    return pd.cut(s, [-np.inf, cuts[0], cuts[1], np.inf], labels=["T1", "T2", "T3"]), cuts


def quint(s, cuts=None):
    if cuts is None:
        cuts = s.quantile([.2, .4, .6, .8]).tolist()
    return pd.cut(s, [-np.inf] + list(cuts) + [np.inf], labels=["Q1", "Q2", "Q3", "Q4", "Q5"]), cuts


def boot_diff(df, flag_a, flag_b, val, n=4000):
    """day-block bootstrap of mean(val | a) - mean(val | b)."""
    a, b = df[flag_a], df[flag_b]
    d = df.assign(a=a, b=b)
    days = d["day"].unique()
    g = {k: v for k, v in d.groupby("day")}
    sa = np.array([[(v[val][v.a]).sum(), v.a.sum(), (v[val][v.b]).sum(), v.b.sum()] for v in (g[k] for k in days)])
    out = []
    for _ in range(n):
        ix = RNG.integers(0, len(days), len(days))
        s = sa[ix].sum(0)
        if s[1] > 0 and s[3] > 0:
            out.append(s[0] / s[1] - s[2] / s[3])
    TRIALS["tests"] += 1
    return np.percentile(out, [2.5, 97.5]) if out else (np.nan, np.nan)


# ------------------------------------------------------------------ (0) hypothesis: breakout chance vs step
def share_tbl(df, by, outcome, label):
    rows = []
    for k, g in df.groupby(by, observed=True):
        v = g[outcome].dropna()
        rows.append({"cell": label, "bucket": k if not isinstance(k, tuple) else "/".join(map(str, k)), "n": len(v), "share": v.mean() * 100 if len(v) else np.nan})
        TRIALS["cells"] += 1
    return rows


S = setups[(setups["out_ok"] == 1) & np.isfinite(setups["step_pct"]) & (setups["period"] != "F")].copy()
sq, sq_cuts = quint(S["step_pct"])
S["sq"] = sq
S["st"], st_cuts = tert(S["step_pct"])
S["nct"], nc_cuts = tert(S["nc24"])
S["nq"], _ = quint(S["step_natr"])
lines = []
res = []
for oc in ("b_thr60", "b_tk60", "b_nat60", "b_tk240", "b_nat240", "upfirst60"):
    for sc, dfc in (("all", S), ("A1", S[S.period == "A1"]), ("A2", S[S.period == "A2"]), ("NATR<=3", S[S.hi_nat == "<=3"]), ("NATR>3", S[S.hi_nat == ">3"]),
                    ("A1 NATR<=3", S[(S.period == "A1") & (S.hi_nat == "<=3")]), ("A1 NATR>3", S[(S.period == "A1") & (S.hi_nat == ">3")]),
                    ("A2 NATR<=3", S[(S.period == "A2") & (S.hi_nat == "<=3")]), ("A2 NATR>3", S[(S.period == "A2") & (S.hi_nat == ">3")]),
                    ("act T1", S[S.nct == "T1"]), ("act T2", S[S.nct == "T2"]), ("act T3", S[S.nct == "T3"])):
        d = dfc.dropna(subset=[oc])
        if len(d) < 15:
            continue
        rho = d["step_pct"].rank().corr(d[oc].rank())
        top = d[d.sq == "Q5"][oc]
        bot = d[d.sq == "Q1"][oc]
        qs = [d[d.sq == q][oc].mean() * 100 if (d.sq == q).any() else np.nan for q in ("Q1", "Q2", "Q3", "Q4", "Q5")]
        ns = [int((d.sq == q).sum()) for q in ("Q1", "Q2", "Q3", "Q4", "Q5")]
        dd = d.assign(a=d.sq == "Q5", b=d.sq == "Q1")
        lo = hi = np.nan
        if ns[0] >= 8 and ns[4] >= 8:
            lo, hi = boot_diff(dd, "a", "b", oc, 2000)
        res.append({"outcome": oc, "scope": sc, "n": len(d), "rho_step": rho, "Q1_n": ns[0], "Q1": qs[0], "Q2_n": ns[1], "Q2": qs[1], "Q3_n": ns[2], "Q3": qs[2], "Q4_n": ns[3], "Q4": qs[3], "Q5_n": ns[4], "Q5": qs[4],
                    "Q5-Q1": qs[4] - qs[0], "ci_lo": lo * 100, "ci_hi": hi * 100})
        TRIALS["cells"] += 1
H = pd.DataFrame(res)
H.to_csv(f"{OUT}/hyp_breakout_by_step.csv", index=False)
# traded only
Tt = S[S.traded == 1]
res2 = []
for oc in ("b_thr60", "b_tk60", "b_nat60"):
    d = Tt.dropna(subset=[oc])
    res2.append({"outcome": oc, "n": len(d), "rho_step": d["step_pct"].rank().corr(d[oc].rank()),
                 **{q: (d[d.sq == q][oc].mean() * 100) for q in ("Q1", "Q2", "Q3", "Q4", "Q5")}, **{q + "_n": int((d.sq == q).sum()) for q in ("Q1", "Q2", "Q3", "Q4", "Q5")}})
pd.DataFrame(res2).to_csv(f"{OUT}/hyp_breakout_traded_only.csv", index=False)
with open(f"{OUT}/setups.csv", "w") as f:
    S.to_csv(f, index=False)
meta = {"sq_cuts": sq_cuts, "st_cuts": st_cuts, "nc_cuts": nc_cuts, "n_setups": len(S), "n_candidates": len(feat), "n_traded_setups": int(S.traded.sum())}

# exceptions: big-step setups (top quintile) that broke out well vs not
top = S[S.sq == "Q5"].copy()
top["broke"] = top["b_tk60"] == 1
cmp_cols = ["step_pct", "step_natr", "natr30", "nc24", "n60", "qv24", "h5_any_24", "h5_empty_24", "h_gapp_24", "dist_ticks"]
cmp = top.groupby("broke")[cmp_cols].median().T
cmp["n"] = ""
cmp.loc["n", :] = top.groupby("broke").size()
cmp.to_csv(f"{OUT}/exceptions_compare.csv")
ex = top[top.broke].sort_values("step_pct", ascending=False)
ex[["sym", "sig_ms", "period", "step_pct", "step_natr", "natr30", "nc24", "h5_any_24", "t_thr", "t_tk", "t_nat", "traded", "trade_i"]].to_csv(f"{OUT}/exceptions_big_step_broke.csv", index=False)

# ------------------------------------------------------------------ (a) per-trade table
tr["st"], cut_t = tert(tr["step_pct"])
tr["sq"], cut_q = quint(tr["step_pct"])
tr["nct"], cut_n = tert(tr["nc24"])
tr["ht"], cut_h = tert(tr["h5_any_24"])
tr["snt"], cut_sn = tert(tr["step_natr"])
meta.update({"trade_step_t_cuts": cut_t, "trade_step_q_cuts": cut_q, "trade_nc24_cuts": cut_n, "trade_hany_cuts": cut_h, "trade_stepnatr_cuts": cut_sn})
cols = ["i", "sym", "time", "period", "usd", "kind3", "exit_kind", "step_pct", "step_bps", "step_natr", "ticks_zone", "ticks_stop", "natr30", "nc24", "n60", "qv24",
        "h_empty_24", "h_flat_24", "h_small_24", "h_any_24", "h_gapc_24", "h_gapp_24", "h5_empty_24", "h5_flat_24", "h5_small_24", "h5_any_24",
        "h_empty_60", "h_flat_60", "h_small_60", "h_any_60", "h_gapc_60", "h_gapp_60", "h5_empty_60", "h5_flat_60", "h5_small_60", "h5_any_60",
        "e1_slip_t", "exit_slip_t", "take1_reached", "takes_filled", "lots_filled", "t_L", "t_thr", "t_tk", "t_nat", "t_up", "src", "e1_trig", "tick_eff", "tick_e8", "tick_eng", "step_pct_file", "step_pct_eng"]
tr[cols].sort_values("i").to_csv(f"{OUT}/trades_table.csv", index=False)


def agg(g):
    n = len(g)
    if n == 0:
        return {"n": 0}
    w = g[g.kind3 == "win"]
    l = g[g.kind3 == "loss"]
    s = g[g.kind3 == "stop"]
    r = {"n": n, "sum": g.usd.sum(), "mean": g.usd.mean(), "win_n": len(w), "win_avg": w.usd.mean() if len(w) else np.nan, "loss_n": len(l), "loss_avg": l.usd.mean() if len(l) else np.nan,
         "stop_n": len(s), "stop_sum": s.usd.sum(), "wo_best": g.usd.sum() - g.usd.max()}
    for p in ("A1", "A2", "F"):
        x = g[g.period == p]
        r[p + "_n"], r[p + "_sum"] = len(x), x.usd.sum()
    return r


def table(df, by, name):
    rows = []
    for k, g in df.groupby(by, observed=True):
        a = agg(g)
        a["bucket"] = k if not isinstance(k, tuple) else " | ".join(map(str, k))
        rows.append(a)
        TRIALS["cells"] += 1
    t = pd.DataFrame(rows)
    t = t[["bucket"] + [c for c in t.columns if c != "bucket"]]
    t.to_csv(f"{OUT}/{name}.csv", index=False)
    return t


tabs = {}
for nm, by in (("step_T", ["st"]), ("step_Q", ["sq"]), ("stepnatr_T", ["snt"])):
    tabs[nm] = table(tr, by, f"bk_{nm}")
    for hn in ("<=3", ">3"):
        tabs[f"{nm}_nat{hn}"] = table(tr[tr.hi_nat == hn], by, f"bk_{nm}_nat{hn.replace('<=', 'le').replace('>', 'gt')}")
tabs["step_x_act"] = table(tr, ["st", "nct"], "bk_step_x_act")
tabs["step_x_hole"] = table(tr, ["st", "ht"], "bk_step_x_hole")
for hn in ("<=3", ">3"):
    tabs[f"step_x_act_nat{hn}"] = table(tr[tr.hi_nat == hn], ["st", "nct"], f"bk_step_x_act_nat{hn.replace('<=', 'le').replace('>', 'gt')}")
    tabs[f"step_x_hole_nat{hn}"] = table(tr[tr.hi_nat == hn], ["st", "ht"], f"bk_step_x_hole_nat{hn.replace('<=', 'le').replace('>', 'gt')}")
for nm, by in (("act_T", ["nct"]), ("hole_T", ["ht"]), ("nat", ["hi_nat"])):
    tabs[nm] = table(tr, by, f"bk_{nm}")

# bootstrap CI of top-vs-bottom step tertile
tr["a"] = tr.st == "T3"
tr["b"] = tr.st == "T1"
ci = {}
for sc, d in (("all", tr), ("A1", tr[tr.period == "A1"]), ("A2", tr[tr.period == "A2"]), ("NATR<=3", tr[tr.hi_nat == "<=3"]), ("NATR>3", tr[tr.hi_nat == ">3"])):
    lo, hi = boot_diff(d, "a", "b", "usd", 4000)
    ci[sc] = (d[d.a].usd.mean() - d[d.b].usd.mean(), lo, hi, int(d.a.sum()), int(d.b.sum()))
pd.DataFrame(ci, index=["delta_mean", "lo", "hi", "n_T3", "n_T1"]).T.to_csv(f"{OUT}/ci_step_T3_vs_T1.csv")

# ------------------------------------------------------------------ mechanism by step tertile
mech = []
for k, g in tr.groupby("st", observed=True):
    s = g[g.kind3 == "stop"]
    mech.append({"bucket": k, "n": len(g), "step_pct_med": g.step_pct.median(), "ticks_zone_med": g.ticks_zone.median(), "ticks_stop_med": g.ticks_stop.median(),
                 "e1_slip_ticks_med": g.e1_slip_t.median(), "e1_slip_pct_med": g.e1_slip_pct.median(), "e1_slip_usd_sum": (g.e1_slip_pct / 100 * 1250 * g.lots_filled).sum(),
                 "stop_n": len(s), "stop_slip_ticks_med": s.exit_slip_t.median() if len(s) else np.nan, "stop_slip_pct_med": s.exit_slip_pct.median() if len(s) else np.nan,
                 "stop_slip_usd_sum": (s.exit_slip_pct / 100 * 1250 * s.lots_filled).sum() if len(s) else 0,
                 "stop_share": len(s) / len(g) * 100, "take1_reached_share": g.take1_reached.mean() * 100, "takes_per_trade": g.takes_filled.mean(),
                 "win_share": (g.kind3 == "win").mean() * 100, "lot2_share": (g.lots_filled == 2).mean() * 100,
                 "thr60": (g.t_thr <= 60).mean() * 100, "tk60": (g.t_tk <= 60).mean() * 100, "nat60": (g.t_nat <= 60).mean() * 100})
pd.DataFrame(mech).to_csv(f"{OUT}/mechanism_by_step.csv", index=False)

# ------------------------------------------------------------------ (b) per-coin table
rows = []
for sym, g in tr.groupby("sym"):
    a = agg(g)
    a["sym"] = sym
    a["step_pct_med"] = g.step_pct.median()
    a["step_pct_min"] = g.step_pct.min()
    a["step_pct_max"] = g.step_pct.max()
    a["nc24_med"] = g.nc24.median()
    a["h5_any_24_med"] = g.h5_any_24.median()
    a["natr30_med"] = g.natr30.median()
    a["h_gapp_24_med"] = g.h_gapp_24.median()
    rows.append(a)
coins = pd.DataFrame(rows).sort_values("sum")
coins = coins[["sym"] + [c for c in coins.columns if c != "sym"]]
coins.to_csv(f"{OUT}/coins_table.csv", index=False)

# ------------------------------------------------------------------ step sources agreement
sa = tr.assign(eq_file=(tr.tick_eff == tr.tick_e8), eq_eng=(tr.tick_eff == tr.tick_eng))
meta["step_agree"] = {"n": len(tr), "gcd_eq_file": int(sa.eq_file.sum()), "gcd_eq_engine": int(sa.eq_eng.sum()), "file_eq_engine": int((tr.tick_e8 == tr.tick_eng).sum())}
tr["st_file"], _ = tert(tr["step_pct_file"], cut_t)
tr["st_eng"], _ = tert(tr["step_pct_eng"], cut_t)
meta["tertile_changes_vs_file"] = int((tr.st.astype(str) != tr.st_file.astype(str)).sum())
meta["tertile_changes_vs_engine"] = int((tr.st.astype(str) != tr.st_eng.astype(str)).sum())
table(tr, ["st_file"], "bk_step_T_file")
table(tr, ["st_eng"], "bk_step_T_eng")
# ------------------------------------------------------------------ report
meta["trials"] = TRIALS
import json  # noqa: E402

json.dump(meta, open(f"{OUT}/meta.json", "w"), indent=1, default=lambda o: float(o) if isinstance(o, (np.floating, np.integer)) else str(o))
tr.to_pickle(f"{OUT}/tr.pkl")
S.to_pickle(f"{OUT}/S.pkl")
print("done", meta)

# ------------------------------------------------------------------ extra: absolute step edges (bps) and the finest-step quintile (added after the first look: «ебаный шаг» = the tail)
EDGES = [0, 1, 2, 3, 5, 100]
LAB = ["<1", "1-2", "2-3", "3-5", ">=5"]
S["sb"] = pd.cut(S["step_pct"] * 100, EDGES, labels=LAB, right=False)
tr["sb"] = pd.cut(tr["step_pct"] * 100, EDGES, labels=LAB, right=False)
rows = []
for k, g in S.groupby("sb", observed=True):
    r = {"bps": k, "n_setups": len(g)}
    for oc in ("b_L60", "b_thr60", "b_tk60", "b_nat60", "b_tk240", "upfirst60"):
        r[oc] = g[oc].mean() * 100
    for p in ("A1", "A2"):
        x = g[g.period == p]
        r[f"tk60_{p}_n"], r[f"tk60_{p}"] = len(x), x["b_tk60"].mean() * 100
        r[f"nat60_{p}"] = x["b_nat60"].mean() * 100
    rows.append(r)
    TRIALS["cells"] += 1
pd.DataFrame(rows).to_csv(f"{OUT}/hyp_breakout_by_bps.csv", index=False)
tb = table(tr, ["sb"], "bk_step_bps")
for hn in ("<=3", ">3"):
    table(tr[tr.hi_nat == hn], ["sb"], f"bk_step_bps_nat{hn.replace('<=', 'le').replace('>', 'gt')}")
# Q1 (finest step) deep dive
q1 = tr[tr.sq == "Q1"].copy()
q1.groupby("sym").agg(n=("usd", "size"), sum=("usd", "sum"), stops=("kind3", lambda s: (s == "stop").sum()), step_bps=("step_bps", "median"), natr30=("natr30", "median"), px=("px", "median")).sort_values("sum").to_csv(f"{OUT}/q1_coins.csv")
q1r = tr[tr.sq != "Q1"]
dq = {"Q1_n": len(q1), "Q1_sum": q1.usd.sum(), "rest_n": len(q1r), "rest_sum": q1r.usd.sum()}
lo, hi = boot_diff(tr.assign(a=tr.sq == "Q1", b=tr.sq != "Q1"), "a", "b", "usd", 4000)
dq.update({"delta_mean_Q1_vs_rest": q1.usd.mean() - q1r.usd.mean(), "ci_lo": lo, "ci_hi": hi})
for p in ("A1", "A2"):
    a, b = q1[q1.period == p], q1r[q1r.period == p]
    dq[f"{p}_Q1_n"], dq[f"{p}_Q1_sum"], dq[f"{p}_Q1_mean"], dq[f"{p}_rest_mean"] = len(a), a.usd.sum(), a.usd.mean(), b.usd.mean()
for hn in ("<=3", ">3"):
    a, b = q1[q1.hi_nat == hn], q1r[q1r.hi_nat == hn]
    dq[f"nat{hn}_Q1_n"], dq[f"nat{hn}_Q1_sum"], dq[f"nat{hn}_Q1_mean"], dq[f"nat{hn}_rest_mean"] = len(a), a.usd.sum(), a.usd.mean(), b.usd.mean()
dq["Q1_wo_best"] = q1.usd.sum() - q1.usd.max()
dq["Q1_wo_3worst_stops"] = q1[q1.kind3 != "stop"].usd.sum()
dq["Q1_price_med"] = q1.px.median()
dq["Q1_natr_med"] = q1.natr30.median()
dq["rest_natr_med"] = q1r.natr30.median()
pd.Series(dq).to_csv(f"{OUT}/q1_vs_rest.csv")
# model cost: a real market sell crosses at least one step; the engine fills at 1 bp
tr["model_extra_bps"] = np.maximum(0.0, tr["step_bps"] - 1.0)       # (1 step - 1 bp) if one step of cost is paid
tr["model_extra_usd"] = tr["model_extra_bps"] / 1e4 * 1250 * tr["lots_filled"]
pd.DataFrame(tr.groupby("st", observed=True).agg(n=("usd", "size"), step_bps_med=("step_bps", "median"), extra_bps_med=("model_extra_bps", "median"), extra_usd_sum=("model_extra_usd", "sum"))).to_csv(f"{OUT}/model_entry_cost.csv")
# stops by step
tr[tr.kind3 == "stop"][["i", "sym", "time", "usd", "step_bps", "natr30", "nc24", "h5_any_24", "exit_slip_t", "sb"]].sort_values("usd").to_csv(f"{OUT}/stops_named.csv", index=False)
# top / bottom trades of the big-step tertile and the finest quintile
tr[tr.st == "T3"].sort_values("usd")[["i", "sym", "time", "usd", "kind3", "step_bps", "natr30", "nc24", "h5_any_24", "t_tk", "t_up"]].to_csv(f"{OUT}/T3_trades.csv", index=False)
meta["trials"] = TRIALS
json.dump(meta, open(f"{OUT}/meta.json", "w"), indent=1, default=lambda o: float(o) if isinstance(o, (np.floating, np.integer)) else str(o))
tr.to_pickle(f"{OUT}/tr.pkl")
S.to_pickle(f"{OUT}/S.pkl")
print("extra done", TRIALS)

# ------------------------------------------------------------------ extra 2: breakout chance in 2D (step tertile x activity / x holeyness) on ALL setups
S["ht"], hcuts = tert(S["h5_any_24"])
meta["setup_hany_cuts"] = hcuts
rows = []
for axis, nm in (("nct", "act"), ("ht", "hole")):
    for (a, b), g in S.groupby(["st", axis], observed=True):
        r = {"axis": nm, "step_T": a, f"{nm}_T": b, "n": len(g)}
        for oc in ("b_thr60", "b_tk60", "b_nat60"):
            r[oc] = g[oc].mean() * 100
        for p in ("A1", "A2"):
            x = g[g.period == p]
            r[f"tk60_{p}_n"], r[f"tk60_{p}"] = len(x), x["b_tk60"].mean() * 100
        rows.append(r)
        TRIALS["cells"] += 1
pd.DataFrame(rows).to_csv(f"{OUT}/hyp_breakout_2d.csv", index=False)
# the big-step setups that did NOT break out (first-take proxy, 60 min) and the ones that broke out hardest
big = S[S.step_pct * 100 >= 2.8].copy()
big["broke_tk60"] = big.b_tk60
big.sort_values("step_pct", ascending=False)[["sym", "sig_ms", "period", "step_pct", "step_natr", "natr30", "nc24", "h5_any_24", "h_gapp_24", "b_thr60", "b_tk60", "b_nat60", "t_tk", "t_up", "traded", "trade_i"]].to_csv(f"{OUT}/big_step_setups.csv", index=False)
# per-coin breakout rate for big-step coins (>= 2.8 bps)
bc = big.groupby("sym").agg(n=("b_tk60", "size"), tk60=("b_tk60", "mean"), thr60=("b_thr60", "mean"), nat60=("b_nat60", "mean"), step_bps=("step_pct", lambda s: s.median() * 100), natr30=("natr30", "median"), nc24=("nc24", "median"), h5=("h5_any_24", "median")).sort_values(["tk60", "n"])
bc.to_csv(f"{OUT}/big_step_coins_breakout.csv")
meta["trials"] = TRIALS
json.dump(meta, open(f"{OUT}/meta.json", "w"), indent=1, default=lambda o: float(o) if isinstance(o, (np.floating, np.integer)) else str(o))
S.to_pickle(f"{OUT}/S.pkl")
print("extra2 done", TRIALS)
