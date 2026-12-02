#!/usr/bin/env python3
"""TK-828: read-out of the control refit `tk828-ctl` (run_ctl.sh: unchanged short table, 2 threads) against the work's own 4-thread fit. Table t1_ctl -> /data/p42-tk828/tk828.sqlite (В-179).

  python3 ctl_table.py"""
import json
import sqlite3

import catboost as cb
import pandas as pd

O, C = "/data/p42-tk671", "/data/p42-tk828/ctl-k0"
a = json.load(open(O + "/report/tables.json"))["cells"]
b = json.load(open(C + "/report/tables.json"))["cells"]
rows = []
for k in a:
    if a[k]["side"] == "short" and k.endswith("primary"):
        rows.append({"what": "sum_usd " + k, "orig": a[k]["sum_model"], "ctl": b[k]["sum_model"], "n_orig": sum(a[k]["model_months_n"]), "n_ctl": sum(b[k]["model_months_n"]), "share_identical": None})
p0, p1 = pd.read_parquet(O + "/fit/short/pred.parquet"), pd.read_parquet(C + "/fit/short/pred.parquet")
m = p0.merge(p1, on=["win", "row_id"], suffixes=("_o", "_c"))
for c in ("s_hat", "p_stop"):
    d = (m[c + "_o"] - m[c + "_c"]).abs()
    rows.append({"what": "max_abs_diff " + c, "orig": 0.0, "ctl": float(d.max()), "n_orig": len(p0), "n_ctl": len(m), "share_identical": float((d == 0).mean())})
for mo in ("08", "09", "10", "11"):
    f = "/fit/short/models/2026-%s-reg.cbm" % mo
    q0, q1 = cb.CatBoost().load_model(O + f).get_all_params(), cb.CatBoost().load_model(C + f).get_all_params()
    rows.append({"what": "params 2026-%s-reg: seed, trees, differing keys" % mo, "orig": q0.get("random_seed"), "ctl": q1.get("random_seed"), "n_orig": q0.get("iterations"), "n_ctl": q1.get("iterations"),
                 "share_identical": float(sum(q0.get(k) != q1.get(k) for k in set(q0) | set(q1)))})
df = pd.DataFrame(rows)
db = sqlite3.connect("/data/p42-tk828/tk828.sqlite")
df.to_sql("t1_ctl", db, if_exists="replace", index=False)
db.commit()
print(df.to_string())
