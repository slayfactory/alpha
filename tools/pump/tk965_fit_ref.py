"""TK-965 stage 2 REFERENCE (LightGBM scratch for the gate of the Rust GBM): identical to tk965_fit.py except the PLACEBO permutation (a stable argsort of hashed positions, so the Rust fit can use the same permuted labels), --max-fits, --trees, --seed, seconds per fit in fits.csv.
Original: TK-965: online LightGBM per (template, side) on the Rust tables (PS-1251 §5; amendments 4–5).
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
RECENT = 10**12  # critic 08.12 09:03: subsample WITHDRAWN — every refit uses all closed rows < T, weight 1


def splitmix64(x):
    x = (x + np.uint64(0x9E3779B97F4A7C15)) & np.uint64(0xFFFFFFFFFFFFFFFF)
    x = ((x ^ (x >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)) & np.uint64(0xFFFFFFFFFFFFFFFF)
    x = ((x ^ (x >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)) & np.uint64(0xFFFFFFFFFFFFFFFF)
    return x ^ (x >> np.uint64(31))


def keep_mask(n):
    """Fixed 1-in-4 subsample of decision ids (seed 965); the Rust RL replay uses the same function."""
    with np.errstate(over="ignore"):
        return splitmix64(np.arange(n, dtype=np.uint64) ^ np.uint64(965)) % np.uint64(4) == 0
PARAMS = dict(objective="regression", n_estimators=150, learning_rate=0.05, num_leaves=15, min_child_samples=40, subsample=0.8,
              subsample_freq=1, colsample_bytree=0.8, reg_lambda=1.0, random_state=965, n_jobs=1, verbose=-1,
              force_row_wise=True)  # deterministic histogram layout; measured 18 % faster, identical predictions


def read_dec(d):
    b = open(os.path.join(d, "decisions.bin"), "rb").read()
    assert b[:4] == b"DEC1"
    n, nf = np.frombuffer(b[4:20], "<u8")
    n, nf = int(n), int(nf)
    o = 20
    t = np.frombuffer(b, "<i8", n, o); o += 8 * n
    et = np.frombuffer(b, "u1", n, o); o += n
    sg = np.frombuffer(b, "<f4", n, o); o += 4 * n
    X = np.frombuffer(b, "<f4", n * nf, o).reshape(n, nf)
    return t, et, sg, X


def read_lab(d):
    b = open(os.path.join(d, "labels.bin"), "rb").read()
    assert b[:4] == b"LAB1"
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
ARGS = {}


def perm_labels(y, k, r):
    """Placebo labels, the same as the Rust `fit::permuted`: stable argsort of splitmix64 keys of positions."""
    with np.errstate(over="ignore"):
        keys = splitmix64(np.arange(len(y), dtype=np.uint64) ^ np.uint64((k << 48) ^ (r << 32) ^ 0x965))
    return y[np.argsort(keys, kind="stable")]



def init(d):
    G["t"], G["et"], G["sg"], G["X"] = read_dec(d)
    G["n"], G["lab"] = read_lab(d)
    global KEEP
    KEEP = keep_mask(len(G["t"]))


def fit_model(k):
    import lightgbm as lgb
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
    # amendment 6 cadence: a refit when ≥ K0 new closed labels AND ≥ GAP_NS of clock since the last fit (whichever is later)
    def next_fit(m_prev, T_prev):
        if m_prev + K0 > len(order):
            return None
        T = int(close_t[m_prev + K0 - 1]) + 1
        if T_prev is not None:
            T = max(T, T_prev + GAP_NS)
        return T, int(np.searchsorted(close_t, T, "left"))
    r_i = 0
    cur = next_fit(0, None)
    nfit = 0
    while cur is not None and nfit < ARGS["max_fits"]:
        T, m_closed = cur
        # deviation 08.12 (critic): every row of the last RECENT closed labels; older rows 1-in-4 by a fixed hash of the
        # decision id (the same rows at every refit) with weight 4
        old, rows = order[: max(0, m_closed - RECENT)], order[max(0, m_closed - RECENT) : m_closed]
        old = old[KEEP[old]]
        w = np.r_[np.full(len(old), 4.0, np.float32), np.ones(len(rows), np.float32)]
        rows = np.r_[old, rows]
        assert (last[rows] < T).all() and (t[rows] < T).all()
        nxt = next_fit(m_closed, T)
        # this fit predicts decisions with T < t ≤ next fit time
        T_next = nxt[0] if nxt is not None else np.iinfo(np.int64).max
        a, b = np.searchsorted(t, T, "right"), np.searchsorted(t, T_next, "right")
        if b > a:
            Xr = X[rows]
            if ref is None:
                ref = lgb.Dataset(Xr, free_raw_data=False, params={"verbose": -1}).construct()
            ds = lgb.Dataset(Xr, label=y[rows], weight=w, reference=ref, params={"verbose": -1})
            yp = perm_labels(y[rows], k, r_i)
            dsp = lgb.Dataset(Xr, label=yp, weight=w, reference=ref, params={"verbose": -1})
            p = {k2: v for k2, v in PARAMS.items() if k2 != "n_estimators"}
            p.update(bagging_seed=965, feature_fraction_seed=965, seed=965)
            p.update(bagging_seed=ARGS["seed"], feature_fraction_seed=ARGS["seed"], seed=ARGS["seed"])
            t0 = time.time()
            bst = lgb.train(p, ds, num_boost_round=ARGS["trees"])
            t1 = time.time()
            bsp = lgb.train(p, dsp, num_boost_round=ARGS["trees"])
            t2 = time.time()
            pred[a:b] = bst.predict(X[a:b])
            plac[a:b] = bsp.predict(X[a:b])
            nfit += 1
            secs = (t1 - t0, t2 - t1)
        else:
            secs = (0.0, 0.0)
        fits.append((k, r_i, T, len(rows), int(a), int(b), round(secs[0], 4), round(secs[1], 4)))
        r_i += 1
        cur = nxt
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
    ap.add_argument("--max-fits", type=int, default=10**9)
    ap.add_argument("--trees", type=int, default=150)
    ap.add_argument("--seed", type=int, default=965)
    ap.add_argument("--out", default="")
    a = ap.parse_args()
    ARGS.update(max_fits=a.max_fits, trees=a.trees, seed=a.seed)
    init(a.dir)
    n, nm = G["n"], len(G["lab"])
    models = [int(x) for x in a.models.split(",")] if a.models else list(range(nm))
    P = np.full((nm, n), np.nan, np.float32)
    Q = np.full((nm, n), np.nan, np.float32)
    t0 = time.time()
    rows = []
    with Pool(a.procs, initializer=init, initargs=(a.dir,)) as pool:
        for i, (k, p, q, fits) in enumerate(pool.imap_unordered(fit_model, models)):
            P[k], Q[k] = p, q
            rows += fits
            print(f"model {k} fits {len(fits)} done {i + 1}/{len(models)} {time.time() - t0:.0f}s", flush=True)
    od = a.out or a.dir
    os.makedirs(od, exist_ok=True)
    write_prd(os.path.join(od, "preds.bin"), P)
    write_prd(os.path.join(od, "preds_placebo.bin"), Q)
    with open(os.path.join(od, "fits.csv"), "w") as f:
        f.write("model,fit,T_ns,rows,pred_from,pred_to\n")
        for r in rows:
            f.write(",".join(str(x) for x in r) + "\n")


if __name__ == "__main__":
    sys.exit(main())
