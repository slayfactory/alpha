#!/usr/bin/env python3
"""TK-846 stage 1 (PS-1142 steps 6-7): assemble the fold scores, the pipeline gates (plant, shuffled), the arithmetic / cap-simulation tests of (b) and (a'),
controls, information test, per-fold tables, decisions for the engine. Nothing is tuned: every rule is in PS-1142 / PS-1143.
  python3 stage1.py [workers=7] [only=gates|real|all]   -> /data/p42-tk846/{stage1_<only>.json, decisions.npz (real), tk846.sqlite (tables s1_*)}
"""
import datetime as dt
import json
import multiprocessing as mp
import os
import sqlite3
import sys
import time

import numpy as np
import pandas as pd
from scipy.stats import norm, rankdata

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, "/data/p42-tk845/code")
sys.path.insert(0, "/data/p42-tk822/code")
import fit as F  # noqa: E402  (fold_rows, X_NAMES; the fit driver is guarded by __main__)
import lib822 as L  # noqa: E402
from gates import sim_engine_rules  # noqa: E402
from lib846 import *  # noqa: E402,F401

OUT = "/data/p42-tk846"
FD = os.environ.get("TK846_FD", f"{OUT}/fits")  # TK846_* overrides exist only for the smoke run on fake scores
TAG = os.environ.get("TK846_TAG", "")
NW = int(sys.argv[1]) if len(sys.argv) > 1 else 7
ONLY = sys.argv[2] if len(sys.argv) > 2 else "all"
K_PRIMARY = json.load(open("/data/p42-tk845/ktable.json"))["chosen"]["K"]  # 100 (PS-1143)
K_DESC = 5
K_R2RATE = 1.37
NDRAW_PERM, NDRAW_RAND = int(os.environ.get("TK846_NPERM", 20000)), int(os.environ.get("TK846_NRAND", 1000))
TEST_WINS = ["m04", "m05", "m06", "wa", "wb", "wc", "n1"]

M = pd.read_pickle(f"{OUT}/meta.pkl")
N = len(M)
WF = pd.date_range("2026-04-01", "2026-11-24").date
NWF = len(WF)
dpos = {str(d): i for i, d in enumerate(WF)}
DIDX = np.array([dpos.get(s, -1) for s in M.day.values])
assert (DIDX[M.month.isin(TEST).values] >= 0).all()
A_DAYS = np.array([d <= dt.date(2026, 9, 24) for d in WF])  # A-part 01.04-24.09 (177 days), B 25.09-24.11 (61)
BASE = M.base_pass.values == 1
GROUP = ((M.sig_min_hour.values >= G_LO) & (M.sig_min_hour.values < G_HI))
SIM = pd.DataFrame({"sig_ms": M.sig_abs.values, "dist_e8": M.dist_e8.values, "sym": M.sym.values, "level": M.level.values, "exit_ms": M.exit_abs.values,
                    "usd": M.y.values, "stop": M.y_stop.values.astype(bool), "has_y": (M.no_fill.values == 0)})
RES = {"K_primary": K_PRIMARY, "n_rows": int(N), "wf_days": NWF}


def cap(idx):
    """Replica of the engine's portfolio rules over the picked rows -> (day series over the WF days by signal day, number of trades, trades frame)."""
    t, _ = sim_engine_rules(SIM.iloc[np.asarray(idx)])
    return day_series(DIDX[t.index.values], t.usd.values, NWF), len(t), t


# ---------------------------------------------------------------- R2 trades (stored engine run, xp=2, p=3, the TK-842 day map)
def load_r2():
    fr = []
    for w in TEST_WINS:
        tr = pd.read_csv(f"/data/p42-tk834/batch/{w}/r0_x2/short-trades.csv")
        tr["day"] = pd.to_datetime(tr.entry_ms + L.t0_ms(w), unit="ms").dt.date
        lo, hi = L.WIN[w][1], L.WIN[w][2]
        tr = tr[(tr.day >= dt.date.fromisoformat(lo)) & (tr.day <= dt.date.fromisoformat(hi))].copy()
        tr["win"] = w
        fr.append(tr)
    r = pd.concat(fr, ignore_index=True)
    r["y"] = r.net * 3.0
    r = r[(r.day >= WF[0]) & (r.day <= WF[-1])]
    key = M[["win", "sym", "level", "sig_ms"]].copy()
    key["row"] = np.arange(N)
    r = r.merge(key, on=["win", "sym", "level", "sig_ms"], how="left")
    n_un = int(r.row.isna().sum())
    r = r[r.row.notna()].copy()
    r["row"] = r.row.astype(int)
    r["month"] = M.month.values[r.row.values]
    r["group"] = GROUP[r.row.values]
    r["yp"] = r.y - PLANT_USD * r.group
    r["stop"] = (r.kind == "stop")
    return r.reset_index(drop=True), n_un


R2, R2_UNMATCHED = load_r2()
RES["r2"] = {"trades": int(len(R2)), "unmatched_to_candidates": R2_UNMATCHED, "stops": int(R2.stop.sum()), "sum_usd": float(R2.y.sum()), "stops_usd": float(R2.y[R2.stop].sum()),
             "group_trades": int(R2.group.sum()), "gate_labels_vs_engine_max_abs_usd": float(np.abs(R2.y.values - M.y.values[R2.row.values]).max())}


def assemble(variant, head, seeds):
    sc = {}
    for i in range(len(TEST)):
        vs, ts = [], []
        for s in seeds:
            z = np.load(f"{FD}/{variant}_{head}_f{i}_s{s}.npz")
            vs.append(z["val_score"][0].astype(float))
            ts.append(z["test_score"][0].astype(float))
            va, te = z["val_idx"], z["test_idx"]
        sc[i] = (va, te, np.array(vs), np.array(ts))
    return sc


def b_test(flag, ycol, seed_tag, n=NDRAW_PERM):
    """Arithmetic dSigma of skipping the flagged R2 trades, the permutation p (random skip sets of the same size per test month), the percentile band of the null."""
    sk = flag[R2.row.values]
    obs = float(-R2[ycol].values[sk].sum())
    ys, sizes = [], []
    for m in TEST:
        mm = (R2.month.values == m)
        ys.append(R2[ycol].values[mm])
        sizes.append(int(sk[mm].sum()))
    dist = perm_dist(ys, sizes, n=n, seed=SEED * 100 + seed_tag)
    return {"d_sigma": obs, "p": perm_p(obs, dist), "n_skipped": int(sk.sum()), "n_stops_skipped": int((sk & R2.stop.values).sum()), "null_lo": float(np.quantile(dist, 0.005)),
            "null_hi": float(np.quantile(dist, 0.995)), "null_mean": float(dist.mean()), "inside99": bool(np.quantile(dist, 0.005) <= obs <= np.quantile(dist, 0.995)),
            "skipped_sum_y": float(R2[ycol].values[sk].sum()), "sizes_by_month": dict(zip(TEST, sizes))}


# random-pick portfolios (cap simulation) in parallel ---------------------------------------------------------------
def rb_chunk(a):
    tag, test_idx, p_vec, chunk, nd = a
    rng = np.random.default_rng([SEED, tag, chunk])
    acc = np.zeros(NWF)
    tot, ntr = [], []
    for _ in range(nd):
        idx = test_idx[rng.random(len(test_idx)) < p_vec]
        dv, n, _t = cap(idx)
        acc += dv
        tot.append(float(dv.sum()))
        ntr.append(n)
    return tag, acc, tot, ntr


def rate_vector(pick):
    """Per test month the share of rows the model picked; the random picks take the same share (same rate)."""
    test_idx = np.flatnonzero(M.month.isin(TEST).values)
    pv = np.zeros(len(test_idx))
    mon = M.month.values[test_idx]
    for m in TEST:
        mm = mon == m
        pv[mm] = pick[test_idx[mm]].sum() / mm.sum()
    return test_idx, pv


def run_baselines(picks, pool):
    """picks: dict tag-name -> PICK; returns dict name -> {'mean_day', 'totals', 'ntr'} with NDRAW_RAND random portfolios at the same monthly rate."""
    jobs, names = [], list(picks)
    per = NDRAW_RAND // 5
    for k, nm in enumerate(names):
        ti, pv = rate_vector(picks[nm])
        for c in range(5):
            jobs.append((k + 1, ti, pv, c, per))
    acc = {k + 1: [np.zeros(NWF), [], []] for k in range(len(names))}
    for tag, a, tot, ntr in pool.imap_unordered(rb_chunk, jobs):
        acc[tag][0] += a
        acc[tag][1] += tot
        acc[tag][2] += ntr
    return {nm: {"mean_day": acc[k + 1][0] / NDRAW_RAND, "totals": np.array(acc[k + 1][1]), "ntr": float(np.mean(acc[k + 1][2]))} for k, nm in enumerate(names)}


def a_test(pick, base):
    """Ordering test of (a'): cap simulation of the picks against random picks at the same rate; p = 1 - Phi(dSigma / SD), SD of the paired day series by the day block bootstrap."""
    dv, n, t = cap(np.flatnonzero(pick))
    d = dv - base["mean_day"]
    bs = boot_sums(d, 20000, SEED)
    sd = float(bs.std())
    ds = float(d.sum())
    tot = base["totals"]
    return {"model_sum": float(dv.sum()), "model_trades": int(n), "random_mean_sum": float(base["mean_day"].sum()), "random_trades": base["ntr"], "d_sigma": ds, "sd": sd,
            "p": float(1 - norm.cdf(ds / sd)) if sd > 0 else float("nan"), "boot_lo": float(np.quantile(bs, 0.025)), "boot_hi": float(np.quantile(bs, 0.975)),
            "model_sum_A": float(dv[A_DAYS].sum()), "model_sum_B": float(dv[~A_DAYS].sum()), "d_sigma_A": float(d[A_DAYS].sum()), "d_sigma_B": float(d[~A_DAYS].sum()),
            "rand_lo99": float(np.quantile(tot, 0.005)), "rand_hi99": float(np.quantile(tot, 0.995)), "inside99": bool(np.quantile(tot, 0.005) <= dv.sum() <= np.quantile(tot, 0.995)),
            "picks": int(pick.sum()), "day_series": dv.tolist()}, t


# single feature controls ---------------------------------------------------------------------------------------------
def best_feature(Xtr, lab, kind):
    best = (0.0, -1)
    for j in range(Xtr.shape[1]):
        c = Xtr[:, j]
        ok = ~np.isnan(c)
        if ok.sum() < 1000 or np.nanmin(c) == np.nanmax(c):
            continue
        if kind == "rho":
            v = float(np.corrcoef(rankdata(c[ok]), rankdata(lab[ok]))[0, 1])
        else:
            v = auc(c[ok], lab[ok]) - 0.5
        if abs(v) > abs(best[0]):
            best = (v, j)
    return best


def fc_fold(i):
    """One fold of the single-feature controls: best Spearman feature with y for (a'), best AUC feature with y_stop for (b); sign fixed in training; NaN never picks / flags."""
    Xmm = np.load(f"{OUT}/X.npy", mmap_mode="r")
    tr, va, te, _ = F.fold_rows(M, i)
    Xtr = np.asarray(Xmm[tr])
    rho, ja = best_feature(Xtr, M.y.values[tr], "rho")
    ac, jb = best_feature(Xtr, M.y_stop.values[tr], "auc")
    del Xtr
    sa = np.sign(rho)
    xa_v = np.asarray(Xmm[va, ja]).astype(float)
    xa_t = np.asarray(Xmm[te, ja]).astype(float)
    v = np.where(np.isnan(xa_v), -np.inf, sa * xa_v)
    t = np.where(np.isnan(xa_t), -np.inf, sa * xa_t)
    kv = int(round(K_PRIMARY * len(np.unique(M.day.values[va]))))
    th = np.sort(v)[len(v) - kv]
    pick_rows = te[t >= th]
    sb = np.sign(ac)
    xv = sb * np.asarray(Xmm[va, jb]).astype(float)
    xt = sb * np.asarray(Xmm[te, jb]).astype(float)
    bv = BASE[va] & ~np.isnan(xv)
    thr = np.quantile(xv[bv], 1 - Q_STOP)
    flag_rows = te[BASE[te] & ~np.isnan(xt) & (xt > thr)]
    return i, pick_rows, flag_rows, {"fold": i, "month": TEST[i], "a_feature": F.X_NAMES[ja], "a_rho": rho, "b_feature": F.X_NAMES[jb], "b_auc_minus_half": ac}


def feature_controls(pool=None):
    """Cached in featctl.npz / featctl.json (featctl.py runs it ahead of the fits, it needs no fit)."""
    if os.path.exists(f"{OUT}/featctl.npz"):
        z = np.load(f"{OUT}/featctl.npz")
        return z["pick"], z["flag"], json.load(open(f"{OUT}/featctl.json"))
    pick = np.zeros(N, bool)
    flag = np.zeros(N, bool)
    info = []
    res = pool.map(fc_fold, range(len(TEST))) if pool is not None else [fc_fold(i) for i in range(len(TEST))]
    for i, pr, fr, inf in sorted(res, key=lambda x: x[0]):
        pick[pr] = True
        flag[fr] = True
        info.append(inf)
    np.savez(f"{OUT}/featctl.npz", pick=pick, flag=flag)
    json.dump(info, open(f"{OUT}/featctl.json", "w"), indent=1, default=str)
    return pick, flag, info


def info_test(sc_h):
    """Information test: mean over test days of the Spearman correlation of the Huber score and y over all candidates of the day; t by the day block bootstrap."""
    sc = np.full(N, np.nan)
    for i in range(len(TEST)):
        va, te, v, t = fold_scores(sc_h, i, "mean")
        sc[te] = t
    rho = np.full(NWF, np.nan)
    for d in range(NWF):
        m = DIDX == d
        if m.sum() > 20:
            rho[d] = np.corrcoef(rankdata(sc[m]), rankdata(M.y.values[m]))[0, 1]
    ok = ~np.isnan(rho)
    v = rho[ok]
    bs = boot_sums(v, 20000, SEED) / len(v)
    return {"mean_rho": float(v.mean()), "sd": float(bs.std()), "t": float(v.mean() / bs.std()), "days": int(ok.sum()), "frac_pos_days": float((v > 0).mean())}


def fits_table():
    rows = []
    for fn in sorted(os.listdir(FD)):
        if not fn.endswith(".json"):
            continue
        j = json.load(open(f"{FD}/{fn}"))
        f = j["fits"][0]
        rows.append({"tag": j["tag"], "variant": j["variant"], "head": j["head"], "fold": j["fold"], "test_month": j["test_month"], "seed": f["seed"], "trees": f["trees"], "iterations_run": f["iterations_run"],
                     "bound_flag": ",".join(f["bound_flag"]), "seconds": f["seconds"], "best_val_loss": f["best_val_loss"], "rows_train": j["rows"]["train"], "rows_val": j["rows"]["val"], "rows_test": j["rows"]["test"],
                     "bp_train": j["base_pass_rows"]["train"], "bp_val": j["base_pass_rows"]["val"], "bp_test": j["base_pass_rows"]["test"], "stops_train": j["stops"]["train"], "stops_val": j["stops"]["val"],
                     "stops_train_bp": j["stops"]["train_base_pass"], "stops_val_bp": j["stops"]["val_base_pass"], "delta": j["delta"], "latest_train_exit_vs_limit_h": j["purge_check"]["latest_train_exit_vs_limit_h"],
                     "latest_val_exit_vs_limit_h": j["purge_check"]["latest_val_exit_vs_limit_h"]})
    return pd.DataFrame(rows)


def main():
    t0 = time.time()
    db = sqlite3.connect(f"{OUT}/tk846.sqlite")
    ft = fits_table()
    ft.to_sql("s1_fits" + TAG, db, if_exists="replace", index=False)
    RES["fits"] = {"n": int(len(ft)), "seconds_sum": float(ft.seconds.sum()), "bound_flagged": int((ft.bound_flag != "").sum()),
                   "by_variant_head": {f"{v}_{h}": {"n": int(len(g)), "trees_mean": float(g.trees.mean()), "trees_min": int(g.trees.min()), "trees_max": int(g.trees.max()), "sec_mean": float(g.seconds.mean())}
                                       for (v, h), g in ft.groupby(["variant", "head"])}}
    seeds = [1, 2, 3, 4, 5]
    do_gates, do_real = ONLY in ("gates", "all"), ONLY in ("real", "all")
    S = {}
    if do_real:
        S[("real", "huber")] = assemble("real", "huber", seeds)
        S[("real", "stop")] = assemble("real", "stop", seeds)
    print("assembled", round(time.time() - t0), flush=True)
    with mp.Pool(NW) as pool:
        if do_gates:
            S[("plant", "huber")] = assemble("plant", "huber", seeds)
            S[("plant", "stop")] = assemble("plant", "stop", seeds)
            SH = {(h, s): assemble("shuf", h, [s]) for h in ("huber", "stop") for s in seeds}
            # -------------------------------------------- gate: plant (i) AUC of the group among WF base_pass rows, (ii) (b) on planted labels
            gate = {}
            for h in ("huber", "stop"):
                sc = np.full(N, np.nan)
                for i in range(len(TEST)):
                    va, te, v, t = fold_scores(S[("plant", h)], i, "mean")
                    sc[te] = t
                m = BASE & M.month.isin(TEST).values
                x = sc[m] if h == "stop" else -sc[m]
                gate[f"auc_group_{h}"] = auc(x, GROUP[m])
                gate["base_pass_rows_wf"] = int(m.sum())
            flag_p, info_p = decide_b(M, S[("plant", "stop")], "mean")
            gate["plant_b"] = b_test(flag_p, "yp", 1)
            gate["plant_b"]["flag_info"] = info_p
            gate["plant_pass_i"] = bool(gate["auc_group_huber"] >= 0.90 and gate["auc_group_stop"] >= 0.90)
            gate["plant_pass_ii"] = bool(gate["plant_b"]["p"] < 0.025 and gate["plant_b"]["d_sigma"] > 0)
            RES["gate_plant"] = gate
            print("plant gate", {k: gate[k] for k in ("auc_group_huber", "auc_group_stop", "plant_pass_i", "plant_pass_ii")}, round(time.time() - t0), flush=True)
            # -------------------------------------------- gate: shuffled labels: (b) arithmetic inside the central 99 % of random skip sets; (a') cap sum inside the central 99 % of random portfolios
            shuf = {"b": {}, "a": {}}
            sh_picks = {}
            for s in seeds:
                fl, _ = decide_b(M, SH[("stop", s)], 0)
                shuf["b"][s] = b_test(fl, "y", 10 + s)
                pk, _ = decide_a(M, SH[("huber", s)], 0, K_PRIMARY)
                sh_picks[f"shuf{s}"] = pk
            bl_sh = run_baselines(sh_picks, pool)
            for s in seeds:
                r, _ = a_test(sh_picks[f"shuf{s}"], bl_sh[f"shuf{s}"])
                r.pop("day_series")
                shuf["a"][s] = r
            RES["gate_shuffled"] = {"b": shuf["b"], "a": shuf["a"], "pass_b": bool(all(v["inside99"] for v in shuf["b"].values())), "pass_a": bool(all(v["inside99"] for v in shuf["a"].values()))}
            print("shuffled gate", RES["gate_shuffled"]["pass_b"], RES["gate_shuffled"]["pass_a"], round(time.time() - t0), flush=True)
        json.dump(RES, open(f"{OUT}/stage1_{ONLY}{TAG}.json", "w"), indent=1, default=str)
        if not do_real:
            return
        # ------------------------------------------------ real (b)
        flag, info_b = decide_b(M, S[("real", "stop")], "mean")
        rb = b_test(flag, "y", 100)
        rb["flag_info"] = info_b
        rb["share_by_month"] = {x["month"]: x["flagged"] / max(x["test_base_pass"], 1) for x in info_b}
        rb["wf_share"] = float(sum(x["flagged"] for x in info_b) / sum(x["test_base_pass"] for x in info_b))
        rb["rule_ran"] = bool(0.05 <= rb["wf_share"] <= 0.20)
        rb["auc_stop_bp_rows"] = auc(np.concatenate([fold_scores(S[("real", "stop")], i, "mean")[3][BASE[fold_scores(S[("real", "stop")], i, "mean")[1]]] for i in range(8)]),
                                     np.concatenate([M.y_stop.values[fold_scores(S[("real", "stop")], i, "mean")[1]][BASE[fold_scores(S[("real", "stop")], i, "mean")[1]]] for i in range(8)]))
        rb["auc_stop_r2_trades"] = None
        sc_r2 = np.full(N, np.nan)
        for i in range(8):
            va, te, v, t = fold_scores(S[("real", "stop")], i, "mean")
            sc_r2[te] = t
        rb["auc_stop_r2_trades"] = auc(sc_r2[R2.row.values], R2.stop.values)
        rb["seeds_d_sigma"] = []
        for j in range(5):
            fj, _ = decide_b(M, S[("real", "stop")], j)
            rb["seeds_d_sigma"].append(b_test(fj, "y", 200 + j, n=2000)["d_sigma"])
        # Huber score applied to (b), descriptive: reject the 10 % lowest Huber scores among base_pass
        fh = np.zeros(N, bool)
        for i in range(8):
            va, te, v, t = fold_scores(S[("real", "huber")], i, "mean")
            thr = np.quantile(v[BASE[va]], Q_STOP)
            fh[te[BASE[te] & (t < thr)]] = True
        rb["huber_on_b_d_sigma"] = b_test(fh, "y", 300)["d_sigma"]
        RES["b"] = rb
        print("(b) real", {k: rb[k] for k in ("d_sigma", "p", "n_skipped", "wf_share")}, round(time.time() - t0), flush=True)
        # ------------------------------------------------ real (a')
        picks = {"a100": decide_a(M, S[("real", "huber")], "mean", K_PRIMARY)[0], "a5": decide_a(M, S[("real", "huber")], "mean", K_DESC)[0], "a137": decide_a(M, S[("real", "huber")], "mean", K_R2RATE)[0]}
        info_a = {k: decide_a(M, S[("real", "huber")], "mean", kk)[1] for k, kk in (("a100", K_PRIMARY), ("a5", K_DESC), ("a137", K_R2RATE))}
        pk_f, fl_f, info_f = feature_controls(pool)
        picks["feat100"] = pk_f
        print("feature controls done", round(time.time() - t0), flush=True)
        bl = run_baselines(picks, pool)
        ra = {}
        for k in picks:
            r, tr = a_test(picks[k], bl[k])
            ra[k] = r
            if k == "a100":
                tr["month"] = M.month.values[tr.index.values]
                RES["a100_trades_by_month"] = tr.groupby("month").agg(n=("usd", "size"), usd=("usd", "sum")).reset_index().to_dict("records")
        for k in ("a100", "a5", "a137"):
            ra[k]["picks_info"] = info_a[k]
        ra["a100"]["seeds_cap_sum_minus_random_mean"] = []
        for j in range(5):
            pj = decide_a(M, S[("real", "huber")], j, K_PRIMARY)[0]
            dvj, nj, _ = cap(np.flatnonzero(pj))
            ra["a100"]["seeds_cap_sum_minus_random_mean"].append(float(dvj.sum() - bl["a100"]["mean_day"].sum()))
        RES["a"] = ra
        RES["info_test"] = info_test(S[("real", "huber")])
        flag_f = b_test(fl_f, "y", 400)
        RES["feature_controls"] = {"folds": info_f, "b_d_sigma": flag_f["d_sigma"], "b_p": flag_f["p"], "b_skipped": flag_f["n_skipped"], "a_cap_sum": ra["feat100"]["model_sum"], "a_d_sigma_vs_random": ra["feat100"]["d_sigma"]}
        # Holm over the two primary tests
        pa, pb = ra["a100"]["p"], rb["p"]
        h = holm({"a_prime": pa, "b": pb})
        RES["holm"] = {"p_a_prime": pa, "p_b": pb, "adj": h, "sig_a_prime": bool(h["a_prime"] < 0.05 and ra["a100"]["d_sigma"] > 0), "sig_b": bool(h["b"] < 0.05 and rb["d_sigma"] > 0)}
        print("(a') real", {k: ra["a100"][k] for k in ("model_sum", "random_mean_sum", "d_sigma", "p", "picks")}, "holm", RES["holm"], round(time.time() - t0), flush=True)
        np.savez(f"{OUT}/decisions{TAG}.npz", flag_b=flag, pick_a100=picks["a100"], pick_a5=picks["a5"], pick_a137=picks["a137"], flag_feat=fl_f, pick_feat=pk_f, pick_huber_b=fh)
        for k in ra:
            ra[k].pop("day_series", None) if k != "a100" else None
        RES["seconds"] = round(time.time() - t0)
        json.dump(RES, open(f"{OUT}/stage1_{ONLY}{TAG}.json", "w"), indent=1, default=str)
        print("stage1 done", RES["seconds"], flush=True)


if __name__ == "__main__":
    main()
