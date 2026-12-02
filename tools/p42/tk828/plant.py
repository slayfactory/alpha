#!/usr/bin/env python3
"""TK-828 / PS-1139 T1: plant a synthetic effect into the real TK-671 table (short side) — three sizes.

  /data/tk592/venv/bin/python plant.py --out /data/p42-tk828 [--ks 0.5,1,2]

Group G = rows with feature A >= its 80th percentile AND feature B <= its median (whole file, no labels);
A / B = the first / the last feature by name among numeric features with 0 % NaN and >= 1000 distinct values.
Effect: y_net' = y_net + delta_k for every labeled row of G; delta_k = k * E1 / n_acc(G), E1 = Sigma $ of S_base
(ready tables.json of TK-671), n_acc(G) = trades the work's replica accepts and closes inside the period when the
selection is exactly the labeled evaluation rows of G. Writes <out>/t1-k<k>/data/short.parquet (+ long symlink),
<out>/g-short.parquet (win,row_id,g) and <out>/plant.json. The work's scripts are not changed."""
import argparse
import hashlib
import json
import os
import sys

import numpy as np
import pandas as pd
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq

SRC = "/data/p42-tk671/data/short.parquet.pre-f12"
LONG = "/data/p42-tk671/data/long.parquet.pre-f12"
FIT = "/data/p42-tk671/fit"
CODE = "/data/p42-tk671/code/p"
TABLES = "/data/p42-tk671/report/tables.json"


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 22), b""):
            h.update(b)
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--ks", default="0.5,1,2")
    ap.add_argument("--qa", type=float, default=0.8)
    ap.add_argument("--tag", default="t1")
    a = ap.parse_args()
    ks = [float(x) for x in a.ks.split(",")]
    os.makedirs(a.out, exist_ok=True)
    src_sha = sha(SRC)
    ns = json.load(open(os.path.join(FIT, "short", "nstar.json")))
    assert src_sha == ns["data_sha256"], "source table is not the one the work's fit used"
    t = pq.read_table(SRC)
    names = t.column_names
    feats = sorted(c for c in names if c not in ("win", "row_id", "sym") and not c.startswith("meta_") and not c.startswith("y_"))
    ok = []
    for c in feats:
        try:
            v = pc.cast(t.column(c), pa.float64()).to_numpy(zero_copy_only=False)
        except pa.ArrowInvalid:
            continue
        if np.isnan(v).any():
            continue
        if len(np.unique(v)) >= 1000:
            ok.append(c)
    fa, fb = ok[0], ok[-1]
    va = pc.cast(t.column(fa), pa.float64()).to_numpy(zero_copy_only=False)
    vb = pc.cast(t.column(fb), pa.float64()).to_numpy(zero_copy_only=False)
    qa, qb = float(np.quantile(va, a.qa)), float(np.quantile(vb, 0.5))
    g = (va >= qa) & (vb <= qb)
    win = np.asarray(pc.cast(t.column("win"), pa.string()).to_numpy(zero_copy_only=False), dtype=object)
    rid = t.column("row_id").to_numpy().astype(np.int64)
    gdf = pd.DataFrame({"win": win, "row_id": rid, "g": g})
    gdf.to_parquet(os.path.join(a.out, "g-short.parquet" if a.tag == "t1" else "g-%s.parquet" % a.tag), index=False)
    y_has = pc.fill_null(pc.cast(t.column("y_has"), pa.bool_()), False).to_numpy(zero_copy_only=False)

    # n_acc(G) by the work's own replica
    sys.path.insert(0, CODE)
    import tk671_report as R
    dd = os.path.join(a.out, "orig-data")
    os.makedirs(dd, exist_ok=True)
    for s, p in (("short", SRC), ("long", LONG)):
        lp = os.path.join(dd, s + ".parquet")
        if not os.path.lexists(lp):
            os.symlink(p, lp)
    data = R.read_side(dd, "short")
    pred = R.read_pred(FIT, "short")
    df = pred.merge(data, on=["win", "row_id"], how="inner", validate="one_to_one").merge(gdf, on=["win", "row_id"], how="left", validate="one_to_one")
    ab = df["meta_abs_ms"].to_numpy(np.int64)
    df = df[(ab >= R.START_MS) & (ab < R.END_MS)]
    lab, _ = R.labeled_mask(df)
    d = df[lab]
    sym_id = {n: i for i, n in enumerate(sorted(d["sym"].unique().tolist()))}
    c = R.Cand(d["meta_abs_ms"].to_numpy(np.int64), d["meta_dist_e8"].to_numpy(np.int64), d["sym"].map(sym_id).to_numpy(np.int64), d["meta_level_px_e8"].to_numpy(np.int64),
               d["y_exit_ms"].to_numpy(np.int64), d["y_stop"].to_numpy(float) == 1.0, d["y_net"].to_numpy(float), extra=dict(g=d["g"].to_numpy(bool)))
    pos = np.nonzero(c.x["g"])[0]
    tr = R.run_line(c, pos)
    n_acc, oracle_sum = int(len(tr["net"])), float(tr["net"].sum())
    e1 = float(json.load(open(TABLES))["lines"]["S_base"]["total"]["sum"])
    info = dict(tag=a.tag, qa_level=a.qa, src=SRC, src_sha256=src_sha, feature_a=fa, feature_b=fb, q80_a=qa, q50_b=qb, eligible_features=len(ok), rows=int(len(g)), g_rows=int(g.sum()),
                g_share=float(g.mean()), g_labeled=int((g & y_has).sum()), eval_labeled_rows=int(len(d)), eval_g_rows=int(len(pos)), n_acc=n_acc,
                oracle_sum_before=oracle_sum, e1=e1, mean_y_net_labeled=float(np.nanmean(pc.cast(t.column("y_net"), pa.float64()).to_numpy(zero_copy_only=False)[y_has])),
                report_sha256=sha(os.path.join(CODE, "tk671_report.py")), fit_sha256=sha(os.path.join(CODE, "tk671_fit.py")), plants={})
    yi = names.index("y_net")
    y = pc.cast(t.column("y_net"), pa.float64()).to_numpy(zero_copy_only=False).copy()
    for k in ks:
        delta = k * e1 / n_acc
        y2 = y.copy()
        m = g & y_has
        y2[m] = y2[m] + delta
        arr = pa.array(y2, type=pa.float64(), mask=np.isnan(y2)).cast(t.schema.field("y_net").type)
        t2 = t.set_column(yi, t.schema.field("y_net"), arr)
        kd = os.path.join(a.out, "%s-k%g" % (a.tag, k), "data")
        os.makedirs(kd, exist_ok=True)
        pq.write_table(t2, os.path.join(kd, "short.parquet"), compression="zstd")
        lp = os.path.join(kd, "long.parquet")
        if not os.path.lexists(lp):
            os.symlink(LONG, lp)
        info["plants"]["%g" % k] = dict(delta=delta, oracle_gain=delta * n_acc, oracle_sum_after=oracle_sum + delta * n_acc)
        del t2, y2
    json.dump(info, open(os.path.join(a.out, "plant.json" if a.tag == "t1" else "plant-%s.json" % a.tag), "w"), indent=1)
    print(json.dumps(info, indent=1))


if __name__ == "__main__":
    main()
