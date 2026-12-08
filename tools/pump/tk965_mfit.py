"""TK-965 amendment 8 / PS-1258 §2: 19 quantile LightGBM market models, online, on the Rust tables.

Inputs in <dir> (`alpha pump mlabels`): decisions.bin (47 features, as for tk965_fit.py) and mlabels.bin (MLB1: 11 market
labels in sigma5 units + close times, see src/pump/io.rs).
Models (order of the output columns): U_5m, D_5m, U_60m, D_60m x q {0.1, 0.5, 0.9} (12), U_nd, D_nd x q {0.5, 0.9} (4),
S_1, S_2, S_4 x q 0.5 (3). Objective `quantile` (alpha = q), 150 trees, lr 0.05, 15 leaves, min_child 40, bagging 0.8 every
iteration, feature_fraction 0.8, lambda_l2 1, seed 965, one thread per process.
Schedule PER MODEL (as the amendment-6 cadence of tk965_fit.py): the first fit when 200 labels have closed; a refit when
>= 200 newly closed labels AND >= 30 min of clock since the last fit. A fit at T_r uses ALL rows whose label closed < T_r,
weight 1 (asserted), from scratch (150 trees). The decisions with T_r < t <= T_{r+1} are predicted by that fit (asserted);
before the first fit: NaN. Quantile crossings are not repaired.
PLACEBO twins: the same schedule and rows, the labels permuted inside each fit set (rng keyed (965, model, fit)).
Bins: every fit set is binned on its own rows (exact scratch fit, causal). The convention of tk965_fit.py (bin edges of the
first fit set, 200 rows, reused through a reference Dataset) is `--first-bins`: it makes every feature that is constant in the first
200 closed rows (FIGHT: liquidation sums and the funding rate, features 28 / 29 / 31 / 35) trivial for the whole run, so it is not the
default. With `--first-bins` every refit takes a binned subset of the full closed-row Dataset instead of constructing one
(`--selftest` / test_tk965_mfit.py: identical predictions to a fresh Dataset(X[rows], reference=first)).
Usage (srv): /data/tk965/venv/bin/python tk965_mfit.py <dir> [--procs 7] [--out DIR] [--resume] [--no-placebo]
Writes <out>/mpreds.bin, mpreds_placebo.bin (little-endian f32, n_dec x 19 row-major, NaN = no fit < t), mpreds.json
(sidecar: names, fit counts, fit times), mfits.csv (one row per scheduled fit), parts/ (per-job results for --resume)."""
import argparse
import json
import os
import sys
import time
from multiprocessing import Pool, Value

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402  (read_dec, write_prd style helpers)

I64MAX = np.iinfo(np.int64).max
K0 = 200
GAP_NS = 30 * 60 * 10**9
ML_NAMES = ["U_5m", "D_5m", "U_60m", "D_60m", "U_nd", "D_nd", "R_5m", "R_60m", "S_1", "S_2", "S_4"]
SPEC = (
    [(lb, q) for lb in ("U_5m", "D_5m", "U_60m", "D_60m") for q in (0.1, 0.5, 0.9)]
    + [(lb, q) for lb in ("U_nd", "D_nd") for q in (0.5, 0.9)]
    + [(lb, 0.5) for lb in ("S_1", "S_2", "S_4")]
)
NAMES = [f"{lb}_q{int(round(q * 100)):02d}" for lb, q in SPEC]
NM = len(SPEC)
PARAMS = dict(learning_rate=0.05, num_leaves=15, min_child_samples=40, bagging_fraction=0.8, bagging_freq=1,
              feature_fraction=0.8, lambda_l2=1.0, seed=965, bagging_seed=965, feature_fraction_seed=965,
              num_threads=1, verbose=-1, force_row_wise=True)
N_TREES = 150

G = {}
PROG = {}


def read_mlab(d):
    """-> n, close i64[11][n], val f32[11][n], flags u8[n] (memory-mapped)."""
    b = np.memmap(os.path.join(d, "mlabels.bin"), mode="r")
    assert bytes(b[:4]) == b"MLB1", "not an MLB1 file"
    n, nl = (int(x) for x in np.frombuffer(b[8:24], "<u8"))
    assert nl == len(ML_NAMES), f"{nl} labels in the file, expected {len(ML_NAMES)}"
    o = 24
    close = np.frombuffer(b, "<i8", nl * n, o).reshape(nl, n)
    o += 8 * nl * n
    val = np.frombuffer(b, "<f4", nl * n, o).reshape(nl, n)
    o += 4 * nl * n
    flags = np.frombuffer(b, "u1", n, o)
    assert o + n == len(b), "mlabels.bin: unexpected length"
    return n, close, val, flags


def schedule(close_sorted, k0=K0, gap=GAP_NS):
    """Fit schedule from the sorted close times of one model: list of (T, rows closed < T)."""
    out, m_prev, t_prev = [], 0, None
    while m_prev + k0 <= len(close_sorted):
        T = int(close_sorted[m_prev + k0 - 1]) + 1
        if t_prev is not None:
            T = max(T, t_prev + gap)
        m = int(np.searchsorted(close_sorted, T, "left"))
        out.append((T, m))
        m_prev, t_prev = m, T
    return out


def closed_order(close, val):
    """Rows with a usable label, ordered by close time (stable)."""
    cen = close == I64MAX
    assert (cen == ~np.isfinite(val)).all(), "censored (NaN) and close = i64::MAX must coincide"
    idx = np.where(~cen)[0]
    order = idx[np.argsort(close[idx], kind="stable")]
    return order, close[order]


def lgb_params(q):
    p = dict(PARAMS)
    p.update(objective="quantile", alpha=float(q))
    return p


def check_placebo(y, yp, rows=None, rows_real=None):
    """PLACEBO = a permutation of the fit set's OWN labels over the SAME rows (features untouched): same length, same sorted
    label multiset, not the identity, same row ids as the real twin's fit set."""
    assert yp.shape == y.shape, "placebo labels: different length than the fit set"
    assert np.array_equal(np.sort(yp), np.sort(y)), "placebo labels are not a permutation of the fit set labels"
    assert len(y) < 20 or not np.array_equal(yp, y), "placebo labels equal the real labels (identity permutation)"
    if rows is not None:
        assert np.array_equal(rows, rows_real), "placebo fit rows differ from the real twin's fit rows"


def placebo_labels(y, k, i, rows=None, rows_real=None):
    """The permuted labels of fit i of model k (rng keyed (965, model, fit)), asserted by check_placebo."""
    yp = np.random.default_rng([965, k, i]).permutation(y)
    check_placebo(y, yp, rows, rows_real)
    return yp


def fit_arrays(t, X, y_all, close_all, q, k, placebo, k0=K0, gap=GAP_NS, rebin=True, on_fit=None, fresh=False,
               only=None, keep=False):
    """One model, one twin. t i64[n] decision times, X f32[n, nf], y_all f32[n] label (NaN censored), close_all i64[n].
    -> pred f32[n] (NaN before the first fit), list of fit dicts. `fresh` = construct every Dataset from scratch with the
    first fit set as the bin reference (slow reference path of the identity check). `only` = train just that fit index
    (pipeline checks); `keep` = put the booster, the fit rows and their true labels into the fit dict."""
    import lightgbm as lgb
    n = len(t)
    order, close_t = closed_order(close_all, y_all)
    sched = schedule(close_t, k0, gap)
    pred = np.full(n, np.nan, np.float32)
    fits = []
    params = lgb_params(q)
    ref = full = None
    dsp = {"verbose": -1}
    for i, (T, m) in enumerate(sched):
        rows = order[:m]
        assert (close_all[rows] < T).all() and (t[rows] < T).all(), "a label that is not closed before T_r is in the fit set"
        T_next = sched[i + 1][0] if i + 1 < len(sched) else I64MAX
        a, b = int(np.searchsorted(t, T, "right")), int(np.searchsorted(t, T_next, "right"))
        if only is not None and i != only:
            continue
        if ref is None and not rebin:
            ref = lgb.Dataset(X[rows], free_raw_data=False, params=dsp).construct()  # bins = the first fit set
            if not fresh:
                full = lgb.Dataset(X[order], reference=ref, free_raw_data=False, params=dsp).construct()
        rec = dict(fit=i, T=T, rows=m, a=a, b=b, s=0.0, trained=False)
        if b > a:
            assert (t[a:b] > T).all() and (t[a:b] <= T_next).all(), "prediction from a fit that is not before t"
            t1 = time.time()
            y = y_all[rows]
            if placebo:
                y = placebo_labels(y, k, i, rows, order[:m])
            if rebin:
                ds = lgb.Dataset(X[rows], label=y, params=dsp)
            elif fresh:
                ds = lgb.Dataset(X[rows], label=y, reference=ref, params=dsp)
            else:
                ds = full.subset(np.arange(m), params=dsp).construct()
                ds.set_label(y)
            bst = lgb.train(params, ds, num_boost_round=N_TREES)
            pred[a:b] = bst.predict(np.ascontiguousarray(X[a:b]), num_threads=1)
            rec["s"] = round(time.time() - t1, 4)
            rec["trained"] = True
            if keep:
                rec.update(bst=bst, rows_idx=rows, y_true=y_all[rows])
        fits.append(rec)
        if on_fit:
            on_fit(rec)
    return pred, fits


def init(d, rebin, total_work, spec=None):
    G["spec"] = spec or SPEC
    G["t"], G["et"], G["sg"], G["X"] = F.read_dec(d)
    G["n"], G["close"], G["val"], G["flags"] = read_mlab(d)
    assert G["n"] == len(G["t"]), "decisions.bin and mlabels.bin disagree on n"
    G["rebin"] = rebin
    G["t0"] = time.time()
    G["total"] = total_work


def init_pool(d, rebin, total_work, spec, done, nxt):
    init(d, rebin, total_work, spec)
    PROG["done"], PROG["next"] = done, nxt


def run_job(job):
    k, placebo = job
    lb, q = G["spec"][k]
    name = f"{lb}_q{int(round(q * 100)):02d}"
    li = ML_NAMES.index(lb)

    def on_fit(rec):
        if PROG and rec["trained"]:
            with PROG["done"].get_lock():
                PROG["done"].value += rec["rows"]
                frac = PROG["done"].value / max(G["total"], 1.0)
            if frac >= PROG["next"].value:
                with PROG["next"].get_lock():
                    if frac >= PROG["next"].value:
                        PROG["next"].value = (int(frac * 20) + 1) / 20.0
                        el = time.time() - G["t0"]
                        print(f"progress {100 * frac:.0f} % of fit work, elapsed {el:.0f} s, ETA {el / frac - el:.0f} s", flush=True)

    t1 = time.time()
    pred, fits = fit_arrays(G["t"], G["X"], G["val"][li], G["close"][li], q, k, placebo, rebin=G["rebin"], on_fit=on_fit)
    print(f"model {name} {'placebo' if placebo else 'real'}: {sum(f['trained'] for f in fits)} fits of {len(fits)} scheduled, "
          f"{time.time() - t1:.0f} s", flush=True)
    return k, placebo, pred, fits


def plan(t, close, val, spec=None, k0=K0, gap=GAP_NS):
    """Per model: schedule + the fit work (rows of the fits that predict at least one decision)."""
    out = []
    for lb, q in spec or SPEC:
        li = ML_NAMES.index(lb)
        order, close_t = closed_order(close[li], val[li])
        sched = schedule(close_t, k0, gap)
        work = 0.0
        for i, (T, m) in enumerate(sched):
            T_next = sched[i + 1][0] if i + 1 < len(sched) else I64MAX
            if np.searchsorted(t, T_next, "right") > np.searchsorted(t, T, "right"):
                work += m
        out.append(dict(n_closed=int(len(order)), n_sched=len(sched), work=work,
                        T_first=sched[0][0] if sched else None))
    return out


def write_mpreds(path, P):
    n, nm = P.shape
    with open(path + ".tmp", "wb") as f:
        f.write(np.ascontiguousarray(P, "<f4").tobytes())
    os.replace(path + ".tmp", path)


def check_complete(name, p, t, T_first):
    """Every decision after the first fit time has a finite prediction, none before."""
    if T_first is None:
        assert not np.isfinite(p).any(), f"{name}: predictions without a fit"
        return
    a0 = int(np.searchsorted(t, T_first, "right"))
    assert np.isfinite(p[a0:]).all(), f"{name}: incomplete after the first fit"
    assert not np.isfinite(p[:a0]).any(), f"{name}: prediction before the first fit"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("dir", nargs="?")
    ap.add_argument("--procs", type=int, default=7)
    ap.add_argument("--out", default="")
    ap.add_argument("--models", default="", help="comma list of model indices 0..18 (default all); needs --tag")
    ap.add_argument("--extra", default="", help="extra models label:q[,label:q] fitted alone with the same scheme (indices 19..); needs --tag")
    ap.add_argument("--tag", default="", help="output suffix: mpreds_<tag>.bin, mpreds_<tag>_placebo.bin, mpreds_<tag>.json, mfits_<tag>.csv, parts_<tag>/")
    ap.add_argument("--no-placebo", action="store_true")
    ap.add_argument("--resume", action="store_true", help="reuse parts/ of finished jobs")
    ap.add_argument("--first-bins", action="store_true", help="bin edges of the first fit set for every fit (tk965_fit.py convention; default: each fit set on its own rows)")
    ap.add_argument("--selftest", action="store_true")
    a = ap.parse_args()
    if a.selftest:
        return selftest()
    extra = [(x.split(":")[0], float(x.split(":")[1])) for x in a.extra.split(",")] if a.extra else []
    assert all(lb in ML_NAMES for lb, _ in extra), "unknown label in --extra"
    assert a.tag or not (a.models or extra), "--models / --extra need --tag (mpreds.bin of the 19 is never overwritten)"
    spec = SPEC + extra
    names = [f"{lb}_q{int(round(q * 100)):02d}" for lb, q in spec]
    sfx = f"_{a.tag}" if a.tag else ""
    out = a.out or a.dir
    os.makedirs(os.path.join(out, f"parts{sfx}"), exist_ok=True)
    init(a.dir, not a.first_bins, 0.0, spec)
    n, t = G["n"], G["t"]
    if extra:
        models = list(range(NM, NM + len(extra)))
    else:
        models = [int(x) for x in a.models.split(",")] if a.models else list(range(NM))
    ncol = len(extra) if extra else NM
    col = {k: (k - NM if extra else k) for k in models}
    pl = plan(t, G["close"], G["val"], spec)
    for k in models:
        print(f"{names[k]:>10}: closed {pl[k]['n_closed']}, scheduled fits {pl[k]['n_sched']}, fit work {pl[k]['work']:.3g} rows", flush=True)
    twins = [False] if a.no_placebo else [False, True]
    jobs = sorted(((k, p) for k in models for p in twins), key=lambda j: -pl[j[0]]["work"])  # longest first
    total = sum(pl[k]["work"] for k, _ in jobs)
    part = lambda k, p: os.path.join(out, f"parts{sfx}", f"m{k:02d}_{'plac' if p else 'real'}.npz")  # noqa: E731
    P = {False: np.full((n, ncol), np.nan, np.float32), True: np.full((n, ncol), np.nan, np.float32)}
    fits_all = {}
    todo = []
    for k, p in jobs:
        if a.resume and os.path.exists(part(k, p)):
            z = np.load(part(k, p), allow_pickle=False)
            P[p][:, col[k]] = z["pred"]
            fits_all[(k, p)] = json.loads(str(z["fits"]))
            print(f"resumed {names[k]} {'placebo' if p else 'real'}", flush=True)
        else:
            todo.append((k, p))
    done_work = sum(pl[k]["work"] for k, p in jobs if (k, p) not in todo)
    t0 = time.time()
    print(f"{len(todo)} jobs, total fit work {total:.3g} rows, {a.procs} procs", flush=True)
    done, nxt = Value("d", done_work), Value("d", 0.05)
    with Pool(a.procs, initializer=init_pool, initargs=(a.dir, not a.first_bins, total, spec, done, nxt)) as pool:
        for k, p, pred, fits in pool.imap_unordered(run_job, todo):
            P[p][:, col[k]] = pred
            fits_all[(k, p)] = fits
            np.savez(part(k, p), pred=pred, fits=json.dumps(fits))
    wall = time.time() - t0
    side = dict(n_dec=int(n), n_models=ncol, layout=f"little-endian f32, n_dec x {ncol} row-major, NaN = no fit before t",
                names=[names[k] for k in models], labels=[spec[k][0] for k in models], q=[spec[k][1] for k in models],
                params=dict(PARAMS, objective="quantile", n_trees=N_TREES), k0=K0, gap_ns=GAP_NS,
                bins="first fit set" if a.first_bins else "each fit set", wall_s=round(wall, 1), models={})
    with open(os.path.join(out, f"mfits{sfx}.csv"), "w") as f:
        f.write("model,name,twin,fit,T_ns,rows,pred_from,pred_to,secs,trained\n")
        for (k, p), fits in sorted(fits_all.items()):
            for r in fits:
                f.write(f"{k},{names[k]},{'placebo' if p else 'real'},{r['fit']},{r['T']},{r['rows']},{r['a']},{r['b']},{r['s']},{int(r['trained'])}\n")
    for k in models:
        d = dict(n_closed=pl[k]["n_closed"], n_sched=pl[k]["n_sched"], T_first_ns=pl[k]["T_first"])
        for p in twins:
            fits = fits_all[(k, p)]
            tr = [r for r in fits if r["trained"]]
            check_complete(f"{names[k]} {'placebo' if p else 'real'}", P[p][:, col[k]], t, pl[k]["T_first"])
            d["placebo" if p else "real"] = dict(n_trained=len(tr), fit_s_total=round(sum(r["s"] for r in tr), 1),
                                                 fit_s_mean=round(float(np.mean([r["s"] for r in tr])), 3) if tr else None)
        side["models"][names[k]] = d
    write_mpreds(os.path.join(out, f"mpreds{sfx}.bin"), P[False])
    if not a.no_placebo:
        write_mpreds(os.path.join(out, f"mpreds{sfx}_placebo.bin"), P[True])
    with open(os.path.join(out, f"mpreds{sfx}.json"), "w") as f:
        json.dump(side, f, indent=1)
    print(f"done in {wall:.0f} s; models {', '.join(names[k] for k in models)}", flush=True)


def selftest():
    """Identity: the subset path equals a fresh Dataset(X[rows], reference=first fit set); causal: changing everything after a cut
    does not change the predictions up to the cut."""
    rng = np.random.default_rng(1)
    n, nf = 4000, 12
    t = np.cumsum(rng.integers(1, 5_000_000_000, n)).astype(np.int64)
    X = rng.normal(size=(n, nf)).astype(np.float32)
    X[rng.random((n, nf)) < 0.05] = np.nan
    y = (X[:, 0].copy() * 2 + rng.standard_t(3, n)).astype(np.float32)
    y[np.isnan(y)] = 0.0
    close = t + rng.integers(1, 600, n) * 1_000_000_000
    close[-300:] = I64MAX
    y[-300:] = np.nan
    p1, f1 = fit_arrays(t, X, y, close, 0.9, 3, False, k0=100, rebin=False)
    p2, f2 = fit_arrays(t, X, y, close, 0.9, 3, False, k0=100, rebin=False, fresh=True)
    assert np.array_equal(p1, p2, equal_nan=True), "subset path differs from a fresh Dataset with the same reference"
    assert sum(r["trained"] for r in f1) > 5
    pp, _ = fit_arrays(t, X, y, close, 0.9, 3, True, k0=100, rebin=False)
    assert not np.array_equal(p1, pp, equal_nan=True)
    pr, fr = fit_arrays(t, X, y, close, 0.9, 3, False, k0=100)  # default: every fit set binned on its own rows
    assert [r["T"] for r in fr] == [r["T"] for r in f1] and not np.array_equal(p1, pr, equal_nan=True)
    cut = t[n // 2]
    X2, y2, c2 = X.copy(), y.copy(), close.copy()
    after = t > cut
    X2[after] = rng.normal(size=(after.sum(), nf)).astype(np.float32)
    later = (close > cut) & (close != I64MAX)
    y2[later] = rng.normal(size=later.sum()).astype(np.float32) * 50
    m = t <= cut
    for rb in (True, False):
        q1, _ = fit_arrays(t, X, y, close, 0.5, 4, False, k0=100, rebin=rb)
        q2, _ = fit_arrays(t, X2, y2, c2, 0.5, 4, False, k0=100, rebin=rb)
        assert np.isfinite(q1[m]).any() and np.array_equal(q1[m], q2[m], equal_nan=True), f"predictions up to the cut changed with data after it (rebin {rb})"
    print("selftest ok:", sum(r["trained"] for r in f1), "fits identical to the fresh-Dataset path; causal check passed", flush=True)


if __name__ == "__main__":
    sys.exit(main())
