#!/usr/bin/env python3
"""TK-828 / PS-1139: T2 (rank part), T3, T4, T5 on the ready TK-671 predictions, and the T1 read-out. Tables -> /data/p42-tk828/tk828.sqlite.

  /data/tk592/venv/bin/python diag.py --step base     # T2b, T3, T4, T5 (ready predictions, no fit)
  /data/tk592/venv/bin/python diag.py --step t1       # after run_t1.sh: verdict cells of the planted runs + recall of G
"""
import argparse
import calendar
import json
import math
import os
import sqlite3
from statistics import NormalDist

import numpy as np
import pandas as pd

ROOT = "/data/p42-tk828"
W = "/data/p42-tk671"
DAY = 86_400_000
THETAS = (0.0, 0.3, 0.6)
ND = NormalDist()


def utc(y, m, d=1):
    return calendar.timegm((y, m, d, 0, 0, 0)) * 1000


MSTART = {"2026-08": utc(2026, 8), "2026-09": utc(2026, 9), "2026-10": utc(2026, 10), "2026-11": utc(2026, 11)}
T_JUL1 = utc(2026, 7)


def rank(a):
    return pd.Series(a).rank().to_numpy()


def spearman(x, y):
    rx, ry = rank(x), rank(y)
    rx -= rx.mean()
    ry -= ry.mean()
    den = math.sqrt(float((rx * rx).sum() * (ry * ry).sum()))
    return float((rx * ry).sum() / den) if den > 0 else float("nan")


def tstat(v):
    v = np.asarray([x for x in v if x == x], float)
    n = len(v)
    if n < 3:
        return dict(n=n, mean=float("nan"), sd=float("nan"), t=float("nan"), p2=float("nan"), mde80=float("nan"))
    sd = float(v.std(ddof=1))
    se = sd / math.sqrt(n)
    t = float(v.mean() / se) if se > 0 else float("nan")
    return dict(n=n, mean=float(v.mean()), sd=sd, t=t, p2=2 * (1 - ND.cdf(abs(t))), mde80=(ND.inv_cdf(0.975) + ND.inv_cdf(0.8)) * se)


def auc(score, pos):
    r = rank(score)
    n1 = int(pos.sum())
    n0 = len(pos) - n1
    return float((r[pos].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)) if n1 and n0 else float("nan")


def load(side, data_path, pred_path):
    d = pd.read_parquet(data_path, columns=["win", "row_id", "meta_abs_ms", "y_has", "y_net", "y_exit_ms"])
    d["win"] = d["win"].astype(str)
    p = pd.read_parquet(pred_path)
    p["win"] = p["win"].astype(str)
    return d, p


def holm(ps):
    m = len(ps)
    out = [None] * m
    ok = True
    for k, i in enumerate(sorted(range(m), key=lambda j: ps[j]), start=1):
        ok = ok and ps[i] <= 0.05 / (m - k + 1)
        out[i] = (k, 0.05 / (m - k + 1), bool(ok))
    return out


def step_base(db):
    ic_rows, dec_rows, rmse_rows, th_rows = [], [], [], []
    for side in ("long", "short"):
        d, p = load(side, "%s/data/%s.parquet.pre-f12" % (W, side), "%s/fit/%s/pred.parquet" % (W, side))
        has = d["y_has"].fillna(False).astype(bool) & np.isfinite(d["y_net"].astype(float)) & (d["y_exit_ms"].fillna(-1) >= 0)
        m = p.merge(d[has], on=["win", "row_id"], how="inner", validate="one_to_one")
        m["day"] = m["meta_abs_ms"] // DAY
        for score in ("s_hat", "s_plc"):
            mm = m[m[score].notna()]
            ics, tops = [], []
            for _, g in mm.groupby("day"):
                if len(g) < 30:
                    continue
                y = g["y_net"].to_numpy(float)
                s = g[score].to_numpy(float)
                ics.append(spearman(s, y))
                k = max(1, len(g) // 10)
                o = np.argsort(-s, kind="stable")[:k]
                tops.append(float(y[o].mean() - y.mean()))
            a = tstat(ics)
            ic_rows.append(dict(test="T3" if score == "s_hat" else "T2b", side=side, score=score, rows=int(len(mm)), days=a["n"], mean_ic=a["mean"], sd_ic=a["sd"], t=a["t"], p2=a["p2"], mde80_ic=a["mde80"]))
            b = tstat(tops)
            dec_rows.append(dict(side=side, score=score, days=b["n"], top_decile_minus_day_mean_usd=b["mean"], sd=b["sd"], t=b["t"], p2=b["p2"], mde80_usd=b["mde80"]))
        # T4: RMSE of the model against the constant = mean y_net of the month's training rows
        dl = d[has]
        for lab, s0 in MSTART.items():
            tr = dl[(dl["meta_abs_ms"] >= T_JUL1) & (dl["y_exit_ms"] <= s0 - DAY)]
            ev = m[m["month"] == lab]
            y = ev["y_net"].to_numpy(float)
            c = float(tr["y_net"].mean())
            rmse_rows.append(dict(side=side, month=lab, n_train=int(len(tr)), n_eval=int(len(ev)), const=c, mean_eval=float(y.mean()), sd_eval=float(y.std()),
                                  rmse_model=float(np.sqrt(np.mean((ev["s_hat"].to_numpy(float) - y) ** 2))), rmse_const=float(np.sqrt(np.mean((c - y) ** 2))),
                                  mean_s_hat=float(ev["s_hat"].mean()), sd_s_hat=float(ev["s_hat"].std())))
            for th in THETAS:
                th_rows.append(dict(side=side, month=lab, theta=th, rows=int(len(ev)), above=int((ev["s_hat"] >= th).sum()), share=float((ev["s_hat"] >= th).mean())))
    ps = [r["p2"] for r in ic_rows]
    for r, h in zip(ic_rows, holm(ps)):
        r.update(holm_rank=h[0], holm_step=h[1], holm_pass=int(h[2]))
    for name, rows in (("ic", ic_rows), ("top_decile", dec_rows), ("t4_rmse", rmse_rows), ("t5_theta", th_rows)):
        pd.DataFrame(rows).to_sql(name, db, if_exists="replace", index=False)
        print("==", name)
        print(pd.DataFrame(rows).to_string(index=False, float_format=lambda x: "%.4f" % x))


def step_t1(db):
    orig = json.load(open(W + "/report/tables.json"))
    cells, rec, plants = [], [], []
    for tag, ks, gfile, pfile in (("t1", ("0.5", "1", "2"), "g-short.parquet", "plant.json"), ("t1c", ("1", "2", "8"), "g-t1c.parquet", "plant-t1c.json")):
        if not os.path.exists(os.path.join(ROOT, pfile)):
            continue
        plant = json.load(open(os.path.join(ROOT, pfile)))
        plants.append(dict(tag=tag, json=json.dumps(plant)))
        g = pd.read_parquet(os.path.join(ROOT, gfile))
        g["win"] = g["win"].astype(str)
        runs = [("0", W + "/fit/short/pred.parquet", W + "/data/short.parquet.pre-f12", orig)]
        for k in ks:
            tp = "%s/%s-k%s/report/tables.json" % (ROOT, tag, k)
            if os.path.exists(tp):
                runs.append((k, "%s/%s-k%s/fit/short/pred.parquet" % (ROOT, tag, k), "%s/%s-k%s/data/short.parquet" % (ROOT, tag, k), json.load(open(tp))))
        for k, pp, dp, tb in runs:
            for key, c in tb["cells"].items():
                if c["side"] != "short":
                    continue
                o = orig["cells"][key]
                cells.append(dict(tag=tag, k=k, cell=key, base=c["base"], verdict=c["verdict"], dsum=c["dsum"], p=c["p"], sd_boot=c["sd_boot"], mde=c["mde"], holm_step=c["holm_step"], holm_pass=int(bool(c["holm_pass"])),
                                  conds=json.dumps(c["conditions"]), sum_model=c["sum_model"], sum_base=c["sum_base"], sharpe_model=c["sharpe_model"], sharpe_base=c["sharpe_base"],
                                  d_sum_model_vs_orig=c["sum_model"] - o["sum_model"], n_model=int(sum(c["model_months_n"]))))
            d, p = load("short", dp, pp)
            has = d["y_has"].fillna(False).astype(bool)
            m = p.merge(d[has], on=["win", "row_id"], how="inner").merge(g, on=["win", "row_id"], how="left")
            gg = m["g"].to_numpy(bool)
            s = m["s_hat"].to_numpy(float)
            row = dict(tag=tag, k=k, eval_rows=int(len(m)), g_rows=int(gg.sum()), auc_g=auc(s, gg), mean_s_hat_g=float(s[gg].mean()), mean_s_hat_not_g=float(s[~gg].mean()), mean_y_g=float(m["y_net"].to_numpy(float)[gg].mean()))
            for th in THETAS:
                sel = s >= th
                row["sel_t%g" % th] = int(sel.sum())
                row["g_share_sel_t%g" % th] = float(gg[sel].mean()) if sel.any() else float("nan")
                row["g_recall_t%g" % th] = float(sel[gg].mean())
            ns = json.load(open(os.path.join(os.path.dirname(pp), "nstar.json")))
            row.update(nstar=ns["nstar"], rmse_100=ns["rmse"]["100"], rmse_800=ns["rmse"]["800"])
            rec.append(row)
    pd.DataFrame(plants).to_sql("t1_plant", db, if_exists="replace", index=False)
    for name, rows in (("t1_cells", cells), ("t1_recall", rec)):
        df = pd.DataFrame(rows)
        df.to_sql(name, db, if_exists="replace", index=False)
        print("==", name)
        print(df.drop(columns=[c for c in ("conds",) if c in df.columns]).to_string(index=False, float_format=lambda x: "%.4f" % x))
    for r in cells:
        if r["k"] != "0" and "primary" in r["cell"]:
            print(r["tag"], r["k"], r["cell"], r["verdict"], r["conds"])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--step", required=True, choices=("base", "t1"))
    a = ap.parse_args()
    db = sqlite3.connect(ROOT + "/tk828.sqlite")
    (step_base if a.step == "base" else step_t1)(db)
    db.commit()
    db.close()


if __name__ == "__main__":
    main()
