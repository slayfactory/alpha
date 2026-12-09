#!/usr/bin/env python3
"""TK-956 step 1: the eat model on ALL approached big walls (pass 2 frames, walls.py) vs the simple rule; the method — the prereg
section of P-42 (TK-956 step 1).

  python3 model.py pool <walls dir> <out dir> [workers=6] [jobs.csv]   the training / test pool: every positive frame + 1 of NEG negatives
  python3 model.py fit <out dir> [threads=6]                  monthly walk-forward + metrics (all 6 families; amendment 09.12)
  python3 model.py fitm <out dir> [threads=2]                 speed: the same months from the end backwards (months/<mo>.json, .npz)
  python3 model.py merge <out dir> <pipe.log>                 fit.json from the forward log rows + months/ (forward scores re-predicted, checked)
  python3 model.py lomo <out dir>                             no-op (lomo dropped by the amendment of 09.12; writes lomo.json = {})

Pool: per frame the labels
  w2   t_eat10 in (τ, τ + 2 s]  (the main label)          frames with τ ≥ t_eat10 are not in the w2 / pt2 population
  pt2  τ in [t_eat10 − 2,5 s, t_eat10 − 1,5 s) positive, (t_eat10 − 1,5 s, t_eat10) dropped, earlier negative
  w2b  t_eat01 in (τ, τ + 2 s]  (99 % eaten)               frames with τ ≥ t_eat01 are not in its population
Frames of dirty episodes are dropped (their count is reported). A frame enters the pool when it is positive in any label or its
deterministic hash is 0 mod NEG; every pooled negative carries weight NEG, so AUC / precision are unbiased for the full population.
"""
import glob
import json
import os
import sys
import time
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from walls import FAMILY, FEATS, FI  # noqa: E402

NEG = 32
LABELS = ("w2", "pt2", "w2b")
FAMS = list(dict.fromkeys(FAMILY[f] for f in FEATS))
PARAMS = dict(objective="binary", num_leaves=15, max_depth=4, min_data_in_leaf=2000, learning_rate=0.05, feature_fraction=0.8,
              bagging_fraction=0.8, bagging_freq=1, lambda_l2=10.0, seed=1, verbose=-1)
NTREES = 300
# amendment 09.12 (critic C1): the sample starts 2025-08-01 → test months 2025-09 … 2026-12 (2025 = Sep–Dec, 4 months); the family
# selection split (train Aug–Sep, validate Oct) would overlap these test months → dropped, all 6 families kept; lomo dropped (S3).
TEST_MONTHS = [f"2025-{m:02d}" for m in (9, 10, 11, 12)] + [f"2026-{m:02d}" for m in range(1, 13)]
EMBARGO_D = 1
Q_TOP = 0.02
RULE_K = (1, 2, 3)
BOOT = 500


def _hash(a, b, c):
    x = (a.astype(np.uint64) * np.uint64(2654435761) + b.astype(np.uint64) * np.uint64(40503) + c.astype(np.uint64) * np.uint64(97))
    x ^= x >> np.uint64(13)
    x *= np.uint64(0x5bd1e995)
    x ^= x >> np.uint64(15)
    return x


def one_day(a):
    path, eps, si = a
    z = np.load(path)
    X, M = z["X"], z["M"]
    ep, tau = M[:, 0], M[:, 1]
    n = len(X)
    big = np.iinfo(np.int64).max
    t10 = np.full(n, big)
    t01 = np.full(n, big)
    dirty = np.zeros(n, bool)
    if eps and n:
        # one lookup per frame (searchsorted) instead of one full-array mask per episode: O(N log E), not O(N * E)
        ids = np.fromiter(eps.keys(), np.int64, len(eps))
        v = list(eps.values())
        a10 = np.array([big if x[0] is None else x[0] for x in v], np.int64)
        a01 = np.array([big if x[1] is None else x[1] for x in v], np.int64)
        dd = np.array([bool(x[2]) for x in v], bool)
        o = np.argsort(ids, kind="stable")
        ids, a10, a01, dd = ids[o], a10[o], a01[o], dd[o]
        k = np.minimum(np.searchsorted(ids, ep), len(ids) - 1)
        hit = ids[k] == ep
        t10[hit], t01[hit], dirty[hit] = a10[k[hit]], a01[k[hit]], dd[k[hit]]
    live10 = tau < t10
    live01 = tau < t01
    w2 = live10 & (t10 - tau <= 2000)
    pt2 = live10 & (t10 - tau > 1500) & (t10 - tau <= 2500)
    pt2_drop = live10 & (t10 - tau <= 1500)
    w2b = live01 & (t01 - tau <= 2000)
    day = int(np.datetime64(os.path.basename(path)[:10], "D").astype(np.int64))
    keep = ~dirty & (w2 | pt2 | w2b | (_hash(tau // 250, ep, np.full(n, day * 4096 + si)) % np.uint64(NEG) == 0))
    keep &= live10 | live01
    pos = w2 | pt2 | w2b
    wt = np.where(pos, 1.0, float(NEG))
    # label codes: 1 positive, 0 negative, -1 not in the population
    lab = np.stack([np.where(live10, w2, -1), np.where(live10 & ~pt2_drop, pt2, -1), np.where(live01, w2b, -1)], 1).astype(np.int8)
    return (X[keep], lab[keep], wt[keep], np.full(keep.sum(), day, np.int32), np.full(keep.sum(), si, np.int32), tau[keep], ep[keep],
            int(dirty.sum()), n)


def pool(walls, out, workers=6, jobs=None):
    """jobs: a csv (sym, day) — only these coin-days (PS-1242: the first 3 000 jobs)."""
    os.makedirs(out, exist_ok=True)
    allow = {tuple(x.strip().split(",")) for x in list(open(jobs))[1:]} if jobs else None
    eps = {}
    for r in map(json.loads, open(f"{walls}/episodes.jsonl")):
        eps.setdefault((r["sym"], r["day"]), {})[r["id"]] = (r["t_eat10"], r["t_eat01"], r["dirty"])
    syms = sorted({k[0] for k in eps} | {os.path.basename(os.path.dirname(p)) for p in glob.glob(f"{walls}/*/*.npz")})
    si = {s: i for i, s in enumerate(syms)}
    todo = []
    for p in sorted(glob.glob(f"{walls}/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        if allow is not None and (sym, day) not in allow:
            continue
        todo.append((p, eps.get((sym, day), {}), si[sym]))
    parts = []
    nd = nall = 0
    t0 = time.time()
    with Pool(workers) as pp:
        for k, r in enumerate(pp.imap_unordered(one_day, todo, chunksize=4)):
            parts.append(r[:7])
            nd += r[7]
            nall += r[8]
            if (k + 1) % 500 == 0:
                print(f"pool {k + 1}/{len(todo)} {time.time() - t0:.0f}s", flush=True)
    cat = [np.concatenate([p[i] for p in parts]) for i in range(7)]
    np.savez(f"{out}/pool.npz", X=cat[0], lab=cat[1], wt=cat[2], day=cat[3], sym=cat[4], tau=cat[5], ep=cat[6], syms=np.array(syms))
    json.dump(dict(files=len(todo), frames=nall, dirty_frames=nd, pooled=len(cat[0])), open(f"{out}/pool.json", "w"))
    print("pool", len(todo), "files", nall, "frames", nd, "dirty", len(cat[0]), "pooled", flush=True)


def wauc(s, y, w):
    """weighted AUC (ties = ½)."""
    o = np.argsort(s, kind="stable")
    s, y, w = s[o], y[o], w[o]
    wp, wn = np.where(y == 1, w, 0.0), np.where(y == 0, w, 0.0)
    b = np.flatnonzero(np.diff(s)) + 1
    st = np.concatenate([[0], b])
    gp, gn = np.add.reduceat(wp, st), np.add.reduceat(wn, st)
    below = np.concatenate([[0.0], np.cumsum(gn)[:-1]])
    P, N = gp.sum(), gn.sum()
    return float((gp * (below + 0.5 * gn)).sum() / (P * N)) if P > 0 and N > 0 else np.nan


def wquant(s, w, q):
    o = np.argsort(s)
    c = np.cumsum(w[o])
    return float(s[o][np.searchsorted(c, q * c[-1])])


def prec_at(s, y, w, th):
    m = s >= th
    tp, fp = w[m & (y == 1)].sum(), w[m & (y == 0)].sum()
    return (float(tp / (tp + fp)) if tp + fp > 0 else np.nan, float(tp / w[y == 1].sum()) if (y == 1).any() else np.nan, int(m.sum()))


def rule_score(X, k):
    d = X[:, FI["dist_ticks"]]
    f = np.nan_to_num(X[:, FI["towL1_P"]], nan=0.0)
    return np.where(d <= k, f, -1.0)


def boot_dauc(sm, sr, y, w, day, rng, threads=None):
    """day-block bootstrap of AUC(model) − AUC(rule): days resampled with replacement.
    threads > 1 (env TK956_BOOT_THREADS, coordinator 09.12, critic note e08b32cc4): all BOOT multinomials are drawn first from the same rng
    in the same order (identical stream), then the per-draw AUC pair runs in a thread pool with the identical per-draw arithmetic → bit-equal
    to the serial loop (checked: tests in boot_check.py; read_s1 still exits when the full-set year CIs differ from fit.json)."""
    ud, di = np.unique(day, return_inverse=True)
    pre = []
    for s in (sm, sr):
        o = np.argsort(s, kind="stable")
        ss = s[o]
        st = np.concatenate([[0], np.flatnonzero(np.diff(ss)) + 1])
        pre.append((st, np.where(y[o] == 1, w[o], 0.0), np.where(y[o] == 0, w[o], 0.0), di[o]))

    def one(cnt):
        a = []
        for st, wp, wn, dd in pre:
            c = cnt[dd]
            gp = np.add.reduceat(wp * c, st)
            gn = np.add.reduceat(wn * c, st)
            below = np.concatenate([[0.0], np.cumsum(gn)[:-1]])
            a.append((gp * (below + 0.5 * gn)).sum() / (gp.sum() * gn.sum()))
        return a[0] - a[1]
    threads = int(os.environ.get("TK956_BOOT_THREADS", "1")) if threads is None else threads
    pv = np.full(len(ud), 1 / len(ud))
    if threads <= 1:
        out = [one(rng.multinomial(len(ud), pv).astype(np.float64)) for _ in range(BOOT)]
    else:
        from concurrent.futures import ThreadPoolExecutor
        cnts = [rng.multinomial(len(ud), pv).astype(np.float64) for _ in range(BOOT)]
        with ThreadPoolExecutor(threads) as ex:
            out = list(ex.map(one, cnts))
    return np.percentile(out, [2.5, 97.5]).tolist()


def train(X, y, w, cols, threads):
    import lightgbm as lgb
    p = dict(PARAMS, num_threads=threads)
    Xc = X if list(cols) == list(range(X.shape[1])) else X[:, cols]  # all columns: no copy (same values; saves ≈ 6 GB on the late months)
    return lgb.train(p, lgb.Dataset(Xc, y, weight=w, free_raw_data=True), NTREES)


def dnum(s):
    return int(np.datetime64(s, "D").astype(np.int64))


def month_fit(out, X, lab, wt, day, cols, cols950, mo, threads, labels=LABELS):
    """one test month of the walk-forward (all labels): rows (one per label) and the w2 scores kept for the per-year bootstrap, or None."""
    a = dnum(mo + "-01")
    b = dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str))
    te_d = (day >= a) & (day < b)
    tr_d = day < a - EMBARGO_D
    if not te_d.any():
        return [], None
    last = (day >= dnum((np.datetime64(mo, "M") - 1).astype("datetime64[D]").astype(str)) - EMBARGO_D) & tr_d
    rows, keep = [], None
    for li, ln in enumerate(LABELS):
        if ln not in labels:  # speed (owner 09.12): w2 only; the same code path for the labels that are fitted
            continue
        y = lab[:, li]
        trm, tem = tr_d & (y >= 0), te_d & (y >= 0)
        if (y[trm] == 1).sum() < 50 or (y[tem] == 1).sum() < 1:
            continue
        mm = train(X[trm], y[trm], wt[trm], cols, threads)
        s = mm.predict(X[tem][:, cols])
        th = wquant(mm.predict(X[last & (y >= 0)][:, cols]), wt[last & (y >= 0)], 1 - Q_TOP)
        # simple rule: k picked on train by AUC
        ks = {k: wauc(rule_score(X[trm], k), y[trm], wt[trm]) for k in RULE_K}
        kb = max(ks, key=ks.get)
        sr = rule_score(X[tem], kb)
        thr_r = wquant(rule_score(X[last & (y >= 0)], kb), wt[last & (y >= 0)], 1 - Q_TOP)
        r = dict(month=mo, label=ln, n=int(tem.sum()), pos=int((y[tem] == 1).sum()), base_rate=float(
            wt[tem & (y == 1)].sum() / wt[tem].sum()), auc=wauc(s, y[tem], wt[tem]), auc_rule=wauc(sr, y[tem], wt[tem]), rule_k=kb)
        r["th"], r["th_rule"] = th, thr_r
        r["prec_th"], r["rec_th"], r["n_th"] = prec_at(s, y[tem], wt[tem], th)
        r["prec_th_rule"], r["rec_th_rule"], r["n_th_rule"] = prec_at(sr, y[tem], wt[tem], thr_r)
        q = wquant(s, wt[tem], 1 - Q_TOP)
        qr = wquant(sr, wt[tem], 1 - Q_TOP)
        r["prec_top"], r["rec_top"], _ = prec_at(s, y[tem], wt[tem], q)
        r["prec_top_rule"], r["rec_top_rule"], _ = prec_at(sr, y[tem], wt[tem], qr)
        if ln == "w2":
            m9 = train(X[trm], y[trm], wt[trm], cols950, threads)
            r["auc_950"] = wauc(m9.predict(X[tem][:, cols950]), y[tem], wt[tem])
            keep = (s, sr, y[tem], wt[tem], day[tem])
            mm.save_model(f"{out}/model-w2-{mo}.txt")
        rows.append(r)
        print(json.dumps(r), flush=True)
    return rows, keep


def load_pool(out):
    z = np.load(f"{out}/pool.npz")
    X, lab, wt, day = z["X"], z["lab"], z["wt"], z["day"]
    cols = [i for i, c in enumerate(FEATS) if FAMILY[c] in FAMS]
    cols950 = [i for i, c in enumerate(FEATS) if FAMILY[c] == "tk950"]
    return X, lab, wt, day, cols, cols950


def years(rows, keep_scores, rng):
    """per year: pooled ΔAUC with the day-block bootstrap (w2); rng consumed in year order."""
    out = {}
    for yr in ("2025", "2026"):
        ks = [k for k in keep_scores if k.startswith(yr)]
        if not ks:
            continue
        s, sr, y, w, d = (np.concatenate([keep_scores[k][i] for k in ks]) for i in range(5))
        out[yr] = dict(months=len(ks), auc=wauc(s, y, w), auc_rule=wauc(sr, y, w), dauc_ci=boot_dauc(s, sr, y, w, d, rng),
                       months_model_better=sum(1 for r in rows if r["label"] == "w2" and r["month"] in ks and r["auc"] > r["auc_rule"]))
        print(yr, json.dumps(out[yr]), flush=True)
    return out


def fit(out, threads=6):
    X, lab, wt, day, cols, cols950 = load_pool(out)
    res = dict(params=PARAMS, ntrees=NTREES, neg=NEG)
    rng = np.random.default_rng(956)
    res["selection"] = dict(keep=FAMS, note="amendment 09.12: no selection, all families")
    rows, keep_scores = [], {}
    for mo in TEST_MONTHS:
        r, k = month_fit(out, X, lab, wt, day, cols, cols950, mo, threads)
        rows += r
        if k is not None:
            keep_scores[mo] = k
    res["months"] = rows
    res["years"] = years(rows, keep_scores, rng)
    json.dump(res, open(f"{out}/fit.json", "w"), indent=1, default=float)


def fitm(out, threads=2):
    """speed (coordinator 09.12, no protocol change): fit the test months from the END backwards, same code / params / seeds / threads as the
    running forward `fit`; per month -> <out>/months/<mo>.json (rows) + <out>/months/<mo>.npz (the w2 scores for the bootstrap). Stops before
    a month the forward process has reached (its model file exists, or it is the month after the forward's latest model file)."""
    X, lab, wt, day, cols, cols950 = load_pool(out)
    os.makedirs(f"{out}/months", exist_ok=True)
    for mo in reversed(TEST_MONTHS):
        if os.path.exists(f"{out}/months/{mo}.json"):
            continue
        fwd = [m for m in TEST_MONTHS if os.path.exists(f"{out}/model-w2-{m}.txt") and not os.path.exists(f"{out}/months/{m}.json")]
        nxt = TEST_MONTHS[TEST_MONTHS.index(max(fwd)) + 1] if fwd and max(fwd) != TEST_MONTHS[-1] else None
        if mo in fwd or (nxt is not None and mo <= nxt):
            print(f"stop at {mo}: forward latest {max(fwd) if fwd else None}", flush=True)
            return
        t = time.time()
        r, k = month_fit(out, X, lab, wt, day, cols, cols950, mo, threads)
        if k is not None:
            np.savez(f"{out}/months/{mo}.npz", s=k[0], sr=k[1], y=k[2], w=k[3], d=k[4])
        json.dump(r, open(f"{out}/months/{mo}.json", "w"), default=float)
        print(f"month {mo} done in {time.time() - t:.0f} s", flush=True)


def fit1(out, mo, threads=2, labels="w2"):
    """speed (owner 09.12 «кратного ускорения»): one test month, the given labels only, same code / params / seeds / threads as fit / fitm
    → <out>/months/<mo>.json + .npz (the backward format, read by merge)."""
    X, lab, wt, day, cols, cols950 = load_pool(out)
    os.makedirs(f"{out}/months", exist_ok=True)
    t = time.time()
    r, k = month_fit(out, X, lab, wt, day, cols, cols950, mo, threads, labels=tuple(labels.split(",")))
    if k is not None:
        np.savez(f"{out}/months/{mo}.npz", s=k[0], sr=k[1], y=k[2], w=k[3], d=k[4])
    json.dump(r, open(f"{out}/months/{mo}.json", "w"), default=float)
    print(f"month {mo} ({labels}) done in {time.time() - t:.0f} s", flush=True)


def rec(out, mo, log):
    """speed (owner 09.12): a month whose w2 row is logged (<log>) and model-w2-<mo>.txt saved, but whose remaining labels were stopped →
    <out>/months/<mo>.json (the logged rows of that month) + .npz (w2 scores recomputed from the model file and the logged rule k, AUC and
    AUC rule checked against the logged values to 1e-12, as merge does for the forward months)."""
    import lightgbm as lgb
    X, lab, wt, day, cols, cols950 = load_pool(out)
    logged = {}
    for ln in open(log):
        if ln.startswith('{"month"'):
            r = json.loads(ln)
            if r["month"] == mo:
                logged[r["label"]] = r
    w2 = logged["w2"]
    a = dnum(mo + "-01")
    b = dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str))
    y = lab[:, 0]
    tem = (day >= a) & (day < b) & (y >= 0)
    s = lgb.Booster(model_file=f"{out}/model-w2-{mo}.txt").predict(X[tem][:, cols])
    sr = rule_score(X[tem], w2["rule_k"])
    for nm, v in (("auc", wauc(s, y[tem], wt[tem])), ("auc_rule", wauc(sr, y[tem], wt[tem]))):
        if abs(v - w2[nm]) > 1e-12:
            sys.exit(f"rec: {mo} {nm} recomputed {v!r} != logged {w2[nm]!r}")
    np.savez(f"{out}/months/{mo}.npz", s=s, sr=sr, y=y[tem], w=wt[tem], d=day[tem])
    json.dump([logged[ln] for ln in LABELS if ln in logged], open(f"{out}/months/{mo}.json", "w"), default=float)
    print(f"rec {mo}: labels {[ln for ln in LABELS if ln in logged]}, AUC == logged", flush=True)


def merge(out, log):
    """fit.json from the forward rows (JSON lines of <log>) + the backward months (<out>/months); the forward w2 scores are recomputed from the
    saved model files (predict) and the logged rule k, checked against the logged AUCs; the bootstrap as in fit (rng 956, year order)."""
    import lightgbm as lgb
    X, lab, wt, day, cols, cols950 = load_pool(out)
    logged = {}
    for ln in open(log):
        if ln.startswith('{"month"'):
            r = json.loads(ln)
            logged[(r["month"], r["label"])] = r  # a later line of the same month / label (a rerun) replaces the earlier
    rows, keep_scores, src = [], {}, {}
    for mo in TEST_MONTHS:
        if os.path.exists(f"{out}/months/{mo}.json"):
            rr = json.load(open(f"{out}/months/{mo}.json"))
            if os.path.exists(f"{out}/months/{mo}.npz"):
                z = np.load(f"{out}/months/{mo}.npz")
                keep_scores[mo] = (z["s"], z["sr"], z["y"], z["w"], z["d"])
            src[mo] = "backward"
        else:
            rr = [logged[(mo, ln)] for ln in LABELS if (mo, ln) in logged]
            if not rr:
                continue
            w2 = next((r for r in rr if r["label"] == "w2"), None)
            if w2 is not None:
                a = dnum(mo + "-01")
                b = dnum((np.datetime64(mo, "M") + 1).astype("datetime64[D]").astype(str))
                y = lab[:, 0]
                tem = (day >= a) & (day < b) & (y >= 0)
                s = lgb.Booster(model_file=f"{out}/model-w2-{mo}.txt").predict(X[tem][:, cols])
                sr = rule_score(X[tem], w2["rule_k"])
                for nm, v in (("auc", wauc(s, y[tem], wt[tem])), ("auc_rule", wauc(sr, y[tem], wt[tem]))):
                    if abs(v - w2[nm]) > 1e-12:
                        sys.exit(f"merge: {mo} {nm} recomputed {v!r} != logged {w2[nm]!r}")
                keep_scores[mo] = (s, sr, y[tem], wt[tem], day[tem])
            src[mo] = "forward"
        rows += rr
    missing = [m for m in TEST_MONTHS if m not in src and ((day >= dnum(m + "-01")) & (day < dnum((np.datetime64(m, "M") + 1).astype("datetime64[D]").astype(str)))).any()]
    if missing:
        sys.exit(f"merge: months with test data but no result: {missing}")
    res = dict(params=PARAMS, ntrees=NTREES, neg=NEG, selection=dict(keep=FAMS, note="amendment 09.12: no selection, all families"))
    res["months"] = rows
    res["years"] = years(rows, keep_scores, np.random.default_rng(956))
    got = {(r["month"], r["label"]) for r in rows}
    nf = {ln: [m for m in src if (m, ln) not in got] for ln in LABELS[1:]}
    res["merge"] = dict(source=src, note="forward fit + backward fitm (coordinator 09.12, speed only; same code / params / seeds / threads)",
                        not_fitted={ln: v for ln, v in nf.items() if v}, not_fitted_note="not fitted (speed, owner 09.12): secondary labels, no verdict")
    json.dump(res, open(f"{out}/fit.json", "w"), indent=1, default=float)


def lomo(out, threads=6):
    """dropped by the amendment of 09.12 (critic S3: secondary, not time-causal); kept as a no-op so a running chain passes."""
    json.dump({}, open(f"{out}/lomo.json", "w"))
    print("lomo dropped (amendment 09.12)", flush=True)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "pool":
        pool(a[1], a[2], int(a[3]) if len(a) > 3 else 6, a[4] if len(a) > 4 else None)
    elif a[0] == "fit":
        fit(a[1], int(a[2]) if len(a) > 2 else 6)
    elif a[0] == "fitm":
        fitm(a[1], int(a[2]) if len(a) > 2 else 2)
    elif a[0] == "fit1":
        fit1(a[1], a[2], int(a[3]) if len(a) > 3 else 2, a[4] if len(a) > 4 else "w2")
    elif a[0] == "rec":
        rec(a[1], a[2], a[3])
    elif a[0] == "merge":
        merge(a[1], a[2])
    elif a[0] == "lomo":
        lomo(a[1], int(a[2]) if len(a) > 2 else 6)
