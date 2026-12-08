"""TK-965: online LightGBM per (template, side) on the Rust tables (PS-1251 §5; amendments 4–5).
Label = net $ / R $ clipped to ±3 R. Model k: first fit when 200 labels have closed (last fill), then a refit when ≥ 200 newly
closed labels AND ≥ 30 min of clock since the last fit (amendment 6). A fit at T_r uses only rows with last_ns < T_r (assert) and predicts decisions with T_r < t ≤ T_{r+1}.
PLACEBO: the same fits with the labels permuted inside each fit set. Bins: taken from the first fit set (causal) and reused.
Usage (srv): python tk965_fit.py <build dir> [--models 0,1,...] [--procs 7]
Writes <dir>/preds.bin, <dir>/preds_placebo.bin (PRD1, f32 [models × n], NaN = no fit < t) and <dir>/fits.csv."""
import argparse
import os
import sys
import time
from multiprocessing import Pool

import numpy as np

K0 = 200
GAP_NS = 30 * 60 * 10**9  # amendment 6: ≥ 30 min of clock between fits
M_WARM = int(os.environ.get("TK965_M", "10"))  # warm mode: trees added per refit (critic-approved continue-boosting scheme)


PARAMS = dict(objective="regression", n_estimators=150, learning_rate=0.05, num_leaves=15, min_child_samples=40, subsample=0.8,
              subsample_freq=1, colsample_bytree=0.8, reg_lambda=1.0, random_state=965, n_jobs=1, verbose=-1,
              force_row_wise=True)  # deterministic histogram layout; measured 18 % faster, identical predictions


def read_dec(d):
    b = np.memmap(os.path.join(d, "decisions.bin"), mode="r")  # file-backed: workers share the page cache
    assert bytes(b[:4]) == b"DEC1"
    n, nf = np.frombuffer(b[4:20], "<u8")
    n, nf = int(n), int(nf)
    o = 20
    t = np.frombuffer(b, "<i8", n, o); o += 8 * n
    et = np.frombuffer(b, "u1", n, o); o += n
    sg = np.frombuffer(b, "<f4", n, o); o += 4 * n
    X = np.frombuffer(b, "<f4", n * nf, o).reshape(n, nf)
    return t, et, sg, X


def read_lab(d):
    b = np.memmap(os.path.join(d, "labels.bin"), mode="r")
    assert bytes(b[:4]) == b"LAB1"
    n, nm = (int(x) for x in np.frombuffer(b[4:20], "<u8"))
    o = 20
    out = []
    for _ in range(nm):
        net = np.frombuffer(b, "<f4", n, o); o += 4 * n
        r = np.frombuffer(b, "<f4", n, o); o += 4 * n
        last = np.frombuffer(b, "<i8", n, o); o += 8 * n
        kind = np.frombuffer(b, "u1", n, o); o += n
        out.append((net, r, last, kind))
    return n, out


G = {}


def init(d, mode="scratch", placebo=True):
    G["mode"] = mode
    G["placebo"] = placebo
    G["t"], G["et"], G["sg"], G["X"] = read_dec(d)
    G["n"], G["lab"] = read_lab(d)


def fit_model(k):
    import lightgbm as lgb
    warm = G["mode"] == "warm"
    t, X = G["t"], G["X"]
    net, r, last, _ = G["lab"][k]
    ok = np.isfinite(net) & np.isfinite(r) & (r > 0)
    y = np.clip(np.where(ok, net / np.where(ok, r, 1.0), 0.0), -3, 3).astype(np.float32)
    n = len(t)
    pred = np.full(n, np.nan, np.float32)
    plac = np.full(n, np.nan, np.float32)
    idx_closed = np.where(ok)[0]
    order = idx_closed[np.argsort(last[idx_closed], kind="stable")]
    close_t = last[order]
    fits = []
    ref = None
    rng = np.random.default_rng(965_000 + k)
    p0 = {k2: v for k2, v in PARAMS.items() if k2 != "n_estimators"}
    p0.update(bagging_seed=965, feature_fraction_seed=965, seed=965)
    # warm state per arm (real / placebo): list of boosters, cached raw score S of every scored row, rows scored so far, labels
    arms = {nm: dict(ens=[], S=np.zeros(n), upto=0, y=y.copy()) for nm in ("real", "plac")}

    def ens_pred(ens, Xq):
        out = np.zeros(len(Xq))
        for bst in ens:
            out += bst.predict(Xq, num_threads=1)
        return out

    def warm_fit(arm, rows, m_closed, r_i, prev_m):
        st = arm
        yy = st["y"]
        if arm is arms["plac"]:  # persistent placebo: permute the labels inside the first fit set, later inside each new batch
            seg = rows[prev_m:] if prev_m else rows
            yy[seg] = rng.permutation(y[seg])
        if st["ens"]:  # score the rows closed since the last fit with the current ensemble
            new = rows[prev_m:]
            st["S"][new] = ens_pred(st["ens"], X[new])
        Xr = X[rows]
        if r_i == 0:
            ds = lgb.Dataset(Xr, label=yy[rows], reference=ref, params={"verbose": -1})
            bst = lgb.train(dict(p0), ds, num_boost_round=PARAMS["n_estimators"])
        else:
            ds = lgb.Dataset(Xr, label=yy[rows], init_score=st["S"][rows], reference=ref, params={"verbose": -1})
            pp = dict(p0)
            pp.update(bagging_seed=965 + r_i, feature_fraction_seed=965 + r_i, seed=965 + r_i)
            bst = lgb.train(pp, ds, num_boost_round=M_WARM)
        st["S"][rows] = (st["S"][rows] if r_i else 0.0) + bst.predict(Xr, num_threads=1)
        st["ens"].append(bst)
        return st["ens"]

    # amendment 6 cadence: a refit when >= K0 new closed labels AND >= GAP_NS of clock since the last fit (whichever is later)
    def next_fit(m_prev, T_prev):
        if m_prev + K0 > len(order):
            return None
        T = int(close_t[m_prev + K0 - 1]) + 1
        if T_prev is not None:
            T = max(T, T_prev + GAP_NS)
        return T, int(np.searchsorted(close_t, T, "left"))
    r_i = 0
    prev_m = 0
    cur = next_fit(0, None)
    while cur is not None:
        T, m_closed = cur
        rows = order[:m_closed]  # ALL closed rows < T, weight 1
        assert (last[rows] < T).all() and (t[rows] < T).all()
        nxt = next_fit(m_closed, T)
        # this fit predicts decisions with T < t <= next fit time
        T_next = nxt[0] if nxt is not None else np.iinfo(np.int64).max
        a, b = np.searchsorted(t, T, "right"), np.searchsorted(t, T_next, "right")
        s_real = s_plac = 0.0
        if warm:
            if ref is None:
                ref = lgb.Dataset(X[rows], free_raw_data=False, params={"verbose": -1}).construct()
            t1 = time.time()
            ens = warm_fit(arms["real"], rows, m_closed, r_i, prev_m)
            if b > a:
                pred[a:b] = ens_pred(ens, X[a:b])
            s_real = time.time() - t1
            t1 = time.time()
            ens = warm_fit(arms["plac"], rows, m_closed, r_i, prev_m)
            if b > a:
                plac[a:b] = ens_pred(ens, X[a:b])
            s_plac = time.time() - t1
        elif b > a and G["mode"] == "legacy":
            Xr = X[rows]
            if ref is None:
                ref = lgb.Dataset(Xr, free_raw_data=False, params={"verbose": -1}).construct()
            t1 = time.time()
            ds = lgb.Dataset(Xr, label=y[rows], reference=ref, params={"verbose": -1})
            bst = lgb.train(p0, ds, num_boost_round=PARAMS["n_estimators"])
            pred[a:b] = bst.predict(X[a:b], num_threads=1)
            s_real = time.time() - t1
            t1 = time.time()
            dsp = lgb.Dataset(Xr, label=rng.permutation(y[rows]), reference=ref, params={"verbose": -1})
            bsp = lgb.train(p0, dsp, num_boost_round=PARAMS["n_estimators"])
            plac[a:b] = bsp.predict(X[a:b], num_threads=1)
            s_plac = time.time() - t1
        elif b > a:
            # exact scratch fit, same trees: bin ALL closed rows once (bins = first fit set), every refit takes the prefix as a
            # binned subset (no per-call binning / construction); real and placebo share the subset, only the label changes
            t1 = time.time()
            if ref is None:
                ref = lgb.Dataset(X[rows], free_raw_data=False, params={"verbose": -1}).construct()
                full = lgb.Dataset(X[order], reference=ref, free_raw_data=False, params={"verbose": -1}).construct()
            ds = full.subset(np.arange(m_closed), params={"verbose": -1}).construct()
            ds.set_label(y[rows])
            bst = lgb.train(p0, ds, num_boost_round=PARAMS["n_estimators"])
            pred[a:b] = bst.predict(X[a:b], num_threads=1)
            s_real = time.time() - t1
            if not G["placebo"]:
                pass
            else:
                t1 = time.time()
                ds.set_label(rng.permutation(y[rows]))
                bsp = lgb.train(p0, ds, num_boost_round=PARAMS["n_estimators"])
                plac[a:b] = bsp.predict(X[a:b], num_threads=1)
                s_plac = time.time() - t1
        fits.append((k, r_i, T, len(rows), int(a), int(b), round(s_real, 4), round(s_plac, 4)))
        prev_m = m_closed
        r_i += 1
        cur = nxt
    if fits:  # completeness: every decision after the first fit time has a prediction from a fit < t
        a0 = fits[0][4]
        assert np.isfinite(pred[a0:]).all() and (not G["placebo"] or np.isfinite(plac[a0:]).all()), f"model {k}: incomplete predictions"
        print(f"model {k}: predictions complete, {n - a0} decisions x 2 arms", flush=True)
    return k, pred, plac, fits


def write_prd(path, P):
    nm, n = P.shape
    with open(path + ".tmp", "wb") as f:
        f.write(b"PRD1")
        f.write(np.array([n, nm], "<u8").tobytes())
        f.write(P.astype("<f4").tobytes())
    os.replace(path + ".tmp", path)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("dir")
    ap.add_argument("--models", default="")
    ap.add_argument("--procs", type=int, default=7)
    ap.add_argument("--scratch", action="store_true", help="old scheme: every refit trains 150 trees from scratch")
    ap.add_argument("--legacy", action="store_true", help="scratch with per-call Dataset construction (the pre-speedup code)")
    ap.add_argument("--no-placebo", action="store_true", help="real fit only; preds_placebo.bin is not written")
    ap.add_argument("--out", default="", help="output dir (default: the build dir)")
    a = ap.parse_args()
    mode = "legacy" if a.legacy else ("scratch" if a.scratch else "warm")
    out = a.out or a.dir
    os.makedirs(out, exist_ok=True)
    init(a.dir, mode, not a.no_placebo)
    n, nm = G["n"], len(G["lab"])
    models = [int(x) for x in a.models.split(",")] if a.models else list(range(nm))
    P = np.full((nm, n), np.nan, np.float32)
    Q = np.full((nm, n), np.nan, np.float32)
    t0 = time.time()
    rows = []
    with Pool(a.procs, initializer=init, initargs=(a.dir, mode, not a.no_placebo)) as pool:
        for i, (k, p, q, fits) in enumerate(pool.imap_unordered(fit_model, models)):
            P[k], Q[k] = p, q
            rows += fits
            print(f"model {k} fits {len(fits)} done {i + 1}/{len(models)} {time.time() - t0:.0f}s", flush=True)
    write_prd(os.path.join(out, "preds.bin"), P)
    if not a.no_placebo:
        write_prd(os.path.join(out, "preds_placebo.bin"), Q)
    with open(os.path.join(out, "fits.csv"), "w") as f:
        f.write("model,fit,T_ns,rows,pred_from,pred_to\n")
        for r in rows:
            f.write(",".join(str(x) for x in r) + "\n")


if __name__ == "__main__":
    sys.exit(main())
