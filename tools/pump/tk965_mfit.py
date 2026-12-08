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
`--features v2` (amendment 10 / PS-1261): the market models see transform_v2 of the 47 features: f35 funding rate and f37 premium ->
trailing-24 h z-score on a one-minute grid (grid_z), f38 / f39 -> f / (f45 * 1e4), f40 / f41 -> min(f, 1440), all else unchanged.
`--prior DIR` (transfer, amendment 14): the decisions and labels of an earlier pump (DIR = its mfit dir) are put BEFORE this
pump's rows (all prior times and closes < the first own decision time, asserted); the schedule runs over both, so the fits
continue from the prior pump's last fit set and every later fit uses prior + own rows closed < T_r. Only fits that predict an
own decision are trained; outputs cover the own decisions only. `--features v2` transforms each pump on its own clock.
`--with-r60`: the 19 models and R_60m q0.5 in one run (mpreds.bin = 19 columns, mpreds_r60.bin = 1 column, twins likewise).
Usage (srv): /data/tk965/venv/bin/python tk965_mfit.py <dir> [--procs 7] [--out DIR] [--resume] [--no-placebo] [--features v2] [--with-r60]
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
               only=None, keep=False, skip_before=0):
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
        a = max(a, skip_before)  # transfer: the prior pump's decisions are not predicted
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


MIN_NS = 60 * 10**9
V2_Z = (35, 37)  # funding rate, mark - index premium: trailing-24 h z-score on a one-minute grid
V2_SIGMA = (38, 39)  # distance to the rolling 24 h high / low (bps) -> sigma5 units
V2_CAP = (40, 41)  # age of the 24 h high / low (min), capped
Z_WIN_MIN, Z_WARM_NS, Z_EPS = 1440, 2 * 3600 * 10**9, 1e-12


def grid_z(t, x):
    """Trailing-24 h z-score of one feature on a time grid (amendment 10 §1, PS-1261): the grid = every whole minute (multiples of
    60 s of the clock) in [t_d - 24 h, t_d), the grid value = the last finite value of the feature at a decision point at or
    before the mark (so only decisions strictly before d), z = (x_d - mean) / sd over the grid values (population sd). NaN until
    2 h after the first finite value, when x_d is NaN, or when sd < 1e-12. t i64[n] (increasing), x f[n] -> f64[n]."""
    n = len(t)
    out = np.full(n, np.nan)
    fin = np.isfinite(x)
    if not fin.any():
        return out
    tf, xf = t[fin], x[fin].astype(np.float64)
    b = -((-t) // MIN_NS)  # ceil(t / 60 s): the marks strictly before t_d are k < b
    k_lo = int(-((-tf[0]) // MIN_NS))  # the first mark that has a value
    k_hi = int(b.max()) - 1
    if k_hi < k_lo:
        return out
    marks = np.arange(k_lo, k_hi + 1, dtype=np.int64) * MIN_NS
    gv = xf[np.searchsorted(tf, marks, side="right") - 1]
    mean = np.full(k_hi - k_lo + 2, np.nan)
    sd = np.full(k_hi - k_lo + 2, np.nan)
    for bb in np.unique(b):  # one window per distinct b: the marks [b - 1440, b)
        lo = max(int(bb) - Z_WIN_MIN, k_lo)
        if int(bb) <= lo:
            continue
        w = gv[lo - k_lo:int(bb) - k_lo]
        mean[int(bb) - k_lo], sd[int(bb) - k_lo] = w.mean(), w.std()
    bi = np.clip(b - k_lo, 0, k_hi + 1 - k_lo)
    ok = fin & (b > k_lo) & (t - tf[0] >= Z_WARM_NS) & (sd[bi] >= Z_EPS)
    out[ok] = (x[ok].astype(np.float64) - mean[bi][ok]) / sd[bi][ok]
    return out


def transform_v2(t, X):
    """Features v2 (amendment 10 §1): f35 / f37 -> trailing-24 h z-score (grid_z), f38 / f39 -> f / (f45 * 1e4) (sigma5 of the
    decision, unfloored; NaN when sigma5 is NaN or <= 0), f40 / f41 -> min(f, 1440); every other column unchanged. Returns a new
    f32 array; row d is a function of rows <= d only (the statistics use rows < d)."""
    X2 = np.array(X, dtype=np.float32, copy=True)
    for j in V2_Z:
        X2[:, j] = grid_z(t, X[:, j]).astype(np.float32)
    s5 = X[:, 45].astype(np.float64)
    with np.errstate(divide="ignore", invalid="ignore"):
        for j in V2_SIGMA:
            v = X[:, j].astype(np.float64) / (s5 * 1e4)
            X2[:, j] = np.where(np.isfinite(s5) & (s5 > 0), v, np.nan).astype(np.float32)
    for j in V2_CAP:
        X2[:, j] = np.minimum(X[:, j], np.float32(1440.0))
    return X2


def load_pump(d, features):
    t, _et, _sg, X = F.read_dec(d)
    if features == "v2":
        X = transform_v2(t, X)
    n, close, val, _flags = read_mlab(d)
    assert n == len(t), "decisions.bin and mlabels.bin disagree on n"
    return t, X, close, val


def init(d, rebin, total_work, spec=None, features="v1", prior=None):
    G["spec"] = spec or SPEC
    t, X, close, val = load_pump(d, features)
    G["n_prior"] = 0
    if prior:
        tp, Xp, cp, vp = load_pump(prior, features)
        fin = cp != I64MAX
        assert tp.max() < t.min() and (cp[fin] < t.min()).all(), "prior pump: a decision or a label close after the own start"
        assert Xp.shape[1] == X.shape[1] and cp.shape[0] == close.shape[0], "prior pump: different feature / label layout"
        t, X = np.concatenate([tp, t]), np.concatenate([Xp, X])
        close, val = np.concatenate([cp, close], axis=1), np.concatenate([vp, val], axis=1)
        G["n_prior"] = len(tp)
    G["t"], G["X"], G["close"], G["val"], G["n"] = t, X, close, val, len(t)
    G["rebin"] = rebin
    G["t0"] = time.time()
    G["total"] = total_work


def init_pool(d, rebin, total_work, spec, features, done, nxt, prior=None):
    init(d, rebin, total_work, spec, features, prior)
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
    pred, fits = fit_arrays(G["t"], G["X"], G["val"][li], G["close"][li], q, k, placebo, rebin=G["rebin"], on_fit=on_fit,
                            skip_before=G["n_prior"])
    pred = pred[G["n_prior"]:]
    print(f"model {name} {'placebo' if placebo else 'real'}: {sum(f['trained'] for f in fits)} fits of {len(fits)} scheduled, "
          f"{time.time() - t1:.0f} s", flush=True)
    return k, placebo, pred, fits


def plan(t, close, val, spec=None, k0=K0, gap=GAP_NS, skip=0):
    """Per model: schedule + the fit work (rows of the fits that predict at least one decision; with a prior pump, at least
    one own decision); T_first = the first fit that predicts one."""
    out = []
    for lb, q in spec or SPEC:
        li = ML_NAMES.index(lb)
        order, close_t = closed_order(close[li], val[li])
        sched = schedule(close_t, k0, gap)
        work, T_first = 0.0, None
        for i, (T, m) in enumerate(sched):
            T_next = sched[i + 1][0] if i + 1 < len(sched) else I64MAX
            if np.searchsorted(t, T_next, "right") > max(np.searchsorted(t, T, "right"), skip):
                work += m
                T_first = T if T_first is None else T_first
        if not skip:
            T_first = sched[0][0] if sched else None
        out.append(dict(n_closed=int(len(order)), n_sched=len(sched), work=work, T_first=T_first))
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


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("dir", nargs="?")
    ap.add_argument("--procs", type=int, default=7)
    ap.add_argument("--out", default="")
    ap.add_argument("--models", default="", help="comma list of model indices 0..18 (default all); needs --tag")
    ap.add_argument("--extra", default="", help="extra models label:q[,label:q] fitted alone with the same scheme (indices 19..); needs --tag")
    ap.add_argument("--with-r60", action="store_true", help="the 19 models AND R_60m q0.5 (index 19) in one run: mpreds.bin (19) + mpreds_r60.bin")
    ap.add_argument("--tag", default="", help="output suffix: mpreds_<tag>.bin, mpreds_<tag>_placebo.bin, mpreds_<tag>.json, mfits_<tag>.csv, parts_<tag>/")
    ap.add_argument("--features", choices=("v1", "v2"), default="v1", help="v2 = amendment 10 transforms of the 47 features (transform_v2)")
    ap.add_argument("--no-placebo", action="store_true")
    ap.add_argument("--resume", action="store_true", help="reuse parts/ of finished jobs")
    ap.add_argument("--first-bins", action="store_true", help="bin edges of the first fit set for every fit (tk965_fit.py convention; default: each fit set on its own rows)")
    ap.add_argument("--prior", default="", help="transfer (amendment 14): mfit dir of an earlier pump; its rows go before this pump's")
    ap.add_argument("--selftest", action="store_true")
    a = ap.parse_args(argv)
    if a.selftest:
        return selftest()
    extra = [(x.split(":")[0], float(x.split(":")[1])) for x in a.extra.split(",")] if a.extra else []
    if a.with_r60:
        assert not extra and not a.models, "--with-r60 is the 19 models + R_60m q0.5"
        extra = [("R_60m", 0.5)]
    assert all(lb in ML_NAMES for lb, _ in extra), "unknown label in --extra"
    assert a.tag or a.with_r60 or not (a.models or extra), "--models / --extra need --tag (mpreds.bin of the 19 is never overwritten)"
    spec = SPEC + extra
    names = [f"{lb}_q{int(round(q * 100)):02d}" for lb, q in spec]
    sfx = f"_{a.tag}" if a.tag else ""
    out = a.out or a.dir
    os.makedirs(os.path.join(out, f"parts{sfx}"), exist_ok=True)
    init(a.dir, not a.first_bins, 0.0, spec, a.features, a.prior or None)
    n_p = G["n_prior"]
    t_all = G["t"]
    n, t = G["n"] - n_p, G["t"][n_p:]
    if a.with_r60:
        models = list(range(NM + 1))
    elif extra:
        models = list(range(NM, NM + len(extra)))
    else:
        models = [int(x) for x in a.models.split(",")] if a.models else list(range(NM))
    # output groups: (suffix, model indices) -> mpreds{suffix}.bin ...; columns follow the order of `ks`
    if a.with_r60:
        groups = [("", list(range(NM))), ("_r60", [NM])]
    elif extra:
        groups = [(sfx, models)]
    else:
        groups = [(sfx, models)]
    pl = plan(t_all, G["close"], G["val"], spec, skip=n_p)
    if n_p:
        print(f"prior pump {a.prior}: {n_p} decisions before the own {n}", flush=True)
    for k in models:
        print(f"{names[k]:>10}: closed {pl[k]['n_closed']}, scheduled fits {pl[k]['n_sched']}, fit work {pl[k]['work']:.3g} rows", flush=True)
    twins = [False] if a.no_placebo else [False, True]
    jobs = sorted(((k, p) for k in models for p in twins), key=lambda j: -pl[j[0]]["work"])  # longest first
    total = sum(pl[k]["work"] for k, _ in jobs)
    part = lambda k, p: os.path.join(out, f"parts{sfx}", f"m{k:02d}_{'plac' if p else 'real'}.npz")  # noqa: E731
    PRED = {}  # (k, placebo) -> f32[n]
    fits_all = {}
    todo = []
    for k, p in jobs:
        if a.resume and os.path.exists(part(k, p)):
            z = np.load(part(k, p), allow_pickle=False)
            PRED[(k, p)] = z["pred"]
            fits_all[(k, p)] = json.loads(str(z["fits"]))
            print(f"resumed {names[k]} {'placebo' if p else 'real'}", flush=True)
        else:
            todo.append((k, p))
    done_work = sum(pl[k]["work"] for k, p in jobs if (k, p) not in todo)
    t0 = time.time()
    print(f"{len(todo)} jobs, total fit work {total:.3g} rows, {a.procs} procs, features {a.features}", flush=True)
    done, nxt = Value("d", done_work), Value("d", 0.05)
    with Pool(a.procs, initializer=init_pool, initargs=(a.dir, not a.first_bins, total, spec, a.features, done, nxt, a.prior or None)) as pool:
        for k, p, pred, fits in pool.imap_unordered(run_job, todo):
            PRED[(k, p)] = pred
            fits_all[(k, p)] = fits
            np.savez(part(k, p), pred=pred, fits=json.dumps(fits))
    wall = time.time() - t0
    for gs, ks in groups:
        ncol = len(ks)
        P = {p: np.stack([PRED[(k, p)] for k in ks], axis=1).astype(np.float32) for p in twins}
        side = dict(n_dec=int(n), n_models=ncol, layout=f"little-endian f32, n_dec x {ncol} row-major, NaN = no fit before t",
                    names=[names[k] for k in ks], labels=[spec[k][0] for k in ks], q=[spec[k][1] for k in ks],
                    params=dict(PARAMS, objective="quantile", n_trees=N_TREES), k0=K0, gap_ns=GAP_NS, features=a.features,
                    bins="first fit set" if a.first_bins else "each fit set", wall_s=round(wall, 1), models={},
                    prior=dict(dir=a.prior, n_prior=int(n_p), note="pred_from / pred_to in mfits.csv index prior + own rows") if n_p else None)
        with open(os.path.join(out, f"mfits{gs}.csv"), "w") as f:
            f.write("model,name,twin,fit,T_ns,rows,pred_from,pred_to,secs,trained\n")
            for (k, p), fits in sorted(fits_all.items()):
                if k not in ks:
                    continue
                for r in fits:
                    f.write(f"{k},{names[k]},{'placebo' if p else 'real'},{r['fit']},{r['T']},{r['rows']},{r['a']},{r['b']},{r['s']},{int(r['trained'])}\n")
        for j, k in enumerate(ks):
            d = dict(n_closed=pl[k]["n_closed"], n_sched=pl[k]["n_sched"], T_first_ns=pl[k]["T_first"])
            for p in twins:
                fits = fits_all[(k, p)]
                tr = [r for r in fits if r["trained"]]
                check_complete(f"{names[k]} {'placebo' if p else 'real'}", P[p][:, j], t, pl[k]["T_first"])
                d["placebo" if p else "real"] = dict(n_trained=len(tr), fit_s_total=round(sum(r["s"] for r in tr), 1),
                                                     fit_s_mean=round(float(np.mean([r["s"] for r in tr])), 3) if tr else None)
            side["models"][names[k]] = d
        write_mpreds(os.path.join(out, f"mpreds{gs}.bin"), P[False])
        if not a.no_placebo:
            write_mpreds(os.path.join(out, f"mpreds{gs}_placebo.bin"), P[True])
        with open(os.path.join(out, f"mpreds{gs}.json"), "w") as f:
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
