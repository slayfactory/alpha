#!/usr/bin/env python3
"""TK-846 (PS-1142 step 6, PS-1143): walk-forward CatBoost fits, 2 heads x 8 test months x 5 seeds, for three label variants:
  real  - the labels as built (TK-845), 5 seeds per (head, fold) in separate files, the score of a fold = mean over the seeds (assembled in tests.py);
  plant - pipeline plant: y := y - 30 and y_stop := 1 on G = signal minute of the hour in [0, 6), same 5 seeds;
  shuf  - labels (y, y_stop jointly) permuted among the candidates of each day, 5 shuffled fits per head (replicate s: permutation seed [844, s], model seed s), each fit scored alone.
Split (PS-1142 item 5): test month M (Apr..Nov 2026); validation = the month before M (early stopping only); training = all labelled days before the validation month;
purge: a training row is dropped if exit >= validation-month start - embargo, a validation row if exit >= M start - embargo (no_fill rows: exit = signal time); asserts logged.
CatBoost parameters (PS-1143, none tuned): learning_rate 0.05, depth 6, up to 2000 iterations, od_type Iter, od_wait 50, use_best_model, all other parameters default
(l2_leaf_reg 3, border_count 254, bootstrap MVS subsample 0.8, random_strength 1, rsm 1); Huber head: Huber:delta=p90 |y| of the fold's training rows (loss and eval metric);
stop head: Logloss (loss and eval metric), no class weights; random_seed = seed; thread_count fixed (--threads).
  python3 fit.py <variants real,plant,shuf> <workers> <threads> [folds 0-7 list e.g. 0,1,2]  -> /data/p42-tk846/fits/<variant>_<head>_f<i>_s<seed>.{npz,json} (one fit per file), fits.log
"""
import json, os, sys, time
import numpy as np, pandas as pd
from multiprocessing import Pool

OUT = "/data/p42-tk846"
FD = f"{OUT}/fits"
TEST = ["2026-04", "2026-05", "2026-06", "2026-07", "2026-08", "2026-09", "2026-10", "2026-11"]
SEEDS = [1, 2, 3, 4, 5]
HEADS = ["huber", "stop"]
EMB_H = json.load(open("/data/p42-tk845/ktable.json"))["horizon_hours_xp2"]["embargo_hours"]
EMB_MS = EMB_H * 3.6e6
X_NAMES = open(f"{OUT}/xlist.txt").read().split()


def mstart(mon):
    return int(pd.Timestamp(mon + "-01").value // 10**6)


def prev_month(mon):
    return (pd.Timestamp(mon + "-01") - pd.offsets.MonthBegin(1)).strftime("%Y-%m")


def load():
    return np.load(f"{OUT}/X.npy", mmap_mode="r"), pd.read_pickle(f"{OUT}/meta.pkl")


def fold_rows(M, i):
    tm = TEST[i]
    vm = prev_month(tm)
    ex = M.exit_abs.fillna(M.sig_abs).values
    sa = M.sig_abs.values
    ts, vs = mstart(tm), mstart(vm)
    trn = (sa < vs) & (ex < vs - EMB_MS)
    val = (M.month.values == vm) & (ex < ts - EMB_MS)
    tst = M.month.values == tm
    assert ex[trn].max() <= vs - EMB_MS and ex[val].max() <= ts - EMB_MS  # reuse of the assert of tk671_fit.py:472-477
    chk = {"embargo_h": EMB_H, "latest_train_exit_vs_limit_h": float((ex[trn].max() - (vs - EMB_MS)) / 3.6e6), "latest_val_exit_vs_limit_h": float((ex[val].max() - (ts - EMB_MS)) / 3.6e6)}
    return np.flatnonzero(trn), np.flatnonzero(val), np.flatnonzero(tst), chk


def labels(M, variant, rep):
    y = M.y.values.astype(float).copy()
    ys = M.y_stop.values.astype(int).copy()
    if variant == "plant":
        g = (M.sig_min_hour.values >= 0) & (M.sig_min_hour.values < 6)
        y[g] -= 30.0
        ys[g] = 1
    elif variant == "shuf":
        rng = np.random.default_rng([844, rep])
        y2, ys2 = y.copy(), ys.copy()
        for _, ix in M.groupby("day").indices.items():
            p = rng.permutation(len(ix))
            y2[ix] = y[ix][p]
            ys2[ix] = ys[ix][p]
        y, ys = y2, ys2
    return y, ys


def run_unit(u):
    from catboost import CatBoostClassifier, CatBoostRegressor, Pool as CBPool
    variant, head, i, rep, threads = u  # rep = seed 1..5 (the seed of the model and, for shuf, of the permutation)
    tag = f"{variant}_{head}_f{i}_s{rep}"
    if os.path.exists(f"{FD}/{tag}.npz"):
        return tag, 0.0, "skip"
    X, M = load()
    y, ys = labels(M, variant, rep)
    tr, va, te, chk = fold_rows(M, i)
    Xtr, Xva, Xte = np.asarray(X[tr]), np.asarray(X[va]), np.asarray(X[te])
    lab = y if head == "huber" else ys
    ltr, lva = lab[tr], lab[va]
    delta = float(np.percentile(np.abs(y[tr]), 90)) if head == "huber" else None
    seeds = [rep]
    bp = M.base_pass.values == 1
    log = {"tag": tag, "variant": variant, "head": head, "fold": i, "test_month": TEST[i], "val_month": prev_month(TEST[i]), "threads": threads, "purge_check": chk,
           "rows": {"train": int(len(tr)), "val": int(len(va)), "test": int(len(te))}, "base_pass_rows": {"train": int(bp[tr].sum()), "val": int(bp[va].sum()), "test": int(bp[te].sum())},
           "stops": {"train": int(ys[tr].sum()), "val": int(ys[va].sum()), "train_base_pass": int(ys[tr][bp[tr]].sum()), "val_base_pass": int(ys[va][bp[va]].sum())}, "delta": delta, "fits": []}
    sv, st = [], []
    for sd in seeds:
        t0 = time.time()
        kw = dict(iterations=2000, learning_rate=0.05, depth=6, random_seed=sd, thread_count=threads, od_type="Iter", od_wait=50, use_best_model=True, verbose=False, allow_writing_files=False)
        if head == "huber":
            m = CatBoostRegressor(loss_function=f"Huber:delta={delta}", eval_metric=f"Huber:delta={delta}", **kw)
        else:
            m = CatBoostClassifier(loss_function="Logloss", eval_metric="Logloss", **kw)
        m.fit(CBPool(Xtr, label=ltr, feature_names=X_NAMES), eval_set=CBPool(Xva, label=lva, feature_names=X_NAMES))
        res = m.get_evals_result()["validation"]
        n_run = len(list(res.values())[0])
        ntree = int(m.tree_count_)
        pv = m.predict(Xva) if head == "huber" else m.predict(Xva, prediction_type="RawFormulaVal")
        pt = m.predict(Xte) if head == "huber" else m.predict(Xte, prediction_type="RawFormulaVal")
        sv.append(np.asarray(pv, dtype=np.float32))
        st.append(np.asarray(pt, dtype=np.float32))
        fl = []
        if ntree < 30:
            fl.append("trees<30")
        if n_run >= 2000:
            fl.append("trees=2000")
        log["fits"].append({"seed": sd, "trees": ntree, "iterations_run": n_run, "bound_flag": fl, "seconds": round(time.time() - t0, 1), "best_val_loss": float(min(list(res.values())[0]))})
        if not log.get("params"):
            log["params"] = {k: (v if isinstance(v, (int, float, str, bool, type(None))) else str(v)) for k, v in m.get_all_params().items()}
    os.makedirs(FD, exist_ok=True)
    np.savez(f"{FD}/{tag}.npz", val_idx=va, test_idx=te, val_score=np.stack(sv), test_score=np.stack(st))
    json.dump(log, open(f"{FD}/{tag}.json", "w"), indent=1)
    return tag, sum(f["seconds"] for f in log["fits"]), "done " + " ".join(str(f["trees"]) + "t/" + str(f["seconds"]) + "s" + ("!" if f["bound_flag"] else "") for f in log["fits"])


def units(variants, threads, folds):
    us = []
    for v in variants:
        for i in sorted(folds, reverse=True):
            for h in HEADS:
                for r in SEEDS:
                    us.append((v, h, i, r, threads))
    return us


if __name__ == "__main__":
    variants = sys.argv[1].split(",")
    W, T = int(sys.argv[2]), int(sys.argv[3])
    folds = [int(x) for x in sys.argv[4].split(",")] if len(sys.argv) > 4 else list(range(8))
    us = units(variants, T, folds)
    os.makedirs(FD, exist_ok=True)
    t0 = time.time()
    lg = open(f"{OUT}/fits.log", "a")
    done = 0
    with Pool(W) as pool:
        for tag, sec, msg in pool.imap_unordered(run_unit, us, chunksize=1):
            done += 1
            lg.write(f"{time.strftime('%H:%M:%S')} {done}/{len(us)} {tag} {sec:.0f}s {msg}\n")
            lg.flush()
    lg.write(f"ALL DONE {time.time() - t0:.0f}s\n")
    lg.close()
