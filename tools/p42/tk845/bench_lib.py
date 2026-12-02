#!/usr/bin/env python3
"""TK-845 step 3 (PS-1142): library bench on the TK-671 table `/data/p42-tk671/data/short.parquet` (691 163 rows, wa / wb / wc, old labels): TIMING and DETERMINISM only.
No label statistic is computed or printed: the target y_net is used as the Huber target and nothing is read back except wall seconds and a hash of the predictions.
One Huber fit, fixed hyper-parameters of PS-1142 «Fixed in part 1» (LightGBM: lr 0,05, leaves 31, min_data_in_leaf 200, lambda_l2 1, max_bin 255, bagging 0,8 / 1, feature_fraction 0,8,
deterministic, force_col_wise; CatBoost: lr 0,05, depth 6), delta = 90th percentile of |y| of the training rows, a validation set evaluated every iteration (as with early stopping),
a FIXED number of iterations (no early stopping: the tree count would be a label-dependent result). Train = labelled rows before the last 20 % in time, valid = the last 20 %.
  python3 bench_lib.py <lgb|cb> <threads> <iters> <out.json>"""
import hashlib, json, sys, time
import numpy as np, pandas as pd
lib, TH, IT, OUT = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
P = "/data/p42-tk671/data/short.parquet"
import pyarrow.parquet as pq
names = pq.ParquetFile(P).schema.names
feats = [c for c in names if not c.startswith(("win", "row_id", "sym", "meta_", "y_"))]
t = time.perf_counter()
d = pd.read_parquet(P, columns=feats + ["y_net", "y_has", "meta_abs_ms"])
d = d[d.y_has == 1].sort_values("meta_abs_ms", kind="stable")
X = d[feats].to_numpy(dtype=np.float32); y = d.y_net.to_numpy(dtype=np.float64)
n = len(d); cut = int(n * 0.8)
delta = float(np.percentile(np.abs(y[:cut]), 90))
load_s = time.perf_counter() - t
res = {"lib": lib, "threads": TH, "iters": IT, "rows_train": cut, "rows_valid": n - cut, "features": len(feats), "load_s": round(load_s, 1)}
if lib == "lgb":
    import lightgbm as lgb
    prm = {"objective": "huber", "alpha": delta, "learning_rate": 0.05, "num_leaves": 31, "min_data_in_leaf": 200, "lambda_l2": 1, "max_bin": 255, "bagging_fraction": 0.8, "bagging_freq": 1,
           "feature_fraction": 0.8, "deterministic": True, "force_col_wise": True, "num_threads": TH, "seed": 1, "verbose": -1}
    t = time.perf_counter()
    dtr = lgb.Dataset(X[:cut], y[:cut], free_raw_data=False); dva = lgb.Dataset(X[cut:], y[cut:], reference=dtr)
    dtr.construct(); dva.construct()
    res["dataset_s"] = round(time.perf_counter() - t, 2)
    t = time.perf_counter()
    b = lgb.train(prm, dtr, num_boost_round=IT, valid_sets=[dva])
    res["fit_s"] = round(time.perf_counter() - t, 2)
    pr = b.predict(X[cut:cut + 20000], num_threads=TH)
else:
    from catboost import CatBoostRegressor, Pool
    t = time.perf_counter()
    m = CatBoostRegressor(loss_function=f"Huber:delta={delta}", learning_rate=0.05, depth=6, iterations=IT, thread_count=TH, random_seed=1, verbose=0, use_best_model=False)
    m.fit(Pool(X[:cut], y[:cut]), eval_set=Pool(X[cut:], y[cut:]))
    res["fit_s"] = round(time.perf_counter() - t, 2)
    pr = m.predict(X[cut:cut + 20000])
res["pred_sha256"] = hashlib.sha256(np.ascontiguousarray(pr, dtype=np.float64).tobytes()).hexdigest()
res["fit_s_per_100_iters"] = round(res["fit_s"] / IT * 100, 3)
json.dump(res, open(OUT, "w"))
print(json.dumps(res))
