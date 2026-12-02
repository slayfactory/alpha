#!/usr/bin/env python3
"""TK-846 step 9 (conditional, PS-1142 item 6 / PS-1143): the second-library repeat on the REAL labels, LightGBM, 2 heads x 8 test months x 5 seeds = 80 fits.
Run ONLY when a primary outcome is «money seen» / «ordering seen ...». Same split, purge, embargo, labels, early stopping as fit.py (imported); only the library differs.
LightGBM (PS-1142 item 6, none tuned): learning_rate 0.05, num_leaves 31, min_data_in_leaf 200, lambda_l2 1, max_bin 255, bagging_fraction 0.8, bagging_freq 1,
feature_fraction 0.8, deterministic, force_col_wise, num_threads fixed; Huber head: Huber loss with delta = p90 |y| of the fold's training rows (alpha = delta); stop head: binary log-loss,
no class weights; early stopping on the head's own loss on the validation rows, patience 50, up to 2000 trees; seed = bagging / feature-fraction / data seed.
  python3 fit_lgb.py <workers> <threads>  -> /data/p42-tk846/fits_lgb/real_<head>_f<i>_s<seed>.{npz,json}, fits_lgb.log
"""
import json, os, sys, time
import numpy as np
from multiprocessing import Pool

import fit as F

FD = f"{F.OUT}/fits_lgb"


def run_unit(u):
    import lightgbm as lgb
    head, i, rep, threads = u
    tag = f"real_{head}_f{i}_s{rep}"
    if os.path.exists(f"{FD}/{tag}.npz"):
        return tag, 0.0, "skip"
    X, M = F.load()
    y, ys = F.labels(M, "real", rep)
    tr, va, te, chk = F.fold_rows(M, i)
    Xtr, Xva, Xte = np.asarray(X[tr]), np.asarray(X[va]), np.asarray(X[te])
    lab = y if head == "huber" else ys
    delta = float(np.percentile(np.abs(y[tr]), 90)) if head == "huber" else None
    p = dict(learning_rate=0.05, num_leaves=31, min_data_in_leaf=200, lambda_l2=1.0, max_bin=255, bagging_fraction=0.8, bagging_freq=1, feature_fraction=0.8,
             deterministic=True, force_col_wise=True, num_threads=threads, seed=rep, verbose=-1)
    if head == "huber":
        p.update(objective="huber", alpha=delta, metric="huber")
    else:
        p.update(objective="binary", metric="binary_logloss")
    t0 = time.time()
    dtr = lgb.Dataset(Xtr, label=lab[tr], feature_name=F.X_NAMES, free_raw_data=False)
    dva = lgb.Dataset(Xva, label=lab[va], reference=dtr, free_raw_data=False)
    ev = {}
    m = lgb.train(p, dtr, num_boost_round=2000, valid_sets=[dva], valid_names=["validation"], callbacks=[lgb.early_stopping(50, verbose=False), lgb.record_evaluation(ev)])
    n_run = len(list(ev["validation"].values())[0])
    ntree = int(m.best_iteration)
    raw = head == "stop"
    pv = m.predict(Xva, num_iteration=ntree, raw_score=raw)
    pt = m.predict(Xte, num_iteration=ntree, raw_score=raw)
    fl = []
    if ntree < 30:
        fl.append("trees<30")
    if n_run >= 2000:
        fl.append("trees=2000")
    sec = round(time.time() - t0, 1)
    bp = M.base_pass.values == 1
    log = {"tag": tag, "library": "lightgbm " + lgb.__version__, "head": head, "fold": i, "test_month": F.TEST[i], "val_month": F.prev_month(F.TEST[i]), "threads": threads, "purge_check": chk,
           "rows": {"train": int(len(tr)), "val": int(len(va)), "test": int(len(te))}, "base_pass_rows": {"train": int(bp[tr].sum()), "val": int(bp[va].sum()), "test": int(bp[te].sum())},
           "stops": {"train": int(ys[tr].sum()), "val": int(ys[va].sum())}, "delta": delta, "params": {k: v for k, v in p.items()},
           "fits": [{"seed": rep, "trees": ntree, "iterations_run": n_run, "bound_flag": fl, "seconds": sec, "best_val_loss": float(min(list(ev["validation"].values())[0]))}]}
    os.makedirs(FD, exist_ok=True)
    np.savez(f"{FD}/{tag}.npz", val_idx=va, test_idx=te, val_score=np.asarray(pv, dtype=np.float32)[None], test_score=np.asarray(pt, dtype=np.float32)[None])
    json.dump(log, open(f"{FD}/{tag}.json", "w"), indent=1)
    return tag, sec, f"done {ntree}t/{sec}s" + ("!" if fl else "")


if __name__ == "__main__":
    W, T = int(sys.argv[1]), int(sys.argv[2])
    us = [(h, i, r, T) for i in range(7, -1, -1) for h in F.HEADS for r in F.SEEDS]
    os.makedirs(FD, exist_ok=True)
    t0 = time.time()
    lg = open(f"{F.OUT}/fits_lgb.log", "a")
    done = 0
    with Pool(W) as pool:
        for tag, sec, msg in pool.imap_unordered(run_unit, us, chunksize=1):
            done += 1
            lg.write(f"{time.strftime('%H:%M:%S')} {done}/{len(us)} {tag} {sec:.0f}s {msg}\n")
            lg.flush()
    lg.write(f"ALL DONE {time.time() - t0:.0f}s\n")
    lg.close()
