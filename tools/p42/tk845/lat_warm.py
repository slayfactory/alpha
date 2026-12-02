#!/usr/bin/env python3
"""TK-845 N11 (ruling 3): time to build the features and the score input for ONE signal with the state loaded, on 1 000 consecutive signals of m02 (training-only days).
There is no warm per-signal entry point in the Rust builders (src/** is closed), so the warm cost is bracketed by differences of batch runs, single thread, production-like store route:
  upper  = (wall of N signals - wall of 1 signal) / (N - 1)  — still contains the loading of every distinct coin-day of the batch;
  lower  = (wall of the same N signals twice in one file - wall of N) / N — the second copy runs with the state already loaded (not for f12: its rows are episodes);
  chunks = 20 chunks of 50 consecutive signals, cold process each: per-signal chunk means -> median and max (a proxy of the tail; the p99 of single signals is not observable in a batch).
Score input: LightGBM predict of one row, 2 000 trees x 31 leaves x 306 features (PS-1142 limits), warm Booster, 1 000 consecutive single-row calls: median and p99.
  python3 lat_warm.py /data/p42-tk845     -> lat_warm.json
Rule used by the card: lat = 200 + ceil10(sum over the five builders of the chunk max + predict p99); <= 10 ms keeps lat = 200."""
import json, math, os, subprocess, sys, time
import numpy as np, pandas as pd

R = sys.argv[1]; F = f"{R}/feat"; W = "/data/p42-tk621/m02"; STORE = "/data/p42-tk599/tick-store"
BIN = f"{R}/bin/alpha-feat"; D = f"{R}/latw"; os.makedirs(D, exist_ok=True)
BASE = ["--base-date", "2026-01-12", "--trades", f"{W}/aggtrades", "--store", STORE, "--threads", "1"]
sg = pd.read_csv(f"{F}/sigsx.csv", keep_default_na=False)
order = np.argsort(sg.sig_ms.values, kind="stable")
sel = order[30000:31000]                      # 1 000 consecutive signals in time order (mid-February)
S = sg.iloc[sel].sort_values(["sym", "sig_ms", "level"], kind="stable").reset_index(drop=True)
S1 = sg.iloc[sel].sort_values("sig_ms", kind="stable").reset_index(drop=True)


def wall(cmd):
    t = time.time(); r = subprocess.run(cmd, cwd=D, capture_output=True, text=True); assert r.returncode == 0, (cmd[:3], r.stderr[-300:])
    return time.time() - t


def f12_run(df, name):
    df.to_csv(f"{D}/{name}.sig.csv", index=False)
    return wall([BIN, "f12", "--sigsx", f"{name}.sig.csv", "--side", "short", "--out", f"{name}.f12.csv", "--cache", f"{W}/cache", "--days", "80", "--tf-min", "30"] + BASE)


def eps_files(name):
    f = pd.read_csv(f"{D}/{name}.f12.csv")
    pd.DataFrame({"ep_id": [f"e{i}" for i in range(len(f))], "sym": f.sym, "side": f.side, "sig_ms": f.sig_ms, "turn24h": f.turn24h}).to_csv(f"{D}/{name}.flow.eps.csv", index=False)
    pd.DataFrame({"sym": f.sym, "sig_ms": f.sig_ms}).to_csv(f"{D}/{name}.ts.eps.csv", index=False)
    pd.DataFrame({"sym": f.sym, "sig_ms": f.sig_ms, "side": f.side}).to_csv(f"{D}/{name}.tox.eps.csv", index=False)


BUILD = {"flow": ("flow", "flow"), "tcount": ("tcount", "ts"), "tsize": ("tsize", "ts"), "tox": ("tox", "tox")}


def run_b(b, name):
    sub, kind = BUILD[b]
    return wall([BIN, sub, "--eps", f"{name}.{kind}.eps.csv", "--out", f"{name}.{b}.out.csv"] + BASE)


res = {"n": 1000}
# one-signal floor (median of 3), batch of 1 000, duplicated batch
f12_run(S.iloc[:1], "one"); eps_files("one")
f12_run(S, "all")
eps_files("all")
dup = {}
for kind in ("flow", "ts", "tox"):
    d = pd.read_csv(f"{D}/all.{kind}.eps.csv")
    if kind == "flow":
        d2 = pd.concat([d, d.assign(ep_id=[f"d{i}" for i in range(len(d))])])
    else:
        d2 = pd.concat([d, d])
    d2.to_csv(f"{D}/dup.{kind}.eps.csv", index=False)
chunks = [S1.iloc[i * 50:(i + 1) * 50].sort_values(["sym", "sig_ms", "level"], kind="stable").reset_index(drop=True) for i in range(20)]
for i, c in enumerate(chunks):
    f12_run(c, f"c{i}")
    eps_files(f"c{i}")
for b in ["f12"] + list(BUILD):
    if b == "f12":
        w1 = float(np.median([f12_run(S.iloc[:1], "one") for _ in range(3)]))
        wn = f12_run(S, "all"); wc = [f12_run(c, f"c{i}") for i, c in enumerate(chunks)]
        wd = None
    else:
        w1 = float(np.median([run_b(b, "one") for _ in range(3)]))
        wn = run_b(b, "all"); wc = [run_b(b, f"c{i}") for i in range(20)]
        wd = run_b(b, "dup")
    cm = [(w - w1) / 49 * 1000 for w in wc]
    res[b] = {"floor_1_ms": w1 * 1000, "wall_1000_s": wn, "upper_mean_ms": (wn - w1) / 999 * 1000,
              "lower_warm_mean_ms": None if wd is None else (wd - wn) / 1000 * 1000, "chunk_mean_ms_median": float(np.median(cm)), "chunk_mean_ms_max": float(max(cm))}
# score input: warm single-row predict
import lightgbm as lgb
rng = np.random.default_rng(1)
X = rng.standard_normal((20000, 306)); y = X[:, 0] + 0.5 * rng.standard_normal(20000)
bst = lgb.train({"objective": "huber", "learning_rate": 0.05, "num_leaves": 31, "min_data_in_leaf": 200, "lambda_l2": 1, "max_bin": 255, "feature_fraction": 0.8, "bagging_fraction": 0.8,
                 "bagging_freq": 1, "deterministic": True, "force_col_wise": True, "num_threads": 1, "verbose": -1}, lgb.Dataset(X, y), num_boost_round=2000)
bst.predict(X[:1], num_threads=1)
t = []
for i in range(1000):
    r = X[i:i + 1]; s = time.perf_counter(); bst.predict(r, num_threads=1); t.append((time.perf_counter() - s) * 1000)
res["predict_1row_ms"] = {"trees": bst.num_trees(), "median": float(np.median(t)), "p99": float(np.percentile(t, 99)), "max": float(max(t))}
tot_max = sum(res[b]["chunk_mean_ms_max"] for b in ["f12"] + list(BUILD)); tot_med = sum(res[b]["chunk_mean_ms_median"] for b in ["f12"] + list(BUILD))
res["sum_builders_chunk_median_ms"] = tot_med; res["sum_builders_chunk_max_ms"] = tot_max
res["sum_builders_upper_mean_ms"] = sum(res[b]["upper_mean_ms"] for b in ["f12"] + list(BUILD))
res["sum_builders_lower_warm_mean_ms"] = sum(res[b]["lower_warm_mean_ms"] for b in BUILD)
tot = tot_max + res["predict_1row_ms"]["p99"]
res["total_ms_for_rule"] = tot
res["lat_ms"] = 200 if tot <= 10 else 200 + int(math.ceil(tot / 10.0) * 10)
json.dump(res, open(f"{R}/lat_warm.json", "w"), indent=1)
print(json.dumps(res, indent=1))
